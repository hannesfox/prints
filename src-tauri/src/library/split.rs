//! Fall A hat danebengegriffen: Eine lose Datei wurde nur wegen des gleichen
//! Namens zur neuen Version eines fremden Projekts. Hier wird diese Version
//! wieder herausgelöst und als eigenes Projekt abgelegt.

use std::fs;

use rusqlite::params;

use super::dropin::DroppedProject;
use super::organizer::{rel_path, store_fingerprint};
use super::{io_err, naming, LibraryError, LibraryService};
use crate::db::queries;
use crate::formats::FileKind;
use crate::vcs::commit::insert_version;
use crate::vcs::{gc, history, BlobInfo, ObjectStore, VcsError, VersionSource};
use crate::watcher::MSG_ADDED;

impl LibraryService {
    /// Macht aus der neuesten Version einer Datei ein eigenes Projekt. Die Datei
    /// im bisherigen Projekt steht danach wieder auf der Version davor.
    pub fn split_version(&self, version_id: &str) -> Result<DroppedProject, LibraryError> {
        let _op = self.begin_operation()?;
        let _guard = self.write_lock()?;
        let (version, parent, loc) = {
            let conn = self.db.conn()?;
            let v = history::get_version(&conn, version_id)?;
            let parent_id = v.parent_id.clone().filter(|_| v.is_head);
            let parent = history::get_version(&conn, &parent_id.ok_or(LibraryError::CannotSplit)?)?;
            let loc = queries::file_location(&conn, &v.file_id)?
                .ok_or_else(|| VcsError::FileNotFound(v.file_id.clone()))?;
            (v, parent, loc)
        };
        let working_copy = rel_path(self.root(), &loc.folder_name, &loc.file_name);
        if working_copy.is_file() {
            // Inzwischen weiterbearbeitet: nichts überschreiben.
            let current = ObjectStore::hash_file(&working_copy).map_err(io_err(&working_copy))?;
            if current.hash != version.blob_hash {
                return Err(LibraryError::CannotSplit);
            }
        }

        // 1. Neuer Projektordner mit dem herausgelösten Inhalt.
        let file_name = loc
            .file_name
            .rsplit('/')
            .next()
            .unwrap_or(&loc.file_name)
            .to_string();
        let path_name = std::path::Path::new(&file_name);
        let kind = FileKind::from_path(path_name)
            .ok_or_else(|| LibraryError::UnsupportedFile(path_name.to_path_buf()))?;
        let name = path_name
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| file_name.clone());
        let taken = self.taken_folder_names()?;
        let today = chrono::Local::now().date_naive();
        let folder =
            naming::project_folder_name(&name, today, |n| taken.contains(&n.to_lowercase()));
        let dir = self.safe_project_dir(&folder)?;
        let dest = dir.join(&file_name);

        let copy = |hash: &str, to: &std::path::Path| {
            let blob = self.store.blob_path(hash);
            self.store
                .stage_copy(hash, to)
                .map_err(|e| LibraryError::from(crate::vcs::blob_read_err(hash, &blob, e)))
        };
        if let Some(d) = working_copy.parent() {
            fs::create_dir_all(d).map_err(io_err(d))?;
        }
        let previous = copy(&parent.blob_hash, &working_copy)?;
        fs::create_dir(&dir).map_err(io_err(&dir))?;
        self.suppress.register(&dest, Some(&version.blob_hash));
        let result = copy(&version.blob_hash, &dest)
            .and_then(|s| s.commit().map_err(io_err(&dest)))
            .and_then(|_| {
                // 2. Datenbank: neues Projekt anlegen, Version im alten entfernen.
                let conn = self.db.conn()?;
                let tx = conn.unchecked_transaction()?;
                let now = crate::vcs::now_iso();
                let project_id = queries::insert_project(&tx, &name, &folder, &now)?;
                let file_id = queries::insert_file(&tx, &project_id, &file_name, kind)?;
                let blob = BlobInfo {
                    hash: version.blob_hash.clone(),
                    size: version.size,
                };
                insert_version(&tx, &file_id, &blob, VersionSource::Watch, MSG_ADDED, None)?;
                store_fingerprint(&tx, &file_id, &dest)?;
                queries::refresh_search_index(&tx, &project_id)?;

                tx.execute(
                    "UPDATE files SET head_version_id = ?1, seen_size = NULL, seen_mtime_ns = NULL
                     WHERE id = ?2",
                    params![parent.id, version.file_id],
                )?;
                gc::delete_version(&tx, &version.id, Some(&parent.id), &version.blob_hash)?;
                tx.execute(
                    "UPDATE projects SET updated_at = COALESCE(
                       (SELECT MAX(v.created_at) FROM files f
                        JOIN versions v ON v.id = f.head_version_id
                        WHERE f.project_id = projects.id AND f.deleted_at IS NULL), updated_at)
                     WHERE id = ?1",
                    [&loc.project_id],
                )?;
                tx.commit()?;
                Ok(project_id)
            });
        let project_id = match result {
            Ok(id) => id,
            Err(e) => {
                // Der Inhalt liegt weiter im Object-Store und in der Arbeitskopie.
                let _ = fs::remove_file(&dest);
                let _ = fs::remove_dir(&dir);
                return Err(e);
            }
        };

        // 3. Arbeitskopie im bisherigen Projekt zurücksetzen.
        self.suppress
            .register(&working_copy, Some(&parent.blob_hash));
        previous.commit().map_err(io_err(&working_copy))?;
        store_fingerprint(&*self.db.conn()?, &version.file_id, &working_copy)?;
        tracing::info!(from = %loc.folder_name, to = %folder, "Version als eigenes Projekt abgelegt");
        Ok(DroppedProject { project_id, name })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_restores_old_project_and_keeps_content() {
        let dir = tempfile::tempdir().unwrap();
        let lib = LibraryService::open(dir.path()).unwrap();
        let src = dir.path().join("Deckel.stl");
        let day = chrono::NaiveDate::from_ymd_opt(2026, 12, 10).unwrap();
        fs::write(&src, "solid dose\nendsolid\n").unwrap();
        let p = lib
            .create_project_from_loose(
                &src,
                day,
                "2026-12-10T09:00:00.000Z",
                VersionSource::Watch,
                "x",
            )
            .unwrap();
        assert!(matches!(
            lib.split_version(&p.version.id),
            Err(LibraryError::CannotSplit)
        ));

        fs::write(&src, "solid kiste\nendsolid\n").unwrap();
        let v2 = lib
            .adopt_loose_into_file(&src, &p.file_id, VersionSource::Watch, "y")
            .unwrap()
            .version()
            .clone();
        let new = lib.split_version(&v2.id).unwrap();

        let old = dir.path().join("Deckel_2026-12-10/Deckel.stl");
        assert_eq!(fs::read_to_string(old).unwrap(), "solid dose\nendsolid\n");
        let versions = lib.list_versions(&p.file_id).unwrap();
        assert_eq!(versions.len(), 1);
        assert!(versions[0].is_head);

        let detail = lib.get_project(&new.project_id).unwrap();
        let copy = dir.path().join(&detail.folder_name).join("Deckel.stl");
        assert_eq!(fs::read_to_string(copy).unwrap(), "solid kiste\nendsolid\n");
        assert_eq!(lib.run_gc().unwrap().removed_blobs, 0);
        assert!(lib.verify().unwrap().is_clean());
        let again =
            crate::library::importer::run_import(&lib, Default::default(), &mut |_| {}).unwrap();
        assert_eq!((again.imported, again.updated), (0, 0));
    }

    #[test]
    fn changed_working_copy_is_not_touched() {
        let dir = tempfile::tempdir().unwrap();
        let lib = LibraryService::open(dir.path()).unwrap();
        let src = dir.path().join("a.stl");
        let day = chrono::NaiveDate::from_ymd_opt(2026, 12, 10).unwrap();
        fs::write(&src, "1").unwrap();
        let p = lib
            .create_project_from_loose(&src, day, "2026-12-10T09:00:00Z", VersionSource::Watch, "x")
            .unwrap();
        let wc = dir.path().join("a_2026-12-10/a.stl");
        fs::write(&wc, "2").unwrap();
        let v2 = lib
            .commit_file(&p.file_id, VersionSource::Watch, "y")
            .unwrap();
        fs::write(&wc, "3").unwrap();
        assert!(matches!(
            lib.split_version(&v2.version().id),
            Err(LibraryError::CannotSplit)
        ));
        assert_eq!(fs::read_to_string(&wc).unwrap(), "3");
    }
}
