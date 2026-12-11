//! Erst-Import / Re-Scan (CLAUDE.md, Abschnitt 9).
//!
//! - Lose Datei im Hauptordner → neues Projekt `Name_JJJJ-MM-TT` (Datum = Änderungsdatum).
//!   Beim Re-Scan einer bestehenden Bibliothek gilt stattdessen Fall A: gleicher
//!   Dateiname wie eine bekannte Datei → neue Version dieser Datei.
//! - Datei in einem Unterordner → oberster Unterordner wird unverändert Projekt
//!   (Option „Unterordner als Projekte übernehmen“), nichts wird verschoben.
//! - Idempotent: bekannte Datei (Pfad) mit gleichem Inhalt (Hash) → übersprungen.
//! - Fehler bei einzelnen Dateien werden gesammelt, der Import läuft weiter.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use chrono::{DateTime, Local, SecondsFormat, Utc};
use serde::{Deserialize, Serialize};
use walkdir::WalkDir;

use super::organizer::fingerprint;
use super::{LibraryError, LibraryService, INTERNAL_DIR};
use crate::db::queries;
use crate::formats;
use crate::vcs::VersionSource;

pub const MSG_IMPORTED: &str = "Importiert";
pub const MSG_CHANGED_ON_SCAN: &str = "Änderung beim Einlesen erkannt";
pub const MSG_SAVED_LOOSE: &str = "Gespeichert in den Hauptordner";

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ImportOptions {
    pub subfolders_as_projects: bool,
    /// Stiller Re-Scan: Dateien überspringen, die gerade erst geändert wurden
    /// (die übernimmt der Watcher nach seiner Stabilitätsprüfung).
    #[serde(default)]
    pub skip_recent: bool,
}

impl Default for ImportOptions {
    fn default() -> Self {
        Self {
            subfolders_as_projects: true,
            skip_recent: false,
        }
    }
}

/// „Gerade erst geändert“ für `skip_recent`.
pub const RECENT: std::time::Duration = std::time::Duration::from_secs(15);

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ImportProgress {
    pub done: u64,
    pub total: u64,
    pub current: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ImportIssue {
    /// Pfad relativ zur Bibliothek (mit `/`).
    pub path: String,
    pub message: String,
}

#[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ImportReport {
    /// Neu aufgenommene Dateien.
    pub imported: u64,
    /// Bekannte Dateien mit geändertem Inhalt → neue Version.
    pub updated: u64,
    /// Bekannte, unveränderte Dateien.
    pub skipped: u64,
    pub errors: Vec<ImportIssue>,
    /// Betroffene Projekte (für `library://changed`).
    pub project_ids: Vec<String>,
}

/// Gefundene Datei.
#[derive(Debug, Clone)]
struct Candidate {
    path: PathBuf,
    /// Oberster Unterordner (None = lose im Hauptordner).
    top: Option<String>,
    /// Pfad innerhalb des Projekts bzw. Dateiname (mit `/`).
    rel: String,
    mtime: SystemTime,
}

impl Candidate {
    fn display(&self) -> String {
        match &self.top {
            Some(top) => format!("{top}/{}", self.rel),
            None => self.rel.clone(),
        }
    }
}

enum Outcome {
    Imported,
    Updated,
    Skipped,
}

fn walk(root: &Path) -> impl Iterator<Item = walkdir::Result<walkdir::DirEntry>> {
    WalkDir::new(root)
        .follow_links(false)
        .sort_by_file_name()
        .into_iter()
        .filter_entry(|e| {
            if e.depth() == 0 {
                return true;
            }
            let name = e.file_name().to_string_lossy();
            !(e.file_type().is_dir() && (name == INTERNAL_DIR || name.starts_with('.')))
        })
}

/// Zählt alle unterstützten Dateien unterhalb von `root` (ohne `.printvault`
/// und ohne versteckte Ordner).
pub fn count_candidates(root: &Path) -> u64 {
    walk(root)
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_file() && formats::is_candidate(e.path()))
        .count() as u64
}

fn scan(root: &Path) -> (Vec<Candidate>, Vec<ImportIssue>) {
    let mut found = Vec::new();
    let mut errors = Vec::new();
    for entry in walk(root) {
        let entry = match entry {
            Ok(e) => e,
            Err(e) => {
                let path = e
                    .path()
                    .and_then(|p| p.strip_prefix(root).ok())
                    .map(|p| p.to_string_lossy().into_owned())
                    .unwrap_or_default();
                errors.push(ImportIssue {
                    path,
                    message: e.to_string(),
                });
                continue;
            }
        };
        if !entry.file_type().is_file() || !formats::is_candidate(entry.path()) {
            continue;
        }
        let rel = entry.path().strip_prefix(root).unwrap_or(entry.path());
        let parts: Option<Vec<&str>> = rel.components().map(|c| c.as_os_str().to_str()).collect();
        let Some(parts) = parts else {
            errors.push(ImportIssue {
                path: rel.to_string_lossy().into_owned(),
                message: LibraryError::InvalidPathEncoding(rel.to_path_buf()).to_string(),
            });
            continue;
        };
        let mtime = entry
            .metadata()
            .ok()
            .and_then(|m| m.modified().ok())
            .unwrap_or_else(SystemTime::now);
        let (top, rel) = match parts.as_slice() {
            [name] => (None, (*name).to_string()),
            [top, rest @ ..] => (Some((*top).to_string()), rest.join("/")),
            [] => continue,
        };
        found.push(Candidate {
            path: entry.path().to_path_buf(),
            top,
            rel,
            mtime,
        });
    }
    (found, errors)
}

fn iso(t: SystemTime) -> String {
    DateTime::<Utc>::from(t).to_rfc3339_opts(SecondsFormat::Millis, true)
}

/// Stand der Datenbank zu Beginn des Imports, während des Laufs fortgeschrieben.
pub(crate) struct Known {
    /// Ordnername (klein) → (Projekt-ID, Ordnername)
    pub(crate) projects: HashMap<String, (String, String)>,
    /// (Projekt-ID, Dateiname klein) → Datei
    pub(crate) files: HashMap<(String, String), queries::KnownFile>,
    /// Dateiname (klein, nur Dateiname ohne Pfad) → Kandidaten für Fall A,
    /// nur Dateien, die vor diesem Lauf bekannt waren.
    by_name: HashMap<String, Vec<queries::KnownFile>>,
    /// Ignorierte Ordnernamen (klein), siehe `manage::DeleteMode::LibraryOnly`.
    pub(crate) ignored: HashSet<String>,
}

impl Known {
    pub(crate) fn load(lib: &LibraryService) -> Result<Self, LibraryError> {
        let conn = lib.db().conn()?;
        let projects = queries::project_folders(&conn)?
            .into_iter()
            .map(|(id, folder)| (folder.to_lowercase(), (id, folder)))
            .collect();
        let mut files = HashMap::new();
        let mut by_name: HashMap<String, Vec<queries::KnownFile>> = HashMap::new();
        for f in queries::known_files(&conn)? {
            let base = f
                .file_name
                .rsplit('/')
                .next()
                .unwrap_or(&f.file_name)
                .to_lowercase();
            by_name.entry(base).or_default().push(f.clone());
            files.insert((f.project_id.clone(), f.file_name.to_lowercase()), f);
        }
        let ignored = super::manage::ignored_folders(&conn)?;
        Ok(Self {
            projects,
            files,
            by_name,
            ignored,
        })
    }

    /// Fall A: zuletzt aktualisiertes Projekt mit gleichem Dateinamen.
    pub(crate) fn match_loose(&self, file_name: &str) -> Option<&queries::KnownFile> {
        self.by_name
            .get(&file_name.to_lowercase())?
            .iter()
            .max_by(|a, b| a.project_updated_at.cmp(&b.project_updated_at))
    }
}

/// Führt Import bzw. Re-Scan aus. `progress` wird vor jeder Datei und am Ende aufgerufen.
pub fn run_import(
    lib: &LibraryService,
    options: ImportOptions,
    progress: &mut dyn FnMut(&ImportProgress),
) -> Result<ImportReport, LibraryError> {
    let _op = lib.begin_operation()?;
    let rescan = lib.project_count()? > 0;
    let (mut candidates, scan_errors) = scan(lib.root());
    if options.skip_recent {
        let now = SystemTime::now();
        candidates.retain(|c| {
            now.duration_since(c.mtime)
                .map(|age| age >= RECENT)
                .unwrap_or(false)
        });
    }
    let mut report = ImportReport {
        errors: scan_errors,
        ..Default::default()
    };
    let mut known = Known::load(lib)?;
    candidates.retain(|c| {
        c.top
            .as_ref()
            .is_none_or(|t| !known.ignored.contains(&t.to_lowercase()))
    });
    let mut touched: HashSet<String> = HashSet::new();

    // Ältestes Änderungsdatum je Unterordner (= created_at neuer Ordner-Projekte).
    let mut oldest: HashMap<String, SystemTime> = HashMap::new();
    for c in &candidates {
        if let Some(top) = &c.top {
            let e = oldest.entry(top.to_lowercase()).or_insert(c.mtime);
            *e = (*e).min(c.mtime);
        }
    }

    let total = candidates.len() as u64;
    for (i, c) in candidates.iter().enumerate() {
        progress(&ImportProgress {
            done: i as u64,
            total,
            current: c.display(),
        });
        match process(lib, &mut known, &oldest, c, options, rescan, &mut touched) {
            Ok(Outcome::Imported) => report.imported += 1,
            Ok(Outcome::Updated) => report.updated += 1,
            Ok(Outcome::Skipped) => report.skipped += 1,
            Err(e) => {
                tracing::warn!(path = %c.path.display(), error = %e, "Import einer Datei fehlgeschlagen");
                report.errors.push(ImportIssue {
                    path: c.display(),
                    message: e.to_string(),
                });
            }
        }
    }
    progress(&ImportProgress {
        done: total,
        total,
        current: String::new(),
    });

    let mut ids: Vec<String> = touched.into_iter().collect();
    ids.sort();
    report.project_ids = ids;
    tracing::info!(
        imported = report.imported,
        updated = report.updated,
        skipped = report.skipped,
        errors = report.errors.len(),
        "Import abgeschlossen"
    );
    Ok(report)
}

#[allow(clippy::too_many_arguments)]
fn process(
    lib: &LibraryService,
    known: &mut Known,
    oldest: &HashMap<String, SystemTime>,
    c: &Candidate,
    options: ImportOptions,
    rescan: bool,
    touched: &mut HashSet<String>,
) -> Result<Outcome, LibraryError> {
    // Unterordner, der schon ein Projekt ist (oder jetzt eins wird).
    let project = match &c.top {
        Some(top) => match known.projects.get(&top.to_lowercase()) {
            Some(p) => Some(p.clone()),
            None if options.subfolders_as_projects => {
                // Umbenannter Projektordner (Fall D) oder neues Ordner-Projekt.
                let id = match lib.reconcile_moved_folder(top, &c.rel, &c.path)? {
                    Some(id) => id,
                    None => {
                        let created = oldest.get(&top.to_lowercase()).copied().unwrap_or(c.mtime);
                        lib.adopt_project_folder(top, &iso(created))?
                    }
                };
                let entry = (id, top.clone());
                known.projects.insert(top.to_lowercase(), entry.clone());
                Some(entry)
            }
            None => None,
        },
        None => None,
    };

    if let Some((project_id, folder)) = project {
        touched.insert(project_id.clone());
        let key = (project_id.clone(), c.rel.to_lowercase());
        if let Some(file) = known.files.get(&key).cloned() {
            return sync_known(lib, &file, &c.path);
        }
        let (file_id, version) = lib.add_file_to_project(
            &project_id,
            &folder,
            &c.rel,
            VersionSource::Import,
            MSG_IMPORTED,
        )?;
        known.files.insert(
            key,
            queries::KnownFile {
                file_id,
                project_id,
                file_name: c.rel.clone(),
                head_hash: Some(version.blob_hash),
                project_updated_at: version.created_at,
                seen_size: None,
                seen_mtime_ns: None,
            },
        );
        return Ok(Outcome::Imported);
    }

    // Lose Datei (oder Unterordner-Datei bei ausgeschalteter Option).
    if rescan && c.top.is_none() {
        if let Some(file) = known.match_loose(&c.rel).cloned() {
            touched.insert(file.project_id.clone());
            let out = lib.adopt_loose_into_file(
                &c.path,
                &file.file_id,
                VersionSource::Watch,
                MSG_SAVED_LOOSE,
            )?;
            return Ok(if out.is_created() {
                Outcome::Updated
            } else {
                Outcome::Skipped
            });
        }
    }
    let date = DateTime::<Local>::from(c.mtime).date_naive();
    let created = lib.create_project_from_loose(
        &c.path,
        date,
        &iso(c.mtime),
        VersionSource::Import,
        MSG_IMPORTED,
    )?;
    touched.insert(created.project_id.clone());
    known.projects.insert(
        created.folder_name.to_lowercase(),
        (created.project_id.clone(), created.folder_name.clone()),
    );
    Ok(Outcome::Imported)
}

/// Bekannte Datei: unverändert (Fingerabdruck oder Hash) → überspringen, sonst neue Version.
fn sync_known(
    lib: &LibraryService,
    file: &queries::KnownFile,
    path: &Path,
) -> Result<Outcome, LibraryError> {
    if let Some((size, mtime)) = fingerprint(path) {
        if file.seen_size == Some(size)
            && file.seen_mtime_ns.is_some()
            && file.seen_mtime_ns == mtime
        {
            return Ok(Outcome::Skipped);
        }
    }
    let out = lib.sync_working_copy(&file.file_id, VersionSource::Watch, MSG_CHANGED_ON_SCAN)?;
    Ok(if out.is_created() {
        Outcome::Updated
    } else {
        Outcome::Skipped
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::time::Duration;

    fn set_mtime(path: &Path, secs_since_epoch: u64) {
        let t = SystemTime::UNIX_EPOCH + Duration::from_secs(secs_since_epoch);
        fs::File::options()
            .write(true)
            .open(path)
            .unwrap()
            .set_modified(t)
            .unwrap();
    }

    fn import(lib: &LibraryService, options: ImportOptions) -> ImportReport {
        let mut events = Vec::new();
        let report = run_import(lib, options, &mut |p| events.push(p.clone())).unwrap();
        let last = events.last().unwrap();
        assert_eq!(last.done, last.total);
        report
    }

    fn project_rows(lib: &LibraryService) -> Vec<(String, String, String)> {
        let conn = lib.db().conn().unwrap();
        let mut stmt = conn
            .prepare("SELECT name, folder_name, created_at FROM projects ORDER BY folder_name")
            .unwrap();
        stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .unwrap()
            .map(Result::unwrap)
            .collect()
    }

    fn file_names(lib: &LibraryService) -> Vec<String> {
        let conn = lib.db().conn().unwrap();
        let mut stmt = conn
            .prepare("SELECT file_name FROM files ORDER BY file_name")
            .unwrap();
        stmt.query_map([], |r| r.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect()
    }

    /// Gemischter Ordner: lose Dateien, Unterordner, verschachtelt, Fremddateien.
    fn mixed_library() -> (tempfile::TempDir, LibraryService) {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        // 2026-03-15 12:00 UTC
        let march = 1_773_576_000;
        fs::write(root.join("Benchy.3mf"), b"benchy").unwrap();
        set_mtime(&root.join("Benchy.3mf"), march);
        fs::write(root.join("Halter.STEP"), b"halter").unwrap();
        fs::write(root.join("liesmich.txt"), b"x").unwrap();
        fs::write(root.join(".versteckt.stl"), b"x").unwrap();
        fs::create_dir_all(root.join("Drohne/Teile/Arme")).unwrap();
        fs::write(root.join("Drohne/Rahmen.stl"), b"rahmen").unwrap();
        set_mtime(&root.join("Drohne/Rahmen.stl"), march + 86_400);
        fs::write(root.join("Drohne/Teile/Arme/Arm.stl"), b"arm").unwrap();
        set_mtime(&root.join("Drohne/Teile/Arme/Arm.stl"), march);
        fs::write(root.join("Drohne/foto.jpg"), b"x").unwrap();
        let lib = LibraryService::open(root).unwrap();
        (dir, lib)
    }

    #[test]
    fn sorts_mixed_folder_and_second_run_changes_nothing() {
        let (dir, lib) = mixed_library();
        let root = dir.path();
        let r = import(&lib, ImportOptions::default());
        assert_eq!(r.imported, 4, "{r:?}");
        assert!(r.errors.is_empty(), "{:?}", r.errors);
        assert_eq!(r.project_ids.len(), 3);

        // Lose Dateien wurden verschoben, Datum = Änderungsdatum.
        assert!(!root.join("Benchy.3mf").exists());
        let benchy = root.join("Benchy_2026-03-15/Benchy.3mf");
        assert_eq!(fs::read(&benchy).unwrap(), b"benchy");
        assert!(!root.join("Halter.STEP").exists());
        // Fremddateien bleiben unberührt.
        assert!(root.join("liesmich.txt").exists());
        assert!(root.join(".versteckt.stl").exists());
        // Unterordner bleibt unverändert, verschachtelte Datei mit relativem Pfad.
        assert!(root.join("Drohne/Teile/Arme/Arm.stl").exists());
        assert!(root.join("Drohne/Rahmen.stl").exists());
        assert_eq!(
            file_names(&lib),
            vec![
                "Benchy.3mf",
                "Halter.STEP",
                "Rahmen.stl",
                "Teile/Arme/Arm.stl"
            ]
        );

        let projects = project_rows(&lib);
        let drohne = projects.iter().find(|p| p.0 == "Drohne").unwrap();
        assert_eq!(drohne.1, "Drohne");
        assert_eq!(drohne.2, "2026-03-15T12:00:00.000Z"); // ältestes Änderungsdatum
        let b = projects.iter().find(|p| p.0 == "Benchy").unwrap();
        assert_eq!(b.2, "2026-03-15T12:00:00.000Z");

        // Zweiter Lauf: nichts ändert sich.
        let before = project_rows(&lib);
        let r2 = import(&lib, ImportOptions::default());
        assert_eq!((r2.imported, r2.updated, r2.skipped), (0, 0, 4), "{r2:?}");
        assert_eq!(project_rows(&lib), before);
        assert_eq!(lib.storage_stats().unwrap().version_count, 4);
    }

    #[test]
    fn rescan_detects_changes_new_files_and_loose_saves() {
        let (dir, lib) = mixed_library();
        let root = dir.path();
        import(&lib, ImportOptions::default());

        // Änderung im Projektordner (Fall B), neue Datei (Fall C), lose Datei mit
        // bekanntem Namen (Fall A) und eine ganz neue lose Datei.
        fs::write(root.join("Drohne/Rahmen.stl"), b"rahmen v2").unwrap();
        fs::write(root.join("Drohne/Akku.stl"), b"akku").unwrap();
        fs::write(root.join("benchy.3MF"), b"benchy v2").unwrap();
        fs::write(root.join("Neu.stl"), b"neu").unwrap();

        let r = import(&lib, ImportOptions::default());
        assert_eq!((r.imported, r.updated, r.skipped), (2, 2, 3), "{r:?}");
        assert!(!root.join("benchy.3MF").exists());
        assert_eq!(
            fs::read(root.join("Benchy_2026-03-15/Benchy.3mf")).unwrap(),
            b"benchy v2"
        );
        assert_eq!(project_rows(&lib).len(), 4);
    }

    #[test]
    fn subfolder_option_off_flattens_into_projects() {
        let (dir, lib) = mixed_library();
        let root = dir.path();
        let r = import(
            &lib,
            ImportOptions {
                subfolders_as_projects: false,
                ..Default::default()
            },
        );
        assert_eq!(r.imported, 4);
        assert!(!root.join("Drohne/Rahmen.stl").exists());
        assert!(root.join("Rahmen_2026-03-16/Rahmen.stl").exists());
        assert!(root.join("Arm_2026-03-15/Arm.stl").exists());
        assert!(root.join("Drohne/foto.jpg").exists()); // Fremddateien bleiben
    }

    #[test]
    fn broken_file_does_not_stop_import() {
        let (dir, lib) = mixed_library();
        let root = dir.path();
        fs::write(root.join("Zzz.stl"), b"z").unwrap();
        let date = DateTime::<Local>::from(
            fs::metadata(root.join("Zzz.stl"))
                .unwrap()
                .modified()
                .unwrap(),
        )
        .date_naive()
        .format("%Y-%m-%d")
        .to_string();
        // Unlesbare Datei simulieren (nur Unix): Rechte entziehen.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(root.join("Zzz.stl"), fs::Permissions::from_mode(0o000)).unwrap();
        }
        let r = import(&lib, ImportOptions::default());
        #[cfg(unix)]
        {
            assert_eq!(r.errors.len(), 1, "{r:?}");
            assert_eq!(r.errors[0].path, "Zzz.stl");
            assert_eq!(r.imported, 4);
            assert!(!root.join(format!("Zzz_{date}")).exists());
        }
        #[cfg(not(unix))]
        let _ = (r, date);
    }

    #[test]
    fn counts_supported_files_recursively() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::write(root.join("Benchy.3mf"), b"x").unwrap();
        fs::write(root.join("readme.txt"), b"x").unwrap();
        fs::write(root.join(".hidden.stl"), b"x").unwrap();
        fs::create_dir_all(root.join("Halter/teile")).unwrap();
        fs::write(root.join("Halter/Halter.STEP"), b"x").unwrap();
        fs::write(root.join("Halter/teile/a.stl"), b"x").unwrap();
        fs::create_dir_all(root.join(".printvault/tmp")).unwrap();
        fs::write(root.join(".printvault/tmp/x.stl"), b"x").unwrap();
        fs::create_dir_all(root.join(".git")).unwrap();
        fs::write(root.join(".git/y.stl"), b"x").unwrap();
        assert_eq!(count_candidates(root), 3);
    }
}
