//! „Zuletzt gelöscht“: Gelöschte Projekte bleiben samt Verlauf 30 Tage erhalten.
//!
//! - `MoveToTrash`: Der Projektordner wandert nach `.printvault/trash/<id>/<Ordner>`.
//! - `LibraryOnly`: Der Ordner bleibt liegen und wird ignoriert.
//! - Endgültig löschen: Ein Ordner aus `.printvault/trash` geht in den Papierkorb
//!   des Systems, der Verlauf wird aus der Datenbank entfernt.

use std::fs;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Duration, SecondsFormat, Utc};
use rusqlite::{params, OptionalExtension};
use serde::Serialize;

use super::manage::DeleteMode;
use super::organizer::rel_path;
use super::{io_err, LibraryError, LibraryService};
use crate::db::queries;

/// So lange bleiben gelöschte Projekte wiederherstellbar.
pub const KEEP_DAYS: i64 = 30;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrashedProject {
    pub id: String,
    pub name: String,
    pub deleted_at: String,
    /// Ab dann wird endgültig gelöscht (ISO 8601, UTC).
    pub purge_at: String,
    pub file_count: u32,
    pub version_count: u32,
    /// Der Projektordner liegt noch in der Bibliothek (nur entfernt, nicht gelöscht).
    pub folder_kept: bool,
    pub thumbnail_path: Option<String>,
}

fn purge_date(deleted_at: &str) -> String {
    DateTime::parse_from_rfc3339(deleted_at)
        .map(|d| {
            (d.with_timezone(&Utc) + Duration::days(KEEP_DAYS))
                .to_rfc3339_opts(SecondsFormat::Millis, true)
        })
        .unwrap_or_default()
}

/// In den Papierkorb des Betriebssystems. Tests sollen den echten nicht füllen.
fn system_trash(path: &Path) -> Result<(), LibraryError> {
    #[cfg(test)]
    return fs::remove_dir_all(path).map_err(io_err(path));
    #[cfg(not(test))]
    trash::delete(path).map_err(|e| LibraryError::Trash(e.to_string()))
}

struct Deleted {
    folder: String,
    cover_image: Option<String>,
}

impl LibraryService {
    fn trash_slot(&self, id: &str) -> Result<PathBuf, LibraryError> {
        if !super::naming::is_safe_component(id) {
            return Err(LibraryError::UnsafePath(id.into()));
        }
        Ok(self.layout.trash_dir().join(id))
    }

    /// Legt ein Projekt samt Verlauf in „Zuletzt gelöscht“.
    pub fn delete_project(&self, id: &str, mode: DeleteMode) -> Result<(), LibraryError> {
        let _op = self.begin_operation()?;
        let _guard = self.write_lock()?;
        let folder: String = self
            .db
            .conn()?
            .query_row(
                "SELECT folder_name FROM projects WHERE id = ?1 AND deleted_at IS NULL",
                [id],
                |r| r.get(0),
            )
            .optional()?
            .ok_or_else(|| LibraryError::ProjectNotFound(id.into()))?;
        let path = self.safe_project_dir(&folder)?;
        let slot = self.trash_slot(id)?;
        let parked = slot.join(&folder);

        let moved = mode == DeleteMode::MoveToTrash && path.exists();
        if moved {
            fs::create_dir_all(&slot).map_err(io_err(&slot))?;
            self.suppress_tree(&path, &parked);
            fs::rename(&path, &parked).map_err(io_err(&path))?;
        }
        let keep_folder = mode == DeleteMode::LibraryOnly && path.exists();
        if let Err(e) = self.mark_deleted(id, &folder, keep_folder) {
            if moved {
                let _ = fs::rename(&parked, &path);
            }
            return Err(e);
        }
        tracing::info!(%folder, ?mode, "Projekt gelöscht (wiederherstellbar)");
        Ok(())
    }

    fn mark_deleted(&self, id: &str, folder: &str, ignore: bool) -> Result<(), LibraryError> {
        let conn = self.db.conn()?;
        let tx = conn.unchecked_transaction()?;
        let now = crate::vcs::now_iso();
        tx.execute(
            "UPDATE projects SET deleted_at = ?1, deleted_folder = ?2, folder_name = ?3
             WHERE id = ?4",
            params![now, folder, format!("deleted-{id}"), id],
        )?;
        tx.execute("DELETE FROM search_index WHERE project_id = ?1", [id])?;
        if ignore {
            tx.execute(
                "INSERT OR REPLACE INTO ignored_folders (folder_name, ignored_at) VALUES (?1, ?2)",
                params![folder, now],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn list_trash(&self) -> Result<Vec<TrashedProject>, LibraryError> {
        let conn = self.db.conn()?;
        let mut stmt = conn.prepare(
            "SELECT p.id, p.name, p.deleted_at,
               (SELECT COUNT(*) FROM files f WHERE f.project_id = p.id AND f.deleted_at IS NULL),
               (SELECT COUNT(*) FROM versions v JOIN files f ON f.id = v.file_id
                  WHERE f.project_id = p.id),
               p.deleted_folder, p.cover_image,
               (SELECT t.path FROM files f JOIN thumbnails t ON t.version_id = f.head_version_id
                  WHERE f.project_id = p.id ORDER BY (f.id = p.cover_file_id) DESC LIMIT 1)
             FROM projects p WHERE p.deleted_at IS NOT NULL
             ORDER BY p.deleted_at DESC",
        )?;
        let rows = stmt.query_map([], |r| {
            let id: String = r.get(0)?;
            let deleted_at: String = r.get(2)?;
            let folder: Option<String> = r.get(5)?;
            let cover: Option<String> = r.get(6)?;
            let thumb: Option<String> = r.get(7)?;
            let parked = self.layout.trash_dir().join(&id).is_dir();
            Ok(TrashedProject {
                purge_at: purge_date(&deleted_at),
                folder_kept: !parked && folder.is_some_and(|f| self.root().join(f).is_dir()),
                thumbnail_path: cover
                    .map(|c| self.layout.covers_dir().join(c))
                    .or_else(|| thumb.map(|t| self.layout.thumbnails_dir().join(t)))
                    .map(|p| p.to_string_lossy().into_owned()),
                id,
                name: r.get(1)?,
                deleted_at,
                file_count: r.get(3)?,
                version_count: r.get(4)?,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    fn deleted_row(&self, id: &str) -> Result<Deleted, LibraryError> {
        self.db
            .conn()?
            .query_row(
                "SELECT COALESCE(deleted_folder, name), cover_image FROM projects
                 WHERE id = ?1 AND deleted_at IS NOT NULL",
                [id],
                |r| {
                    Ok(Deleted {
                        folder: r.get(0)?,
                        cover_image: r.get(1)?,
                    })
                },
            )
            .optional()?
            .ok_or_else(|| LibraryError::ProjectNotFound(id.into()))
    }

    /// Holt ein Projekt samt Verlauf zurück. Fehlende Arbeitskopien werden aus
    /// dem Object-Store neu geschrieben. Ist der Ordnername inzwischen vergeben,
    /// bekommt der Ordner ein Suffix (`_2`, …).
    pub fn restore_project(&self, id: &str) -> Result<String, LibraryError> {
        let _op = self.begin_operation()?;
        let _guard = self.write_lock()?;
        let original = self.deleted_row(id)?.folder;
        let slot = self.trash_slot(id)?;
        let parked = slot.join(&original);
        let original_path = self.safe_project_dir(&original)?;

        let in_use = queries::project_folders(&*self.db.conn()?)?
            .iter()
            .any(|(_, f)| super::naming::eq_ignore_case(f, &original));
        // Der Ordner liegt noch da und gehört niemandem → einfach wieder benutzen.
        let reuse = !parked.is_dir() && original_path.is_dir() && !in_use;
        let folder = if reuse {
            original.clone()
        } else {
            let taken = self.taken_folder_names()?;
            if taken.contains(&original.to_lowercase()) {
                (2u32..)
                    .map(|n| format!("{original}_{n}"))
                    .find(|c| !taken.contains(&c.to_lowercase()))
                    .unwrap_or_else(|| format!("{original}_{id}"))
            } else {
                original.clone()
            }
        };
        let target = self.safe_project_dir(&folder)?;
        let moved = parked.is_dir();
        if moved {
            self.suppress_tree(&parked, &target);
            fs::rename(&parked, &target).map_err(io_err(&parked))?;
        } else {
            fs::create_dir_all(&target).map_err(io_err(&target))?;
        }

        let done = self
            .write_missing_copies(id, &folder)
            .and_then(|()| self.mark_restored(id, &folder, reuse));
        if let Err(e) = done {
            if moved {
                let _ = fs::rename(&target, &parked);
            }
            return Err(e);
        }
        let _ = fs::remove_dir(&slot); // nur wenn leer
        tracing::info!(%folder, "Projekt wiederhergestellt");
        Ok(folder)
    }

    fn write_missing_copies(&self, id: &str, folder: &str) -> Result<(), LibraryError> {
        let files: Vec<(String, String)> = {
            let conn = self.db.conn()?;
            let mut stmt = conn.prepare(
                "SELECT f.file_name, v.blob_hash FROM files f
                 JOIN versions v ON v.id = f.head_version_id
                 WHERE f.project_id = ?1 AND f.deleted_at IS NULL",
            )?;
            let rows = stmt.query_map([id], |r| Ok((r.get(0)?, r.get(1)?)))?;
            rows.collect::<Result<_, _>>()?
        };
        for (name, hash) in files {
            let dest = rel_path(self.root(), folder, &name);
            if dest.exists() {
                continue;
            }
            if let Some(dir) = dest.parent() {
                fs::create_dir_all(dir).map_err(io_err(dir))?;
            }
            self.suppress.register(&dest, Some(&hash));
            let blob = self.store.blob_path(&hash);
            let staged = self
                .store
                .stage_copy(&hash, &dest)
                .map_err(|e| crate::vcs::blob_read_err(&hash, &blob, e))?;
            staged.commit().map_err(io_err(&dest))?;
        }
        Ok(())
    }

    fn mark_restored(&self, id: &str, folder: &str, unignore: bool) -> Result<(), LibraryError> {
        let conn = self.db.conn()?;
        let tx = conn.unchecked_transaction()?;
        tx.execute(
            "UPDATE projects SET deleted_at = NULL, deleted_folder = NULL, folder_name = ?1
             WHERE id = ?2",
            params![folder, id],
        )?;
        if unignore {
            tx.execute(
                "DELETE FROM ignored_folders WHERE folder_name = ?1",
                [folder],
            )?;
        }
        queries::refresh_search_index(&tx, id)?;
        tx.commit()?;
        Ok(())
    }

    /// Gelöschtes Projekt, dessen (ignorierter) Ordner `folder` noch daliegt.
    pub(super) fn trashed_by_folder(&self, folder: &str) -> Result<Option<String>, LibraryError> {
        Ok(self
            .db
            .conn()?
            .query_row(
                "SELECT id FROM projects WHERE deleted_at IS NOT NULL AND deleted_folder = ?1
                 ORDER BY deleted_at DESC LIMIT 1",
                [folder],
                |r| r.get(0),
            )
            .optional()?)
    }

    /// Endgültig löschen: Der Verlauf wird entfernt, ein beiseitegelegter Ordner
    /// geht in den Papierkorb des Systems. Die Blobs räumt `run_gc` auf.
    pub fn purge_project(&self, id: &str) -> Result<(), LibraryError> {
        let _op = self.begin_operation()?;
        let _guard = self.write_lock()?;
        let row = self.deleted_row(id)?;
        let slot = self.trash_slot(id)?;
        let parked = slot.join(&row.folder);
        if parked.is_dir() {
            system_trash(&parked)?;
        }
        let _ = fs::remove_dir(&slot);

        let conn = self.db.conn()?;
        let tx = conn.unchecked_transaction()?;
        tx.execute(
            "UPDATE blobs SET refcount = refcount - (
                 SELECT COUNT(*) FROM versions v JOIN files f ON f.id = v.file_id
                 WHERE f.project_id = ?1 AND v.blob_hash = blobs.hash)
             WHERE hash IN (SELECT v.blob_hash FROM versions v JOIN files f ON f.id = v.file_id
                            WHERE f.project_id = ?1)",
            [id],
        )?;
        // Erst die Kopfzeiger lösen, dann Versionen (Parent-Verweise) und Projekt.
        tx.execute(
            "UPDATE files SET head_version_id = NULL WHERE project_id = ?1",
            [id],
        )?;
        tx.execute(
            "UPDATE versions SET parent_id = NULL, restored_from = NULL
             WHERE file_id IN (SELECT id FROM files WHERE project_id = ?1)",
            [id],
        )?;
        tx.execute("DELETE FROM search_index WHERE project_id = ?1", [id])?;
        tx.execute("DELETE FROM projects WHERE id = ?1", [id])?;
        tx.execute(
            "DELETE FROM tags WHERE id NOT IN (SELECT tag_id FROM project_tags)",
            [],
        )?;
        tx.commit()?;
        drop(conn);
        if let Some(image) = row.cover_image {
            self.remove_cover_file(&image);
        }
        tracing::info!(folder = %row.folder, "Projekt endgültig gelöscht");
        Ok(())
    }

    /// Leert „Zuletzt gelöscht“. Liefert die Anzahl gelöschter Projekte.
    pub fn empty_trash(&self) -> Result<u32, LibraryError> {
        let ids = self.trashed_before(None)?;
        for id in &ids {
            self.purge_project(id)?;
        }
        Ok(ids.len() as u32)
    }

    /// Löscht endgültig, was die Frist überschritten hat. Fehler einzelner
    /// Projekte werden protokolliert, das Projekt bleibt dann erhalten.
    pub fn purge_expired(&self, now: DateTime<Utc>) -> Result<u32, LibraryError> {
        let limit = (now - Duration::days(KEEP_DAYS)).to_rfc3339_opts(SecondsFormat::Millis, true);
        let mut purged = 0;
        for id in self.trashed_before(Some(&limit))? {
            match self.purge_project(&id) {
                Ok(()) => purged += 1,
                Err(e) => tracing::warn!(%id, error = %e, "Abgelaufenes Projekt nicht gelöscht"),
            }
        }
        Ok(purged)
    }

    fn trashed_before(&self, limit: Option<&str>) -> Result<Vec<String>, LibraryError> {
        let conn = self.db.conn()?;
        let mut stmt = conn.prepare(
            "SELECT id FROM projects WHERE deleted_at IS NOT NULL
               AND (?1 IS NULL OR deleted_at <= ?1)",
        )?;
        let rows = stmt.query_map([limit], |r| r.get(0))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::importer::{run_import, ImportOptions};
    use crate::library::projects::ProjectQuery;
    use crate::vcs::VersionSource;

    struct Env {
        dir: tempfile::TempDir,
        lib: LibraryService,
        pid: String,
        fid: String,
    }

    /// Projekt „Benchy“ mit zwei Versionen, Tag und einer Fremddatei im Ordner.
    fn env() -> Env {
        let dir = tempfile::tempdir().unwrap();
        let lib = LibraryService::open(dir.path()).unwrap();
        let src = dir.path().join("Benchy.stl");
        fs::write(&src, "solid a\nendsolid\n").unwrap();
        let day = chrono::NaiveDate::from_ymd_opt(2026, 12, 10).unwrap();
        let p = lib
            .create_project_from_loose(
                &src,
                day,
                "2026-12-10T09:00:00.000Z",
                VersionSource::Import,
                "x",
            )
            .unwrap();
        let folder = dir.path().join("Benchy_2026-12-10");
        fs::write(folder.join("Benchy.stl"), "solid b\nendsolid\n").unwrap();
        fs::write(folder.join("foto.txt"), "gehört dem Nutzer").unwrap();
        lib.commit_file(&p.file_id, VersionSource::Watch, "y")
            .unwrap();
        lib.set_tags(&p.project_id, &["deko".into()]).unwrap();
        Env {
            dir,
            lib,
            pid: p.project_id,
            fid: p.file_id,
        }
    }

    fn rescan(lib: &LibraryService) -> u64 {
        run_import(lib, ImportOptions::default(), &mut |_| {})
            .unwrap()
            .imported
    }

    #[test]
    fn delete_hides_project_and_restore_brings_back_history() {
        let e = env();
        e.lib
            .delete_project(&e.pid, DeleteMode::MoveToTrash)
            .unwrap();
        assert!(!e.dir.path().join("Benchy_2026-12-10").exists());
        assert_eq!(e.lib.project_count().unwrap(), 0);
        assert_eq!(
            e.lib.list_projects(&ProjectQuery::default()).unwrap().total,
            0
        );
        assert!(e.lib.list_tags().unwrap().is_empty());
        assert!(e.lib.get_project(&e.pid).is_err());
        assert_eq!(rescan(&e.lib), 0, "Papierkorb wird nicht eingelesen");
        let verify = e.lib.verify().unwrap();
        assert!(verify.is_clean(), "{verify:?}");

        let trash = e.lib.list_trash().unwrap();
        assert_eq!(trash.len(), 1);
        assert_eq!((trash[0].file_count, trash[0].version_count), (1, 2));
        assert!(!trash[0].folder_kept);
        assert!(trash[0].purge_at > trash[0].deleted_at);

        // Aufräumen darf den Verlauf nicht anfassen.
        assert_eq!(e.lib.run_gc().unwrap().removed_blobs, 0);

        let folder = e.lib.restore_project(&e.pid).unwrap();
        assert_eq!(folder, "Benchy_2026-12-10");
        let dir = e.dir.path().join(folder);
        assert_eq!(
            fs::read_to_string(dir.join("Benchy.stl")).unwrap(),
            "solid b\nendsolid\n"
        );
        assert!(dir.join("foto.txt").is_file());
        assert_eq!(e.lib.list_versions(&e.fid).unwrap().len(), 2);
        assert_eq!(e.lib.list_tags().unwrap()[0].value, "deko");
        assert!(e.lib.list_trash().unwrap().is_empty());
        assert_eq!(rescan(&e.lib), 0);
    }

    #[test]
    fn restore_uses_free_folder_name_when_taken() {
        let e = env();
        e.lib
            .delete_project(&e.pid, DeleteMode::MoveToTrash)
            .unwrap();
        fs::create_dir(e.dir.path().join("Benchy_2026-12-10")).unwrap();
        assert_eq!(
            e.lib.restore_project(&e.pid).unwrap(),
            "Benchy_2026-12-10_2"
        );
    }

    #[test]
    fn library_only_restores_in_place_also_via_unignore() {
        let e = env();
        let file = e.dir.path().join("Benchy_2026-12-10/Benchy.stl");
        e.lib
            .delete_project(&e.pid, DeleteMode::LibraryOnly)
            .unwrap();
        assert!(file.is_file());
        assert!(e.lib.list_trash().unwrap()[0].folder_kept);
        fs::remove_file(&file).unwrap(); // fehlende Arbeitskopie kommt aus dem Verlauf

        e.lib.unignore_folder("Benchy_2026-12-10").unwrap();
        assert!(file.is_file());
        assert!(e.lib.list_ignored_folders().unwrap().is_empty());
        assert_eq!(e.lib.list_versions(&e.fid).unwrap().len(), 2);
    }

    #[test]
    fn purge_removes_history_only_after_deadline() {
        let e = env();
        assert!(
            e.lib.purge_project(&e.pid).is_err(),
            "nur aus dem Papierkorb"
        );
        e.lib
            .delete_project(&e.pid, DeleteMode::MoveToTrash)
            .unwrap();
        assert_eq!(
            e.lib
                .purge_expired(Utc::now() + Duration::days(29))
                .unwrap(),
            0
        );
        assert_eq!(
            e.lib
                .purge_expired(Utc::now() + Duration::days(31))
                .unwrap(),
            1
        );
        assert!(e.lib.list_trash().unwrap().is_empty());
        assert!(!e.lib.layout().trash_dir().join(&e.pid).exists());
        assert_eq!(e.lib.run_gc().unwrap().removed_blobs, 2);
    }
}
