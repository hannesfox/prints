//! Projekte verwalten: umbenennen, löschen (Papierkorb oder nur aus der
//! Bibliothek), ignorierte Ordner, Arbeitskopie aus der Prüfung übernehmen.

use std::collections::HashSet;
use std::fs;
use std::path::Path;

use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use walkdir::WalkDir;

use super::{io_err, naming, LibraryError, LibraryService};
use crate::db::queries;
use crate::vcs::{gc, CommitOutcome, VersionSource};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeleteMode {
    /// Ordner bleibt auf der Festplatte und wird künftig ignoriert.
    LibraryOnly,
    /// Ordner in den Papierkorb des Systems.
    MoveToTrash,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IgnoredFolder {
    pub folder_name: String,
    pub ignored_at: String,
}

/// Datumsteil am Ende eines Ordnernamens: `_JJJJ-MM-TT` oder `_JJJJ-MM-TT_n`.
fn date_suffix(folder: &str) -> Option<&str> {
    let bytes = folder.as_bytes();
    // Von hinten: optionales `_<Ziffern>`, davor `_JJJJ-MM-TT`.
    let mut end = folder.len();
    if let Some(pos) = folder.rfind('_') {
        let tail = &folder[pos + 1..];
        if !tail.is_empty() && tail.len() <= 4 && tail.bytes().all(|b| b.is_ascii_digit()) {
            end = pos;
        }
    }
    if end < 11 {
        return None;
    }
    let start = end - 11;
    let cand = &bytes[start..end];
    let ok = cand[0] == b'_'
        && cand[5] == b'-'
        && cand[8] == b'-'
        && cand
            .iter()
            .enumerate()
            .all(|(i, b)| matches!(i, 0 | 5 | 8) || b.is_ascii_digit());
    ok.then(|| &folder[start..end])
}

/// Neuer Ordnername für einen umbenannten Projektnamen. Ein Datumsteil des alten
/// Ordners bleibt erhalten; bei Konflikten `_2`, `_3`, …
pub fn renamed_folder(old_folder: &str, new_name: &str, taken: impl Fn(&str) -> bool) -> String {
    let date = date_suffix(old_folder).unwrap_or("");
    let room = naming::MAX_FOLDER_CHARS.saturating_sub(date.chars().count() + 4);
    let stem: String = naming::sanitize(new_name).chars().take(room).collect();
    let stem = naming::sanitize(&stem); // nach dem Kürzen erneut (Punkte/Leerzeichen am Ende)
    let base = format!("{stem}{date}");
    if !taken(&base) {
        return base;
    }
    (2u32..)
        .map(|n| format!("{base}_{n}"))
        .find(|c| !taken(c))
        .unwrap_or(base)
}

pub(crate) fn ignored_folders(conn: &Connection) -> Result<HashSet<String>, rusqlite::Error> {
    let mut stmt = conn.prepare("SELECT folder_name FROM ignored_folders")?;
    let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
    rows.map(|r| r.map(|s| s.to_lowercase())).collect()
}

impl LibraryService {
    /// Ändert Anzeigename und Ordnername. Liefert den neuen Ordnernamen.
    pub fn rename_project(&self, id: &str, name: &str) -> Result<String, LibraryError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(LibraryError::InvalidName);
        }
        let _op = self.begin_operation()?;
        let _guard = self.write_lock()?;
        let old_folder: String = self
            .db
            .conn()?
            .query_row(
                "SELECT folder_name FROM projects WHERE id = ?1",
                [id],
                |r| r.get(0),
            )
            .optional()?
            .ok_or_else(|| LibraryError::ProjectNotFound(id.into()))?;

        let taken = self.taken_folder_names()?;
        let own = old_folder.to_lowercase();
        let mut new_folder = renamed_folder(&old_folder, name, |c| {
            let c = c.to_lowercase();
            c != own && taken.contains(&c)
        });
        let root = self.root();
        let old_path = self.safe_project_dir(&old_folder)?;
        if new_folder != old_folder && old_path.is_dir() {
            let new_path = root.join(&new_folder);
            self.suppress_tree(&old_path, &new_path);
            if naming::eq_ignore_case(&new_folder, &old_folder) {
                // Nur Groß-/Kleinschreibung: über einen Zwischennamen (macOS/Windows).
                let tmp = root.join(format!(".{}.rename", uuid::Uuid::new_v4()));
                fs::rename(&old_path, &tmp).map_err(io_err(&old_path))?;
                if let Err(e) = fs::rename(&tmp, &new_path) {
                    let _ = fs::rename(&tmp, &old_path);
                    return Err(io_err(&new_path)(e));
                }
            } else {
                fs::rename(&old_path, &new_path).map_err(io_err(&old_path))?;
            }
        } else if !old_path.is_dir() {
            // Ordner fehlt gerade: nur den Anzeigenamen ändern.
            new_folder = old_folder.clone();
        }

        let conn = self.db.conn()?;
        let tx = conn.unchecked_transaction()?;
        tx.execute(
            "UPDATE projects SET name = ?1, folder_name = ?2 WHERE id = ?3",
            params![name, new_folder, id],
        )?;
        queries::refresh_search_index(&tx, id)?;
        tx.commit()?;
        tracing::info!(%old_folder, %new_folder, "Projekt umbenannt");
        Ok(new_folder)
    }

    /// Alle Dateien eines Ordnerbaums (alter + neuer Ort) kurz unterdrücken.
    fn suppress_tree(&self, old: &Path, new: &Path) {
        self.suppress.register(old, None);
        self.suppress.register(new, None);
        for e in WalkDir::new(old).into_iter().filter_map(Result::ok) {
            if let Ok(rel) = e.path().strip_prefix(old) {
                self.suppress.register(e.path(), None);
                self.suppress.register(&new.join(rel), None);
            }
        }
    }

    /// Entfernt ein Projekt aus der Bibliothek. Der Verlauf wird gelöscht; die
    /// Blobs bleiben bis zum nächsten Aufräumen (`run_gc`) erhalten.
    pub fn delete_project(&self, id: &str, mode: DeleteMode) -> Result<(), LibraryError> {
        let _op = self.begin_operation()?;
        let _guard = self.write_lock()?;
        let folder: String = self
            .db
            .conn()?
            .query_row(
                "SELECT folder_name FROM projects WHERE id = ?1",
                [id],
                |r| r.get(0),
            )
            .optional()?
            .ok_or_else(|| LibraryError::ProjectNotFound(id.into()))?;
        let path = self.safe_project_dir(&folder)?;

        if mode == DeleteMode::MoveToTrash && path.exists() {
            self.suppress_tree(&path, &path);
            trash::delete(&path).map_err(|e| LibraryError::Trash(e.to_string()))?;
        }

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
        if mode == DeleteMode::LibraryOnly && path.exists() {
            tx.execute(
                "INSERT OR REPLACE INTO ignored_folders (folder_name, ignored_at) VALUES (?1, ?2)",
                params![folder, crate::vcs::now_iso()],
            )?;
        }
        tx.commit()?;
        tracing::info!(%folder, ?mode, "Projekt entfernt");
        Ok(())
    }

    pub fn list_ignored_folders(&self) -> Result<Vec<IgnoredFolder>, LibraryError> {
        let conn = self.db.conn()?;
        let mut stmt = conn.prepare(
            "SELECT folder_name, ignored_at FROM ignored_folders ORDER BY folder_name COLLATE NOCASE",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(IgnoredFolder {
                folder_name: r.get(0)?,
                ignored_at: r.get(1)?,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Ordner wieder aufnehmen (beim nächsten Einlesen importiert).
    pub fn unignore_folder(&self, folder: &str) -> Result<(), LibraryError> {
        self.db.conn()?.execute(
            "DELETE FROM ignored_folders WHERE folder_name = ?1",
            [folder],
        )?;
        Ok(())
    }

    /// „Bibliothek prüfen“: abweichende Arbeitskopie nach Bestätigung übernehmen.
    pub fn adopt_working_copy(&self, file_id: &str) -> Result<CommitOutcome, LibraryError> {
        self.sync_working_copy(file_id, VersionSource::Manual, "Aus Prüfung übernommen")
    }

    /// Aufbewahrungsregel auf alle Dateien anwenden (z. B. nach Änderung der Einstellung).
    pub fn apply_retention_all(&self) -> Result<u32, LibraryError> {
        let max = self.max_versions_per_file();
        if max == 0 {
            return Ok(0);
        }
        let _guard = self.write_lock()?;
        let ids: Vec<String> = {
            let conn = self.db.conn()?;
            let mut stmt = conn.prepare("SELECT id FROM files")?;
            let rows = stmt.query_map([], |r| r.get(0))?;
            rows.collect::<Result<_, _>>()?
        };
        let mut removed = 0;
        for id in ids {
            removed += gc::apply_retention(&self.db, &id, max)?;
        }
        Ok(removed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::projects::ProjectQuery;
    use chrono::NaiveDate;

    fn add(lib: &LibraryService, dir: &Path, name: &str, content: &str) -> (String, String) {
        let p = dir.join(name);
        fs::write(&p, content).unwrap();
        let day = NaiveDate::from_ymd_opt(2026, 12, 10).unwrap();
        let c = lib
            .create_project_from_loose(
                &p,
                day,
                "2026-12-10T09:00:00.000Z",
                VersionSource::Import,
                "x",
            )
            .unwrap();
        (c.project_id, c.version.file_id)
    }

    #[test]
    fn date_suffix_is_kept_on_rename() {
        let none = |_: &str| false;
        assert_eq!(
            renamed_folder("Benchy_2026-12-10", "Boot", none),
            "Boot_2026-12-10"
        );
        assert_eq!(
            renamed_folder("Benchy_2026-12-10_3", "Boot", none),
            "Boot_2026-12-10"
        );
        assert_eq!(
            renamed_folder("Alte Teile", "Neue: Teile", none),
            "Neue_ Teile"
        );
        let taken = |c: &str| c == "Boot_2026-12-10";
        assert_eq!(
            renamed_folder("Benchy_2026-12-10", "Boot", taken),
            "Boot_2026-12-10_2"
        );
    }

    #[test]
    fn rename_moves_folder_and_updates_search() {
        let dir = tempfile::tempdir().unwrap();
        let lib = LibraryService::open(dir.path()).unwrap();
        let (pid, _) = add(&lib, dir.path(), "Benchy.stl", "solid a\nendsolid\n");
        let folder = lib.rename_project(&pid, "Boot").unwrap();
        assert_eq!(folder, "Boot_2026-12-10");
        assert!(dir.path().join("Boot_2026-12-10/Benchy.stl").is_file());
        assert!(!dir.path().join("Benchy_2026-12-10").exists());
        let hits = lib
            .list_projects(&ProjectQuery {
                text: "boot".into(),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(hits.total, 1);
        assert_eq!(hits.items[0].name, "Boot");

        // Nur Groß-/Kleinschreibung
        let folder = lib.rename_project(&pid, "boot").unwrap();
        assert_eq!(folder, "boot_2026-12-10");
        let names: Vec<_> = fs::read_dir(dir.path())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert!(names.contains(&"boot_2026-12-10".to_string()), "{names:?}");
        assert!(matches!(
            lib.rename_project(&pid, "  "),
            Err(LibraryError::InvalidName)
        ));
    }

    #[test]
    fn delete_library_only_keeps_files_and_ignores_folder() {
        let dir = tempfile::tempdir().unwrap();
        let lib = LibraryService::open(dir.path()).unwrap();
        let (pid, _) = add(&lib, dir.path(), "Benchy.stl", "solid a\nendsolid\n");
        let (_, _) = add(&lib, dir.path(), "Kopie.stl", "solid a\nendsolid\n"); // gleicher Blob
        lib.set_tags(&pid, &["deko".into()]).unwrap();

        lib.delete_project(&pid, DeleteMode::LibraryOnly).unwrap();
        assert!(dir.path().join("Benchy_2026-12-10/Benchy.stl").is_file());
        assert_eq!(lib.project_count().unwrap(), 1);
        let conn = lib.db().conn().unwrap();
        let refcount: i64 = conn
            .query_row("SELECT refcount FROM blobs", [], |r| r.get(0))
            .unwrap();
        assert_eq!(refcount, 1, "Blob gehört noch der Kopie");
        let tags: i64 = conn
            .query_row("SELECT COUNT(*) FROM tags", [], |r| r.get(0))
            .unwrap();
        assert_eq!(tags, 0);
        drop(conn);
        assert_eq!(lib.list_ignored_folders().unwrap().len(), 1);

        // Erneutes Einlesen übernimmt den ignorierten Ordner nicht.
        let report = crate::library::importer::run_import(
            &lib,
            crate::library::importer::ImportOptions {
                subfolders_as_projects: true,
                skip_recent: false,
            },
            &mut |_| {},
        )
        .unwrap();
        assert_eq!(report.imported, 0);
        assert_eq!(lib.project_count().unwrap(), 1);

        lib.unignore_folder("Benchy_2026-12-10").unwrap();
        let report = crate::library::importer::run_import(
            &lib,
            crate::library::importer::ImportOptions {
                subfolders_as_projects: true,
                skip_recent: false,
            },
            &mut |_| {},
        )
        .unwrap();
        assert_eq!(report.imported, 1);
    }

    #[test]
    fn delete_unknown_project_fails() {
        let dir = tempfile::tempdir().unwrap();
        let lib = LibraryService::open(dir.path()).unwrap();
        assert!(matches!(
            lib.delete_project("nope", DeleteMode::LibraryOnly),
            Err(LibraryError::ProjectNotFound(_))
        ));
    }

    #[test]
    fn adopt_working_copy_creates_manual_version() {
        let dir = tempfile::tempdir().unwrap();
        let lib = LibraryService::open(dir.path()).unwrap();
        let (_, fid) = add(&lib, dir.path(), "Teil.stl", "solid a\nendsolid\n");
        fs::write(
            dir.path().join("Teil_2026-12-10/Teil.stl"),
            "solid b\nendsolid\n",
        )
        .unwrap();
        let out = lib.adopt_working_copy(&fid).unwrap();
        assert!(out.is_created());
        assert_eq!(out.version().number, 2);
        assert_eq!(out.version().source, VersionSource::Manual);
    }
}
