//! Detailansicht: Projekt mit Dateien, Tags, Notizen; Metadaten und Modelldaten je Version.

use std::collections::BTreeMap;
use std::path::PathBuf;

use rusqlite::OptionalExtension;
use serde::Serialize;

use super::{LibraryError, LibraryService};
use crate::db::queries;
use crate::vcs::{history, VcsError};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileInfo {
    pub id: String,
    /// Relativ zum Projektordner (bei verschachtelten Ordnern mit `/`).
    pub file_name: String,
    pub kind: String,
    pub head_version_id: Option<String>,
    pub head_number: u32,
    pub version_count: u32,
    /// Größe der HEAD-Version in Bytes.
    pub size: u64,
    /// Zeitpunkt der HEAD-Version (ISO 8601, UTC).
    pub updated_at: Option<String>,
    /// Arbeitskopie fehlt im Projektordner (live geprüft).
    pub missing: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectDetail {
    pub id: String,
    pub name: String,
    pub folder_name: String,
    pub created_at: String,
    pub updated_at: String,
    pub favorite: bool,
    pub notes: String,
    pub tags: Vec<String>,
    pub cover_file_id: Option<String>,
    /// Absoluter Pfad des eigenen Titelbilds, falls gesetzt.
    pub cover_image: Option<String>,
    pub files: Vec<FileInfo>,
}

impl LibraryService {
    pub fn get_project(&self, id: &str) -> Result<ProjectDetail, LibraryError> {
        let conn = self.db.conn()?;
        let mut detail = conn
            .query_row(
                "SELECT id, name, folder_name, created_at, updated_at, favorite, notes, cover_file_id,
                    cover_image
                 FROM projects WHERE id = ?1 AND deleted_at IS NULL",
                [id],
                |r| {
                    Ok(ProjectDetail {
                        id: r.get(0)?,
                        name: r.get(1)?,
                        folder_name: r.get(2)?,
                        created_at: r.get(3)?,
                        updated_at: r.get(4)?,
                        favorite: r.get::<_, i64>(5)? != 0,
                        notes: r.get(6)?,
                        cover_file_id: r.get(7)?,
                        cover_image: r.get::<_, Option<String>>(8)?.map(|c| {
                            let path = self.layout.covers_dir().join(c);
                            path.to_string_lossy().into_owned()
                        }),
                        tags: Vec::new(),
                        files: Vec::new(),
                    })
                },
            )
            .optional()?
            .ok_or_else(|| LibraryError::ProjectNotFound(id.to_string()))?;

        let mut stmt = conn.prepare(
            "SELECT t.name FROM project_tags pt JOIN tags t ON t.id = pt.tag_id
             WHERE pt.project_id = ?1 ORDER BY t.name COLLATE NOCASE",
        )?;
        detail.tags = stmt
            .query_map([id], |r| r.get(0))?
            .collect::<Result<_, _>>()?;

        let folder = self.layout.root().join(&detail.folder_name);
        let mut stmt = conn.prepare(
            "SELECT f.id, f.file_name, f.kind, f.head_version_id, v.number, v.size, v.created_at,
               (SELECT COUNT(*) FROM versions x WHERE x.file_id = f.id)
             FROM files f LEFT JOIN versions v ON v.id = f.head_version_id
             WHERE f.project_id = ?1 AND f.deleted_at IS NULL
             ORDER BY f.file_name COLLATE NOCASE",
        )?;
        detail.files = stmt
            .query_map([id], |r| {
                let file_name: String = r.get(1)?;
                Ok(FileInfo {
                    missing: !folder.join(&file_name).is_file(),
                    id: r.get(0)?,
                    file_name,
                    kind: r.get(2)?,
                    head_version_id: r.get(3)?,
                    head_number: r.get::<_, Option<i64>>(4)?.unwrap_or(0) as u32,
                    size: r.get::<_, Option<i64>>(5)?.unwrap_or(0) as u64,
                    updated_at: r.get(6)?,
                    version_count: r.get::<_, i64>(7)? as u32,
                })
            })?
            .collect::<Result<_, _>>()?;
        Ok(detail)
    }

    /// Normalisierte Metadaten einer Version.
    pub fn version_meta(&self, version_id: &str) -> Result<BTreeMap<String, String>, LibraryError> {
        let conn = self.db.conn()?;
        history::get_version(&conn, version_id)?;
        Ok(history::load_meta(&conn, version_id)?)
    }

    /// Blob-Pfad einer Version (für das Laden im 3D-Viewer).
    pub fn version_blob_path(&self, version_id: &str) -> Result<PathBuf, LibraryError> {
        let v = history::get_version(&*self.db.conn()?, version_id)?;
        let path = self.store.blob_path(&v.blob_hash);
        if !path.is_file() {
            return Err(VcsError::BlobUnavailable(v.blob_hash).into());
        }
        Ok(path)
    }

    /// Arbeitskopie und Typ einer Datei.
    pub fn file_target(&self, file_id: &str) -> Result<(PathBuf, String), LibraryError> {
        let conn = self.db.conn()?;
        let loc = queries::file_location(&conn, file_id)?
            .ok_or_else(|| VcsError::FileNotFound(file_id.to_string()))?;
        let kind: String =
            conn.query_row("SELECT kind FROM files WHERE id = ?1", [file_id], |r| {
                r.get(0)
            })?;
        Ok((self.layout.root().join(loc.relative_path()), kind))
    }

    /// Projekt, zu dem eine Datei gehört.
    pub fn project_of_file(&self, file_id: &str) -> Result<String, LibraryError> {
        let conn = self.db.conn()?;
        let loc = queries::file_location(&conn, file_id)?
            .ok_or_else(|| VcsError::FileNotFound(file_id.to_string()))?;
        Ok(loc.project_id)
    }

    /// Dateityp der Datei, zu der eine Version gehört.
    pub fn version_kind(&self, version_id: &str) -> Result<String, LibraryError> {
        let conn = self.db.conn()?;
        let v = history::get_version(&conn, version_id)?;
        Ok(
            conn.query_row("SELECT kind FROM files WHERE id = ?1", [&v.file_id], |r| {
                r.get(0)
            })?,
        )
    }

    /// Absoluter Pfad des Projektordners.
    pub fn project_folder(&self, project_id: &str) -> Result<PathBuf, LibraryError> {
        let folder: String = self
            .db
            .conn()?
            .query_row(
                "SELECT folder_name FROM projects WHERE id = ?1 AND deleted_at IS NULL",
                [project_id],
                |r| r.get(0),
            )
            .optional()?
            .ok_or_else(|| LibraryError::ProjectNotFound(project_id.to_string()))?;
        Ok(self.layout.root().join(folder))
    }

    /// Fehlende Datei aus der Bibliothek entfernen (Soft-Delete). Der Verlauf
    /// bleibt in der DB und im Object-Store erhalten; nur erlaubt, wenn die
    /// Arbeitskopie tatsächlich fehlt – so wird nie eine Nutzerdatei gelöscht.
    pub fn forget_missing_file(&self, file_id: &str) -> Result<String, LibraryError> {
        let _op = self.begin_operation()?;
        let conn = self.db.conn()?;
        let loc = queries::file_location(&conn, file_id)?
            .ok_or_else(|| VcsError::FileNotFound(file_id.to_string()))?;
        if self.layout.root().join(loc.relative_path()).exists() {
            return Err(LibraryError::FileStillPresent(loc.file_name));
        }
        let tx = conn.unchecked_transaction()?;
        let now = crate::vcs::now_iso();
        tx.execute(
            "UPDATE files SET deleted_at = ?1 WHERE id = ?2",
            rusqlite::params![now, file_id],
        )?;
        tx.execute(
            "UPDATE projects SET updated_at = ?1,
               cover_file_id = CASE WHEN cover_file_id = ?2 THEN NULL ELSE cover_file_id END
             WHERE id = ?3",
            rusqlite::params![now, file_id, loc.project_id],
        )?;
        queries::refresh_search_index(&tx, &loc.project_id)?;
        tx.commit()?;
        Ok(loc.project_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::formats::threemf::tests::bambu_fixture;
    use crate::vcs::VersionSource;
    use chrono::NaiveDate;
    use std::fs;

    #[test]
    fn detail_meta_blob_and_forget() {
        let dir = tempfile::tempdir().unwrap();
        let lib = LibraryService::open(dir.path()).unwrap();
        let src = dir.path().join("Benchy.3mf");
        bambu_fixture(&src);
        let day = NaiveDate::from_ymd_opt(2026, 12, 10).unwrap();
        let p = lib
            .create_project_from_loose(
                &src,
                day,
                "2026-12-10T09:00:00.000Z",
                VersionSource::Import,
                "x",
            )
            .unwrap();
        let wc = dir.path().join(&p.folder_name).join("Benchy.3mf");
        // zweite Version
        fs::write(&wc, b"PK anders").unwrap();
        lib.commit_file(&p.file_id, VersionSource::Watch, "y")
            .unwrap();

        let d = lib.get_project(&p.project_id).unwrap();
        assert_eq!(d.name, "Benchy");
        assert_eq!(d.files.len(), 1);
        let f = &d.files[0];
        assert_eq!((f.head_number, f.version_count, f.missing), (2, 2, false));
        assert_eq!(f.size, 9);

        lib.analyze_pending(10).unwrap();
        assert_eq!(lib.version_meta(&p.version.id).unwrap()["plates"], "2");
        assert!(lib.version_meta("gibt-es-nicht").is_err());
        let blob = lib.version_blob_path(&p.version.id).unwrap();
        assert_eq!(
            fs::read(blob).unwrap(),
            fs::read(lib.store().blob_path(&p.version.blob_hash)).unwrap()
        );

        assert!(matches!(
            lib.forget_missing_file(&p.file_id),
            Err(LibraryError::FileStillPresent(_))
        ));
        fs::remove_file(&wc).unwrap();
        assert!(lib.get_project(&p.project_id).unwrap().files[0].missing);
        lib.forget_missing_file(&p.file_id).unwrap();
        assert!(lib.get_project(&p.project_id).unwrap().files.is_empty());
        // Verlauf bleibt erhalten
        assert_eq!(lib.list_versions(&p.file_id).unwrap().len(), 2);
        assert!(matches!(
            lib.get_project("weg"),
            Err(LibraryError::ProjectNotFound(_))
        ));
    }
}
