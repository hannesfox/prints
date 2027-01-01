//! Wiederverwendbare SQL-Abfragen.

use std::path::PathBuf;

use rusqlite::{params, Connection, OptionalExtension};

use super::DbError;
use crate::formats::FileKind;

/// Anzahl der Projekte in der Bibliothek.
pub fn count_projects(conn: &Connection) -> Result<u64, DbError> {
    let n: i64 = conn.query_row(
        "SELECT COUNT(*) FROM projects WHERE deleted_at IS NULL",
        [],
        |r| r.get(0),
    )?;
    Ok(u64::try_from(n).unwrap_or(0))
}

/// Legt ein Projekt an und liefert seine ID.
pub fn insert_project(
    conn: &Connection,
    name: &str,
    folder_name: &str,
    created_at: &str,
) -> Result<String, DbError> {
    let id = uuid::Uuid::new_v4().to_string();
    conn.execute(
        "INSERT INTO projects (id, name, folder_name, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?4)",
        params![id, name, folder_name, created_at],
    )?;
    Ok(id)
}

/// Legt einen Dateieintrag (noch ohne Version) an und liefert seine ID.
pub fn insert_file(
    conn: &Connection,
    project_id: &str,
    file_name: &str,
    kind: FileKind,
) -> Result<String, DbError> {
    let id = uuid::Uuid::new_v4().to_string();
    conn.execute(
        "INSERT INTO files (id, project_id, file_name, kind) VALUES (?1, ?2, ?3, ?4)",
        params![id, project_id, file_name, kind.as_str()],
    )?;
    Ok(id)
}

/// Wo liegt die Arbeitskopie einer Datei (relativ zur Bibliothek)?
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileLocation {
    pub file_id: String,
    pub project_id: String,
    pub folder_name: String,
    /// Dateiname bzw. relativer Pfad innerhalb des Projektordners (immer mit `/`).
    pub file_name: String,
}

impl FileLocation {
    pub fn relative_path(&self) -> PathBuf {
        let mut p = PathBuf::from(&self.folder_name);
        for part in self.file_name.split('/') {
            p.push(part);
        }
        p
    }
}

pub fn file_location(conn: &Connection, file_id: &str) -> Result<Option<FileLocation>, DbError> {
    Ok(conn
        .query_row(
            "SELECT f.id, f.project_id, p.folder_name, f.file_name
             FROM files f JOIN projects p ON p.id = f.project_id
             WHERE f.id = ?1 AND p.deleted_at IS NULL",
            [file_id],
            |r| {
                Ok(FileLocation {
                    file_id: r.get(0)?,
                    project_id: r.get(1)?,
                    folder_name: r.get(2)?,
                    file_name: r.get(3)?,
                })
            },
        )
        .optional()?)
}

/// Alle Ordnernamen der Projekte (ohne gelöschte).
pub fn project_folders(conn: &Connection) -> Result<Vec<(String, String)>, DbError> {
    let mut stmt = conn.prepare("SELECT id, folder_name FROM projects WHERE deleted_at IS NULL")?;
    let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Bekannte Datei mit HEAD-Hash und Fingerabdruck der Arbeitskopie.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnownFile {
    pub file_id: String,
    pub project_id: String,
    pub file_name: String,
    pub head_hash: Option<String>,
    pub project_updated_at: String,
    pub seen_size: Option<i64>,
    pub seen_mtime_ns: Option<i64>,
}

pub fn known_files(conn: &Connection) -> Result<Vec<KnownFile>, DbError> {
    let mut stmt = conn.prepare(
        "SELECT f.id, f.project_id, f.file_name, v.blob_hash, p.updated_at, f.seen_size, f.seen_mtime_ns
         FROM files f
         JOIN projects p ON p.id = f.project_id
         LEFT JOIN versions v ON v.id = f.head_version_id
         WHERE p.deleted_at IS NULL",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(KnownFile {
            file_id: r.get(0)?,
            project_id: r.get(1)?,
            file_name: r.get(2)?,
            head_hash: r.get(3)?,
            project_updated_at: r.get(4)?,
            seen_size: r.get(5)?,
            seen_mtime_ns: r.get(6)?,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Fingerabdruck (Größe, mtime) der Arbeitskopie merken.
pub fn set_fingerprint(
    conn: &Connection,
    file_id: &str,
    size: i64,
    mtime_ns: Option<i64>,
) -> Result<(), DbError> {
    conn.execute(
        "UPDATE files SET seen_size = ?1, seen_mtime_ns = ?2 WHERE id = ?3",
        params![size, mtime_ns, file_id],
    )?;
    Ok(())
}

/// Suchindex eines Projekts neu aufbauen (Name, Dateinamen, Tags, Notizen).
pub fn refresh_search_index(conn: &Connection, project_id: &str) -> Result<(), DbError> {
    conn.execute(
        "DELETE FROM search_index WHERE project_id = ?1",
        [project_id],
    )?;
    conn.execute(
        "INSERT INTO search_index (project_id, name, file_names, tags, notes)
         SELECT p.id, p.name,
           COALESCE((SELECT group_concat(file_name, ' ') FROM files
                     WHERE project_id = p.id AND deleted_at IS NULL), ''),
           COALESCE((SELECT group_concat(t.name, ' ') FROM project_tags pt
                     JOIN tags t ON t.id = pt.tag_id WHERE pt.project_id = p.id), ''),
           p.notes
         FROM projects p WHERE p.id = ?1",
        [project_id],
    )?;
    Ok(())
}
