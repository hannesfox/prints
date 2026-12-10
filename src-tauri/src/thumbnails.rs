//! Vorschaubild-Cache: `.printvault/thumbnails/<version_id>.png` + Tabelle `thumbnails`.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use rusqlite::{params, Connection, OptionalExtension};

use crate::db::DbError;

pub const SOURCE_EMBEDDED: &str = "embedded";
pub const SOURCE_RENDERED: &str = "rendered";

fn file_name(version_id: &str) -> String {
    format!("{version_id}.png")
}

/// Schreibt das PNG atomar (tmp + rename) in den Cache.
pub fn write_file(dir: &Path, version_id: &str, png: &[u8]) -> io::Result<PathBuf> {
    fs::create_dir_all(dir)?;
    let target = dir.join(file_name(version_id));
    let tmp = dir.join(format!(".{version_id}.{}.tmp", uuid::Uuid::new_v4()));
    fs::write(&tmp, png)?;
    if let Err(e) = fs::rename(&tmp, &target) {
        let _ = fs::remove_file(&tmp);
        return Err(e);
    }
    Ok(target)
}

/// Eintrag in der DB (Pfad relativ zum Cache-Ordner).
pub fn record(conn: &Connection, version_id: &str, source: &str) -> Result<(), DbError> {
    conn.execute(
        "INSERT INTO thumbnails (version_id, path, source) VALUES (?1, ?2, ?3)
         ON CONFLICT(version_id) DO UPDATE SET path = excluded.path, source = excluded.source",
        params![version_id, file_name(version_id), source],
    )?;
    Ok(())
}

/// Absoluter Pfad des Vorschaubilds, falls vorhanden.
pub fn path_for(
    conn: &Connection,
    dir: &Path,
    version_id: &str,
) -> Result<Option<PathBuf>, DbError> {
    let rel: Option<String> = conn
        .query_row(
            "SELECT path FROM thumbnails WHERE version_id = ?1",
            [version_id],
            |r| r.get(0),
        )
        .optional()?;
    Ok(rel.map(|r| dir.join(r)).filter(|p| p.is_file()))
}
