//! Organizer: Projektordner anlegen, Dateien einsortieren und übernehmen.
//!
//! Grundregel: Bevor eine Nutzerdatei verschoben oder ersetzt wird, liegt ihr
//! Inhalt bereits im Object-Store.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use chrono::NaiveDate;

use super::{naming, LibraryError, LibraryService};
use crate::db::queries;
use crate::formats::FileKind;
use crate::vcs::commit::{add_file, commit_working_copy, insert_version};
use crate::vcs::{io_err, BlobInfo, CommitOutcome, ObjectStore, VersionInfo, VersionSource};

/// Nachricht der Sicherung, bevor eine Arbeitskopie durch eine lose Datei ersetzt wird.
pub const BACKUP_BEFORE_ADOPT: &str = "Automatisch gesichert vor dem Übernehmen";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreatedProject {
    pub project_id: String,
    pub name: String,
    pub folder_name: String,
    pub file_id: String,
    pub version: VersionInfo,
}

impl LibraryService {
    /// Lose Datei → neues Projekt `<Stamm>_<Datum>` (Konflikt → `_2`, `_3`, …),
    /// Datei hineinverschieben, Version 1 anlegen.
    pub fn create_project_from_loose(
        &self,
        src: &Path,
        date: NaiveDate,
        created_at: &str,
        source: VersionSource,
        message: &str,
    ) -> Result<CreatedProject, LibraryError> {
        let _guard = self.write_lock()?;
        let file_name = file_name_of(src)?;
        let kind = FileKind::from_path(src)
            .ok_or_else(|| LibraryError::UnsupportedFile(src.to_path_buf()))?;
        let stem = Path::new(&file_name)
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| file_name.clone());

        // 1. Sichern.
        let blob = self.store.store_file(src).map_err(io_err(src))?;

        // 2. Projektordner anlegen.
        let taken = self.taken_folder_names()?;
        let folder_name =
            naming::project_folder_name(&stem, date, |n| taken.contains(&n.to_lowercase()));
        let dir = self.root().join(&folder_name);
        fs::create_dir(&dir).map_err(|e| super::io_err(&dir)(e))?;

        // 3. Verschieben (dem Watcher vorher ankündigen).
        let dest = dir.join(&file_name);
        self.suppress.register(src, None);
        self.suppress.register(&dest, Some(&blob.hash));
        if let Err(e) = move_file(&self.store, src, &dest, &blob) {
            let _ = fs::remove_dir(&dir); // nur wenn leer
            return Err(e);
        }

        // 4. Datenbank.
        let mut conn = self.db.conn()?;
        let tx = conn.transaction()?;
        let project_id = queries::insert_project(&tx, &stem, &folder_name, created_at)?;
        let file_id = queries::insert_file(&tx, &project_id, &file_name, kind)?;
        let version = insert_version(&tx, &file_id, &blob, source, message, None)?;
        // Erstellungsdatum soll das übergebene bleiben (insert_version setzt updated_at).
        tx.execute(
            "UPDATE projects SET updated_at = ?1 WHERE id = ?2",
            rusqlite::params![created_at, project_id],
        )?;
        store_fingerprint(&tx, &file_id, &dest)?;
        queries::refresh_search_index(&tx, &project_id)?;
        tx.commit()?;

        Ok(CreatedProject {
            project_id,
            name: stem,
            folder_name,
            file_id,
            version,
        })
    }

    /// Bestehenden Unterordner unverändert als Projekt übernehmen.
    pub fn adopt_project_folder(
        &self,
        folder_name: &str,
        created_at: &str,
    ) -> Result<String, LibraryError> {
        let _guard = self.write_lock()?;
        let conn = self.db.conn()?;
        let id = queries::insert_project(&conn, folder_name, folder_name, created_at)?;
        queries::refresh_search_index(&conn, &id)?;
        Ok(id)
    }

    /// Datei, die bereits im Projektordner liegt, als neue Datei (Version 1) aufnehmen.
    /// `rel_name` ist der Pfad innerhalb des Projekts mit `/`.
    pub fn add_file_to_project(
        &self,
        project_id: &str,
        folder_name: &str,
        rel_name: &str,
        source: VersionSource,
        message: &str,
    ) -> Result<(String, VersionInfo), LibraryError> {
        let _guard = self.write_lock()?;
        let path = rel_path(self.root(), folder_name, rel_name);
        let kind = FileKind::from_path(&path)
            .ok_or_else(|| LibraryError::UnsupportedFile(path.clone()))?;
        let (file_id, version) = add_file(
            &self.db,
            &self.store,
            project_id,
            rel_name,
            kind,
            &path,
            source,
            message,
        )?;
        let conn = self.db.conn()?;
        store_fingerprint(&conn, &file_id, &path)?;
        queries::refresh_search_index(&conn, project_id)?;
        Ok((file_id, version))
    }

    /// Fall A: Lose Datei mit bekanntem Namen → neue Version der Datei `file_id`.
    /// Ungesicherte Änderungen der Arbeitskopie werden vorher gesichert; danach ersetzt
    /// die lose Datei die Arbeitskopie und verschwindet aus dem Hauptordner.
    pub fn adopt_loose_into_file(
        &self,
        src: &Path,
        file_id: &str,
        source: VersionSource,
        message: &str,
    ) -> Result<CommitOutcome, LibraryError> {
        let _guard = self.write_lock()?;
        let working_copy = self.working_copy_path(file_id)?;

        if working_copy.is_file() {
            commit_working_copy(
                &self.db,
                &self.store,
                file_id,
                &working_copy,
                VersionSource::Manual,
                BACKUP_BEFORE_ADOPT,
            )?;
        }
        let outcome = commit_working_copy(&self.db, &self.store, file_id, src, source, message)?;
        let blob = BlobInfo {
            hash: outcome.version().blob_hash.clone(),
            size: outcome.version().size,
        };

        if let Some(dir) = working_copy.parent() {
            fs::create_dir_all(dir).map_err(|e| super::io_err(dir)(e))?;
        }
        self.suppress.register(src, None);
        self.suppress.register(&working_copy, Some(&blob.hash));
        replace_file(&self.store, src, &working_copy, &blob)?;
        store_fingerprint(&*self.db.conn()?, file_id, &working_copy)?;
        if outcome.is_created() {
            self.apply_retention(file_id)?;
        }
        Ok(outcome)
    }

    /// Hash der Datei prüfen und ggf. neue Version anlegen; merkt den Fingerabdruck.
    pub fn sync_working_copy(
        &self,
        file_id: &str,
        source: VersionSource,
        message: &str,
    ) -> Result<CommitOutcome, LibraryError> {
        let outcome = self.commit_file(file_id, source, message)?;
        let path = self.working_copy_path(file_id)?;
        store_fingerprint(&*self.db.conn()?, file_id, &path)?;
        Ok(outcome)
    }

    /// Fall D: Ein unbekannter Unterordner taucht auf. Gehört er zu einem Projekt,
    /// dessen Ordner verschwunden ist (umbenannt/verschoben)? Erkennung über
    /// gleichen relativen Dateinamen + gleichen Inhalt wie HEAD. Bei Treffer wird
    /// `folder_name` (und ein gleichlautender Anzeigename) aktualisiert.
    pub fn reconcile_moved_folder(
        &self,
        new_folder: &str,
        rel_name: &str,
        path: &Path,
    ) -> Result<Option<String>, LibraryError> {
        let _guard = self.write_lock()?;
        let (folders, files) = {
            let conn = self.db.conn()?;
            (
                queries::project_folders(&conn)?,
                queries::known_files(&conn)?,
            )
        };
        let missing: Vec<(String, String)> = folders
            .into_iter()
            .filter(|(_, folder)| !self.root().join(folder).is_dir())
            .collect();
        if missing.is_empty() {
            return Ok(None);
        }
        let hash = ObjectStore::hash_file(path).map_err(io_err(path))?.hash;
        let found = missing.into_iter().find(|(project_id, _)| {
            files.iter().any(|f| {
                &f.project_id == project_id
                    && naming::eq_ignore_case(&f.file_name, rel_name)
                    && f.head_hash.as_deref() == Some(hash.as_str())
            })
        });
        let Some((project_id, old_folder)) = found else {
            return Ok(None);
        };
        let conn = self.db.conn()?;
        conn.execute(
            "UPDATE projects SET folder_name = ?1,
                 name = CASE WHEN name = ?2 THEN ?1 ELSE name END
             WHERE id = ?3",
            rusqlite::params![new_folder, old_folder, project_id],
        )?;
        queries::refresh_search_index(&conn, &project_id)?;
        tracing::info!(%old_folder, %new_folder, "Projektordner umbenannt erkannt");
        Ok(Some(project_id))
    }

    /// Bereits vergebene Ordnernamen (Festplatte + DB), kleingeschrieben.
    pub(super) fn taken_folder_names(&self) -> Result<HashSet<String>, LibraryError> {
        let mut taken: HashSet<String> = queries::project_folders(&*self.db.conn()?)?
            .into_iter()
            .map(|(_, f)| f.to_lowercase())
            .collect();
        let root = self.root();
        for entry in fs::read_dir(root).map_err(|e| super::io_err(root)(e))? {
            let entry = entry.map_err(|e| super::io_err(root)(e))?;
            taken.insert(entry.file_name().to_string_lossy().to_lowercase());
        }
        Ok(taken)
    }
}

pub(crate) fn rel_path(root: &Path, folder: &str, rel_name: &str) -> PathBuf {
    let mut p = root.join(folder);
    for part in rel_name.split('/') {
        p.push(part);
    }
    p
}

fn file_name_of(path: &Path) -> Result<String, LibraryError> {
    path.file_name()
        .and_then(|n| n.to_str())
        .map(str::to_string)
        .ok_or_else(|| LibraryError::InvalidPathEncoding(path.to_path_buf()))
}

/// Größe + mtime (ns) einer Datei.
pub(crate) fn fingerprint(path: &Path) -> Option<(i64, Option<i64>)> {
    let meta = fs::metadata(path).ok()?;
    let mtime = meta
        .modified()
        .ok()
        .and_then(|m| m.duration_since(UNIX_EPOCH).ok())
        .and_then(|d| i64::try_from(d.as_nanos()).ok());
    Some((i64::try_from(meta.len()).unwrap_or(i64::MAX), mtime))
}

pub(crate) fn store_fingerprint(
    conn: &rusqlite::Connection,
    file_id: &str,
    path: &Path,
) -> Result<(), LibraryError> {
    if let Some((size, mtime)) = fingerprint(path) {
        queries::set_fingerprint(conn, file_id, size, mtime)?;
    }
    Ok(())
}

/// Verschiebt `src` nach `dest` (darf nicht existieren).
fn move_file(
    store: &ObjectStore,
    src: &Path,
    dest: &Path,
    blob: &BlobInfo,
) -> Result<(), LibraryError> {
    if dest.exists() {
        return Err(LibraryError::TargetExists(dest.to_path_buf()));
    }
    let result = replace_file(store, src, dest, blob);
    if result.is_err() && src.exists() && dest.exists() {
        // Kopie angelegt, Original aber nicht entfernbar (z. B. gesperrt):
        // Kopie zurücknehmen, damit ein erneuter Versuch sauber startet.
        let _ = fs::remove_file(dest);
    }
    result
}

/// Setzt `src` an die Stelle von `dest`. Gleicher Datenträger: `rename`.
/// Sonst (oder wenn `rename` scheitert): aus dem geprüften Blob kopieren und das
/// Original nur löschen, wenn es sich seit dem Sichern nicht verändert hat.
fn replace_file(
    store: &ObjectStore,
    src: &Path,
    dest: &Path,
    blob: &BlobInfo,
) -> Result<(), LibraryError> {
    let rename_err = match fs::rename(src, dest) {
        Ok(()) => return Ok(()),
        Err(e) => e,
    };
    tracing::info!(src = %src.display(), error = %rename_err, "rename fehlgeschlagen, kopiere stattdessen");

    let current = ObjectStore::hash_file(src).map_err(io_err(src))?;
    if current.hash != blob.hash {
        return Err(LibraryError::ChangedDuringMove(src.to_path_buf()));
    }
    let staged = store.stage_copy(&blob.hash, dest).map_err(io_err(dest))?;
    staged.commit().map_err(io_err(dest))?;
    if let Err(e) = fs::remove_file(src) {
        // Original gesperrt o. Ä.: Kopie liegt sicher am Ziel, Original bleibt.
        tracing::warn!(src = %src.display(), error = %e, "Original konnte nach dem Kopieren nicht entfernt werden");
        return Err(super::io_err(src)(e));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vcs::history::list_versions;

    fn lib() -> (tempfile::TempDir, LibraryService) {
        let dir = tempfile::tempdir().unwrap();
        let lib = LibraryService::open(dir.path()).unwrap();
        (dir, lib)
    }

    fn day() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 10).unwrap()
    }

    #[test]
    fn loose_file_becomes_project() {
        let (dir, lib) = lib();
        let src = dir.path().join("Benchy.3mf");
        fs::write(&src, b"benchy").unwrap();
        let p = lib
            .create_project_from_loose(
                &src,
                day(),
                "2026-12-10T09:00:00.000Z",
                VersionSource::Watch,
                "Hinzugefügt",
            )
            .unwrap();
        assert_eq!(p.folder_name, "Benchy_2026-12-10");
        assert_eq!(p.name, "Benchy");
        assert!(!src.exists());
        assert_eq!(
            fs::read(dir.path().join("Benchy_2026-12-10/Benchy.3mf")).unwrap(),
            b"benchy"
        );
        assert_eq!(p.version.number, 1);
        assert!(lib.store().contains(&p.version.blob_hash));

        let conn = lib.db().conn().unwrap();
        let hits: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM search_index WHERE search_index MATCH 'benc*'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(hits, 1);
        let created: String = conn
            .query_row(
                "SELECT updated_at FROM projects WHERE id = ?1",
                [&p.project_id],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(created, "2026-12-10T09:00:00.000Z");
    }

    #[test]
    fn folder_conflict_gets_suffix() {
        let (dir, lib) = lib();
        fs::create_dir(dir.path().join("benchy_2026-12-10")).unwrap(); // fremder Ordner, andere Schreibweise
        let src = dir.path().join("Benchy.stl");
        fs::write(&src, b"x").unwrap();
        let p = lib
            .create_project_from_loose(
                &src,
                day(),
                "2026-12-10T09:00:00.000Z",
                VersionSource::Import,
                "Importiert",
            )
            .unwrap();
        assert_eq!(p.folder_name, "Benchy_2026-12-10_2");
    }

    #[test]
    fn loose_file_with_known_name_becomes_new_version() {
        let (dir, lib) = lib();
        let src = dir.path().join("Benchy.3mf");
        fs::write(&src, b"v1").unwrap();
        let p = lib
            .create_project_from_loose(
                &src,
                day(),
                "2026-12-10T09:00:00.000Z",
                VersionSource::Watch,
                "Hinzugefügt",
            )
            .unwrap();
        let wc = dir.path().join(&p.folder_name).join("Benchy.3mf");

        // Slicer speichert erneut in den Hauptordner.
        fs::write(&src, b"v2").unwrap();
        let out = lib
            .adopt_loose_into_file(
                &src,
                &p.file_id,
                VersionSource::Watch,
                "Gespeichert aus Slicer",
            )
            .unwrap();
        assert!(out.is_created());
        assert_eq!(out.version().number, 2);
        assert!(!src.exists());
        assert_eq!(fs::read(&wc).unwrap(), b"v2");

        // Identischer Inhalt: keine neue Version, lose Datei verschwindet trotzdem.
        fs::write(&src, b"v2").unwrap();
        let out = lib
            .adopt_loose_into_file(&src, &p.file_id, VersionSource::Watch, "x")
            .unwrap();
        assert!(!out.is_created());
        assert!(!src.exists());
        assert_eq!(
            list_versions(&lib.db().conn().unwrap(), &p.file_id)
                .unwrap()
                .len(),
            2
        );
    }

    #[test]
    fn adopting_loose_file_backs_up_unsaved_working_copy() {
        let (dir, lib) = lib();
        let src = dir.path().join("Benchy.3mf");
        fs::write(&src, b"v1").unwrap();
        let p = lib
            .create_project_from_loose(
                &src,
                day(),
                "2026-12-10T09:00:00.000Z",
                VersionSource::Watch,
                "Hinzugefügt",
            )
            .unwrap();
        let wc = dir.path().join(&p.folder_name).join("Benchy.3mf");
        fs::write(&wc, b"direkt im Projektordner bearbeitet").unwrap();
        fs::write(&src, b"aus dem Hauptordner").unwrap();

        lib.adopt_loose_into_file(&src, &p.file_id, VersionSource::Watch, "Gespeichert")
            .unwrap();
        let versions = list_versions(&lib.db().conn().unwrap(), &p.file_id).unwrap();
        assert_eq!(versions.len(), 3);
        assert_eq!(versions[1].message, BACKUP_BEFORE_ADOPT);
        assert_eq!(fs::read(&wc).unwrap(), b"aus dem Hauptordner");
    }

    #[test]
    fn renamed_project_folder_is_recognized() {
        let (dir, lib) = lib();
        let src = dir.path().join("Benchy.3mf");
        fs::write(&src, b"v1").unwrap();
        let p = lib
            .create_project_from_loose(
                &src,
                day(),
                "2026-12-10T09:00:00.000Z",
                VersionSource::Watch,
                "x",
            )
            .unwrap();
        fs::rename(
            dir.path().join(&p.folder_name),
            dir.path().join("Mein Benchy"),
        )
        .unwrap();
        let moved = dir.path().join("Mein Benchy/Benchy.3mf");

        // Andere Datei mit gleichem Namen, aber anderem Inhalt → kein Treffer.
        fs::create_dir(dir.path().join("Fremd")).unwrap();
        fs::write(dir.path().join("Fremd/Benchy.3mf"), b"anders").unwrap();
        assert_eq!(
            lib.reconcile_moved_folder("Fremd", "Benchy.3mf", &dir.path().join("Fremd/Benchy.3mf"))
                .unwrap(),
            None
        );

        let hit = lib
            .reconcile_moved_folder("Mein Benchy", "Benchy.3mf", &moved)
            .unwrap();
        assert_eq!(hit.as_deref(), Some(p.project_id.as_str()));
        let folder: String = lib
            .db()
            .conn()
            .unwrap()
            .query_row(
                "SELECT folder_name FROM projects WHERE id = ?1",
                [&p.project_id],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(folder, "Mein Benchy");
    }

    #[test]
    fn own_moves_are_suppressed_for_the_watcher() {
        let (dir, lib) = lib();
        let src = dir.path().join("Benchy.3mf");
        fs::write(&src, b"v1").unwrap();
        let p = lib
            .create_project_from_loose(
                &src,
                day(),
                "2026-12-10T09:00:00.000Z",
                VersionSource::Watch,
                "x",
            )
            .unwrap();
        assert!(lib.suppress().is_suppressed(&src));
        assert!(lib
            .suppress()
            .is_suppressed(&dir.path().join(&p.folder_name).join("Benchy.3mf")));
    }

    #[test]
    fn unsupported_file_is_rejected_untouched() {
        let (dir, lib) = lib();
        let src = dir.path().join("notiz.txt");
        fs::write(&src, b"x").unwrap();
        assert!(matches!(
            lib.create_project_from_loose(
                &src,
                day(),
                "2026-12-10T09:00:00.000Z",
                VersionSource::Watch,
                "x"
            ),
            Err(LibraryError::UnsupportedFile(_))
        ));
        assert!(src.exists());
    }
}
