//! `LibraryService` – zentrale Fassade für eine geöffnete Bibliothek.
//!
//! Aufbau auf der Festplatte: siehe CLAUDE.md, Abschnitt 5.

pub mod albums;
pub mod analysis;
pub mod annotations;
pub mod backup;
pub mod cover;
pub mod detail;
pub mod dropin;
pub mod duplicates;
pub mod importer;
pub mod manage;
pub mod naming;
pub mod organizer;
pub mod projects;
pub mod rendered;
pub mod split;
pub mod stats;
pub mod trash;

#[cfg(windows)]
mod hide_windows;

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::db::{queries, Database, DbError};
use crate::vcs::{
    commit, gc, history, restore, verify, CommitOutcome, ObjectStore, VcsError, VersionInfo,
    VersionSource,
};
use crate::watcher::suppress::SuppressList;

/// Name des internen Ordners innerhalb der Bibliothek.
pub const INTERNAL_DIR: &str = ".printvault";

/// Version des Formats von `library.json` und der Ordnerstruktur.
pub const LIBRARY_FORMAT_VERSION: u32 = 1;

#[derive(Debug, thiserror::Error)]
pub enum LibraryError {
    #[error("Der Ordner „{0}“ existiert nicht oder ist kein Ordner.")]
    NotADirectory(PathBuf),
    #[error(
        "Die Bibliothek „{path}“ hat Format-Version {found}, diese App kennt nur bis {supported}."
    )]
    FormatTooNew {
        path: PathBuf,
        found: u32,
        supported: u32,
    },
    #[error("„{path}“ ist beschädigt: {source}")]
    InvalidLibraryJson {
        path: PathBuf,
        source: serde_json::Error,
    },
    #[error("Dateizugriff auf „{path}“ fehlgeschlagen: {source}")]
    Io { path: PathBuf, source: io::Error },
    #[error(transparent)]
    Db(#[from] DbError),
    #[error(transparent)]
    Vcs(#[from] VcsError),
    #[error("Die Bibliothek ist nach einem früheren Fehler blockiert.")]
    Poisoned,
    #[error("„{0}“ ist keine unterstützte 3D-Datei.")]
    UnsupportedFile(PathBuf),
    #[error("„{0}“ existiert bereits und wird nicht überschrieben.")]
    TargetExists(PathBuf),
    #[error("„{0}“ wurde während des Verschiebens geändert. Bitte erneut versuchen.")]
    ChangedDuringMove(PathBuf),
    #[error("Der Pfad „{0}“ enthält Zeichen, die nicht verarbeitet werden können.")]
    InvalidPathEncoding(PathBuf),
    #[error("Bitte einen Speicherort außerhalb des Bibliotheksordners wählen.")]
    ExportInsideLibrary,
    #[error("Das Projekt wurde nicht gefunden.")]
    ProjectNotFound(String),
    #[error("„{0}“ ist noch vorhanden und kann nur entfernt werden, wenn die Datei fehlt.")]
    FileStillPresent(String),
    #[error("Das Vorschaubild ist kein gültiges PNG.")]
    InvalidThumbnail,
    #[error("Das Titelbild muss ein PNG- oder JPEG-Bild bis 8 MB sein.")]
    InvalidCover,
    #[error(
        "Nur die neueste Version einer Datei mit Verlauf lässt sich als eigenes Projekt ablegen."
    )]
    CannotSplit,
    #[error("Der Ordner „{0}“ überschneidet sich mit einer anderen Bibliothek.")]
    NestedLibrary(PathBuf),
    #[error("Die gerade geöffnete Bibliothek kann nicht aus der Liste entfernt werden.")]
    LibraryActive,
    #[error("Bitte einen Namen eingeben.")]
    InvalidName,
    #[error("Verschieben in den Papierkorb fehlgeschlagen: {0}")]
    Trash(String),
    #[error("Die Bibliothek enthält einen ungültigen Pfad („{0}“) und wird aus Sicherheitsgründen nicht geöffnet.")]
    UnsafePath(String),
    #[error("Bitte einen Speicherort außerhalb des Bibliotheksordners wählen.")]
    BackupInsideLibrary,
    #[error("Es läuft gerade eine Sicherung. Bitte warten, bis sie fertig ist.")]
    BackupRunning,
    #[error("Das Album wurde nicht gefunden.")]
    AlbumNotFound(String),
    #[error("Die Album-Abfrage ist ungültig.")]
    InvalidAlbumQuery,
}

impl From<rusqlite::Error> for LibraryError {
    fn from(e: rusqlite::Error) -> Self {
        Self::Db(DbError::Sqlite(e))
    }
}

fn io_err(path: &Path) -> impl FnOnce(io::Error) -> LibraryError + '_ {
    move |source| LibraryError::Io {
        path: path.to_path_buf(),
        source,
    }
}

/// Pfade innerhalb einer Bibliothek.
#[derive(Debug, Clone)]
pub struct LibraryLayout {
    root: PathBuf,
}

impl LibraryLayout {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }
    pub fn root(&self) -> &Path {
        &self.root
    }
    pub fn internal_dir(&self) -> PathBuf {
        self.root.join(INTERNAL_DIR)
    }
    pub fn db_path(&self) -> PathBuf {
        self.internal_dir().join("library.db")
    }
    pub fn objects_dir(&self) -> PathBuf {
        self.internal_dir().join("objects")
    }
    pub fn thumbnails_dir(&self) -> PathBuf {
        self.internal_dir().join("thumbnails")
    }
    /// Eigene Titelbilder
    pub fn covers_dir(&self) -> PathBuf {
        self.internal_dir().join("covers")
    }
    /// „Zuletzt gelöscht“: beiseitegelegte Projektordner
    pub fn trash_dir(&self) -> PathBuf {
        self.internal_dir().join("trash")
    }
    pub fn tmp_dir(&self) -> PathBuf {
        self.internal_dir().join("tmp")
    }
    pub fn library_json(&self) -> PathBuf {
        self.internal_dir().join("library.json")
    }
    /// Gibt es hier schon eine Prints-Bibliothek?
    pub fn exists(&self) -> bool {
        self.library_json().is_file()
    }
}

/// Inhalt von `.printvault/library.json`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LibraryInfo {
    pub library_id: String,
    pub format_version: u32,
    pub created_at: DateTime<Utc>,
}

/// Eine geöffnete Bibliothek.
pub struct LibraryService {
    layout: LibraryLayout,
    info: LibraryInfo,
    db: Database,
    store: ObjectStore,
    /// Serialisiert alle schreibenden Versionierungs-Vorgänge (Commit, Restore, GC),
    /// damit z. B. Watcher und UI nicht gleichzeitig dieselbe Datei bearbeiten.
    vcs_lock: Mutex<()>,
    /// „Maximal N Versionen pro Datei behalten“ (0 = unbegrenzt).
    max_versions: AtomicU32,
    /// Einstellung „Unterordner als Projekte übernehmen“ (für den Watcher).
    subfolders_as_projects: AtomicBool,
    /// Eigene Schreibvorgänge, die der Watcher ignorieren soll.
    suppress: Arc<SuppressList>,
    /// Serialisiert ganze Vorgänge (Import-Lauf, Watcher-Stapel), damit nicht zwei
    /// davon gleichzeitig dieselbe lose Datei einsortieren.
    ops_lock: Mutex<()>,
    /// Läuft gerade eine Sicherung? Dann kein Aufräumen (GC).
    backup_running: AtomicBool,
}

impl LibraryService {
    /// Öffnet die Bibliothek im Ordner `root`. Legt `.printvault` samt Datenbank an,
    /// falls noch nicht vorhanden, und räumt verwaiste Dateien in `tmp/` auf.
    pub fn open(root: &Path) -> Result<Self, LibraryError> {
        if !root.is_dir() {
            return Err(LibraryError::NotADirectory(root.to_path_buf()));
        }
        let layout = LibraryLayout::new(root);

        for dir in [
            layout.internal_dir(),
            layout.objects_dir(),
            layout.thumbnails_dir(),
            layout.covers_dir(),
            layout.trash_dir(),
            layout.tmp_dir(),
        ] {
            fs::create_dir_all(&dir).map_err(io_err(&dir))?;
        }
        hide_internal_dir(&layout.internal_dir());

        let info = load_or_create_info(&layout)?;
        clean_tmp(&layout.tmp_dir())?;
        let db = Database::open(&layout.db_path())?;
        check_stored_paths(&db)?;
        let store = ObjectStore::from_layout(&layout);

        tracing::info!(root = %root.display(), library_id = %info.library_id, "Bibliothek geöffnet");
        Ok(Self {
            layout,
            info,
            db,
            store,
            vcs_lock: Mutex::new(()),
            max_versions: AtomicU32::new(0),
            subfolders_as_projects: AtomicBool::new(true),
            suppress: Arc::new(SuppressList::default()),
            ops_lock: Mutex::new(()),
            backup_running: AtomicBool::new(false),
        })
    }

    /// Projektordner als absoluter Pfad – nur für sichere Ordnernamen.
    pub(crate) fn safe_project_dir(&self, folder: &str) -> Result<PathBuf, LibraryError> {
        if !naming::is_safe_component(folder) {
            return Err(LibraryError::UnsafePath(folder.into()));
        }
        Ok(self.root().join(folder))
    }

    pub fn layout(&self) -> &LibraryLayout {
        &self.layout
    }
    pub fn root(&self) -> &Path {
        self.layout.root()
    }
    pub fn info(&self) -> &LibraryInfo {
        &self.info
    }
    pub fn db(&self) -> &Database {
        &self.db
    }

    pub fn store(&self) -> &ObjectStore {
        &self.store
    }

    pub fn project_count(&self) -> Result<u64, LibraryError> {
        let conn = self.db.conn()?;
        Ok(queries::count_projects(&conn)?)
    }

    pub fn suppress(&self) -> &Arc<SuppressList> {
        &self.suppress
    }

    /// Sperre für einen ganzen Vorgang (Import-Lauf, Watcher-Stapel).
    pub fn begin_operation(&self) -> Result<MutexGuard<'_, ()>, LibraryError> {
        self.ops_lock.lock().map_err(|_| LibraryError::Poisoned)
    }

    pub fn set_subfolders_as_projects(&self, value: bool) {
        self.subfolders_as_projects.store(value, Ordering::Relaxed);
    }

    pub fn subfolders_as_projects(&self) -> bool {
        self.subfolders_as_projects.load(Ordering::Relaxed)
    }

    pub fn set_max_versions_per_file(&self, max: u32) {
        self.max_versions.store(max, Ordering::Relaxed);
    }

    pub fn max_versions_per_file(&self) -> u32 {
        self.max_versions.load(Ordering::Relaxed)
    }

    fn write_lock(&self) -> Result<MutexGuard<'_, ()>, LibraryError> {
        self.vcs_lock.lock().map_err(|_| LibraryError::Poisoned)
    }

    fn working_copy_path(&self, file_id: &str) -> Result<PathBuf, LibraryError> {
        let loc = queries::file_location(&*self.db.conn()?, file_id)?
            .ok_or_else(|| VcsError::FileNotFound(file_id.to_string()))?;
        Ok(self.root().join(loc.relative_path()))
    }

    // ── Versionierung ────────────────────────────────────────────────────

    /// Übernimmt die Arbeitskopie als neue Version (falls geändert) und wendet
    /// danach die Aufbewahrungsregel an.
    pub fn commit_file(
        &self,
        file_id: &str,
        source: VersionSource,
        message: &str,
    ) -> Result<CommitOutcome, LibraryError> {
        let _guard = self.write_lock()?;
        let path = self.working_copy_path(file_id)?;
        let outcome =
            commit::commit_working_copy(&self.db, &self.store, file_id, &path, source, message)?;
        if outcome.is_created() {
            self.apply_retention(file_id)?;
        }
        Ok(outcome)
    }

    fn apply_retention(&self, file_id: &str) -> Result<(), LibraryError> {
        let max = self.max_versions.load(Ordering::Relaxed);
        let removed = gc::apply_retention(&self.db, file_id, max)?;
        if removed > 0 {
            tracing::info!(
                file_id,
                removed,
                "Alte Versionen gemäß Aufbewahrungsregel entfernt"
            );
        }
        Ok(())
    }

    pub fn list_versions(&self, file_id: &str) -> Result<Vec<VersionInfo>, LibraryError> {
        Ok(history::list_versions(&*self.db.conn()?, file_id)?)
    }

    pub fn restore_version(
        &self,
        version_id: &str,
    ) -> Result<restore::RestoreResult, LibraryError> {
        let _guard = self.write_lock()?;
        let result = restore::restore_version(&self.db, &self.store, self.root(), version_id)?;
        if result.created {
            self.apply_retention(&result.version.file_id)?;
        }
        Ok(result)
    }

    pub fn export_version(&self, version_id: &str, target: &Path) -> Result<(), LibraryError> {
        // Exporte in die Bibliothek würden Arbeitskopien ohne Sicherung ersetzen
        // bzw. am Watcher vorbei Dateien anlegen.
        let parent = target.parent().unwrap_or(target);
        let parent = fs::canonicalize(parent).unwrap_or_else(|_| parent.to_path_buf());
        let root = fs::canonicalize(self.layout.root())
            .unwrap_or_else(|_| self.layout.root().to_path_buf());
        if parent.starts_with(&root) {
            return Err(LibraryError::ExportInsideLibrary);
        }
        let version = history::get_version(&*self.db.conn()?, version_id)?;
        self.suppress.register(target, Some(&version.blob_hash));
        Ok(restore::export_version(
            &self.db,
            &self.store,
            version_id,
            target,
        )?)
    }

    /// Kopie unter `.printvault/tmp/preview/` zum Öffnen im Slicer.
    pub fn preview_copy(&self, version_id: &str) -> Result<PathBuf, LibraryError> {
        let dir = self.layout.tmp_dir().join("preview");
        Ok(restore::preview_copy(
            &self.db,
            &self.store,
            version_id,
            &dir,
        )?)
    }

    pub fn set_version_label(
        &self,
        version_id: &str,
        label: Option<&str>,
    ) -> Result<(), LibraryError> {
        Ok(history::set_label(&*self.db.conn()?, version_id, label)?)
    }

    pub fn compare_versions(&self, a: &str, b: &str) -> Result<history::MetaDiff, LibraryError> {
        Ok(history::compare_versions(&*self.db.conn()?, a, b)?)
    }

    pub fn storage_stats(&self) -> Result<gc::StorageStats, LibraryError> {
        Ok(gc::storage_stats(&self.db)?)
    }

    /// Wendet zuerst die Aufbewahrungsregel auf alle Dateien an und entfernt dann
    /// nicht mehr referenzierte Blobs.
    pub fn run_gc(&self) -> Result<gc::GcReport, LibraryError> {
        if self.backup_running() {
            return Err(LibraryError::BackupRunning);
        }
        self.apply_retention_all()?;
        let _guard = self.write_lock()?;
        if self.backup_running() {
            return Err(LibraryError::BackupRunning);
        }
        Ok(gc::run_gc(
            &self.db,
            &self.store,
            &self.layout.thumbnails_dir(),
            gc::ORPHAN_MIN_AGE,
        )?)
    }

    pub fn verify(&self) -> Result<verify::VerifyReport, LibraryError> {
        Ok(verify::verify_library(&self.db, &self.store, self.root())?)
    }
}

fn load_or_create_info(layout: &LibraryLayout) -> Result<LibraryInfo, LibraryError> {
    let path = layout.library_json();
    if path.is_file() {
        let text = fs::read_to_string(&path).map_err(io_err(&path))?;
        let info: LibraryInfo =
            serde_json::from_str(&text).map_err(|source| LibraryError::InvalidLibraryJson {
                path: path.clone(),
                source,
            })?;
        if info.format_version > LIBRARY_FORMAT_VERSION {
            return Err(LibraryError::FormatTooNew {
                path: layout.root().to_path_buf(),
                found: info.format_version,
                supported: LIBRARY_FORMAT_VERSION,
            });
        }
        return Ok(info);
    }

    let info = LibraryInfo {
        library_id: uuid::Uuid::new_v4().to_string(),
        format_version: LIBRARY_FORMAT_VERSION,
        created_at: Utc::now(),
    };
    let json =
        serde_json::to_string_pretty(&info).map_err(|source| LibraryError::InvalidLibraryJson {
            path: path.clone(),
            source,
        })?;
    // Atomar schreiben: erst tmp, dann umbenennen.
    let tmp = layout.tmp_dir().join("library.json.new");
    fs::write(&tmp, json).map_err(io_err(&tmp))?;
    fs::rename(&tmp, &path).map_err(io_err(&path))?;
    Ok(info)
}

/// Löscht alles in `tmp/` – dort liegen nur Zwischenstände abgebrochener Vorgänge
/// und Vorschaukopien, nie Nutzerdaten.
/// Alle in der DB gespeicherten Pfade müssen innerhalb der Bibliothek bleiben.
/// Die DB liegt im (portablen, evtl. fremden) Bibliotheksordner – ein
/// präpariertes `folder_name = "../.."` dürfte sonst z. B. beim Löschen
/// einen Ordner außerhalb treffen.
fn check_stored_paths(db: &Database) -> Result<(), LibraryError> {
    let conn = db.conn()?;
    let check = |sql: &str, ok: fn(&str) -> bool| -> Result<(), LibraryError> {
        let mut stmt = conn.prepare(sql).map_err(DbError::from)?;
        let names = stmt
            .query_map([], |r| r.get::<_, String>(0))
            .map_err(DbError::from)?;
        for name in names {
            let name = name.map_err(DbError::from)?;
            if !ok(&name) {
                tracing::error!(%name, "Ungültiger Pfad in library.db");
                return Err(LibraryError::UnsafePath(name));
            }
        }
        Ok(())
    };
    check(
        "SELECT folder_name FROM projects",
        naming::is_safe_component,
    )?;
    check(
        "SELECT deleted_folder FROM projects WHERE deleted_folder IS NOT NULL",
        naming::is_safe_component,
    )?;
    check(
        "SELECT folder_name FROM ignored_folders",
        naming::is_safe_component,
    )?;
    check("SELECT file_name FROM files", naming::is_safe_relative_path)?;
    Ok(())
}

fn clean_tmp(tmp: &Path) -> Result<(), LibraryError> {
    for entry in fs::read_dir(tmp).map_err(io_err(tmp))? {
        let entry = entry.map_err(io_err(tmp))?;
        let path = entry.path();
        let result = if entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
            fs::remove_dir_all(&path)
        } else {
            fs::remove_file(&path)
        };
        if let Err(e) = result {
            // Nicht fatal: z. B. eine noch geöffnete Vorschaudatei.
            tracing::warn!(path = %path.display(), error = %e, "tmp-Eintrag nicht löschbar");
        }
    }
    Ok(())
}

#[cfg(windows)]
fn hide_internal_dir(path: &Path) {
    hide_windows::set_hidden(path);
}

#[cfg(not(windows))]
fn hide_internal_dir(_path: &Path) {
    // Unter macOS/Linux reicht der führende Punkt.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_creates_internal_structure() {
        let dir = tempfile::tempdir().unwrap();
        let lib = LibraryService::open(dir.path()).unwrap();
        let l = lib.layout();
        assert!(l.db_path().is_file());
        assert!(l.objects_dir().is_dir());
        assert!(l.thumbnails_dir().is_dir());
        assert!(l.tmp_dir().is_dir());
        assert!(l.library_json().is_file());
        assert_eq!(lib.info().format_version, LIBRARY_FORMAT_VERSION);
        assert_eq!(lib.project_count().unwrap(), 0);
    }

    #[test]
    fn reopen_keeps_library_id() {
        let dir = tempfile::tempdir().unwrap();
        let id = LibraryService::open(dir.path())
            .unwrap()
            .info()
            .library_id
            .clone();
        let again = LibraryService::open(dir.path()).unwrap();
        assert_eq!(again.info().library_id, id);
    }

    #[test]
    fn manipulated_db_paths_are_rejected() {
        let outside = tempfile::tempdir().unwrap();
        let victim = outside.path().join("victim");
        fs::create_dir_all(&victim).unwrap();
        let lib_dir = outside.path().join("lib");
        fs::create_dir_all(&lib_dir).unwrap();

        // Projekt mit „../victim“ → Öffnen verweigert.
        {
            let lib = LibraryService::open(&lib_dir).unwrap();
            queries::insert_project(
                &lib.db().conn().unwrap(),
                "x",
                "../victim",
                "2026-12-10T10:00:00Z",
            )
            .unwrap();
        }
        let err = LibraryService::open(&lib_dir).err().unwrap();
        assert!(
            matches!(err, LibraryError::UnsafePath(ref p) if p == "../victim"),
            "{err}"
        );

        // Auch wenn der Eintrag erst nach dem Öffnen entsteht: Löschen und
        // Umbenennen fassen den Ordner außerhalb nicht an.
        fs::remove_dir_all(lib_dir.join(".printvault")).unwrap();
        let lib = LibraryService::open(&lib_dir).unwrap();
        let id = queries::insert_project(
            &lib.db().conn().unwrap(),
            "x",
            "../victim",
            "2026-12-10T10:00:00Z",
        )
        .unwrap();
        assert!(matches!(
            lib.rename_project(&id, "neu"),
            Err(LibraryError::UnsafePath(_))
        ));
        assert!(matches!(
            lib.delete_project(&id, manage::DeleteMode::MoveToTrash),
            Err(LibraryError::UnsafePath(_))
        ));
        assert!(victim.is_dir());
    }

    #[test]
    fn manipulated_file_name_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        {
            let lib = LibraryService::open(dir.path()).unwrap();
            let conn = lib.db().conn().unwrap();
            let pid = queries::insert_project(&conn, "x", "x", "2026-12-10T10:00:00Z").unwrap();
            queries::insert_file(&conn, &pid, "../../evil.stl", crate::formats::FileKind::Stl)
                .unwrap();
        }
        assert!(matches!(
            LibraryService::open(dir.path()),
            Err(LibraryError::UnsafePath(_))
        ));
    }

    #[test]
    fn open_cleans_tmp() {
        let dir = tempfile::tempdir().unwrap();
        let layout = LibraryLayout::new(dir.path());
        drop(LibraryService::open(dir.path()).unwrap());
        fs::write(layout.tmp_dir().join("orphan"), b"x").unwrap();
        fs::create_dir_all(layout.tmp_dir().join("preview")).unwrap();
        fs::write(layout.tmp_dir().join("preview/a.stl"), b"x").unwrap();
        drop(LibraryService::open(dir.path()).unwrap());
        assert_eq!(fs::read_dir(layout.tmp_dir()).unwrap().count(), 0);
    }

    #[test]
    fn commit_and_restore_through_service_respect_retention() {
        use crate::formats::FileKind;

        let dir = tempfile::tempdir().unwrap();
        let lib = LibraryService::open(dir.path()).unwrap();
        lib.set_max_versions_per_file(2);
        fs::create_dir_all(dir.path().join("Benchy_2026-12-10")).unwrap();
        let path = dir.path().join("Benchy_2026-12-10/Benchy.3mf");
        fs::write(&path, b"1").unwrap();
        let project_id = queries::insert_project(
            &lib.db().conn().unwrap(),
            "Benchy",
            "Benchy_2026-12-10",
            "2026-12-10T10:00:00.000Z",
        )
        .unwrap();
        let (file_id, v1) = commit::add_file(
            lib.db(),
            lib.store(),
            &project_id,
            "Benchy.3mf",
            FileKind::ThreeMf,
            &path,
            VersionSource::Import,
            "Importiert",
        )
        .unwrap();

        for content in [b"2", b"3"] {
            fs::write(&path, content).unwrap();
            assert!(lib
                .commit_file(&file_id, VersionSource::Watch, "Gespeichert")
                .unwrap()
                .is_created());
        }
        let numbers: Vec<u32> = lib
            .list_versions(&file_id)
            .unwrap()
            .iter()
            .map(|v| v.number)
            .collect();
        assert_eq!(numbers, vec![3, 2]);

        // v1 ist durch die Retention weg, also v2 wiederherstellen.
        let v2 = lib.list_versions(&file_id).unwrap()[1].clone();
        let r = lib.restore_version(&v2.id).unwrap();
        assert_eq!(r.version.number, 4);
        assert_eq!(fs::read(&path).unwrap(), b"2");
        assert!(matches!(
            lib.restore_version(&v1.id),
            Err(LibraryError::Vcs(VcsError::VersionNotFound(_)))
        ));

        let gc = lib.run_gc().unwrap();
        assert_eq!(gc.removed_blobs, 1); // Inhalt „1“
        assert!(lib.verify().unwrap().is_clean());
    }

    #[test]
    fn open_rejects_missing_folder() {
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("gibt-es-nicht");
        assert!(matches!(
            LibraryService::open(&missing),
            Err(LibraryError::NotADirectory(_))
        ));
    }

    #[test]
    fn open_rejects_newer_format() {
        let dir = tempfile::tempdir().unwrap();
        let layout = LibraryLayout::new(dir.path());
        fs::create_dir_all(layout.internal_dir()).unwrap();
        fs::write(
            layout.library_json(),
            r#"{"libraryId":"x","formatVersion":999,"createdAt":"2026-01-01T00:00:00Z"}"#,
        )
        .unwrap();
        assert!(matches!(
            LibraryService::open(dir.path()),
            Err(LibraryError::FormatTooNew { .. })
        ));
    }
}
