//! Wiederverwendbare SQL-Abfragen.

use std::path::PathBuf;

use rusqlite::{params, Connection, OptionalExtension};

use super::DbError;
use crate::formats::FileKind;

/// Anzahl der Projekte in der Bibliothek.
pub fn count_projects(conn: &Connection) -> Result<u64, DbError> {
    let n: i64 = conn.query_row("SELECT COUNT(*) FROM projects", [], |r| r.get(0))?;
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
             WHERE f.id = ?1",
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
