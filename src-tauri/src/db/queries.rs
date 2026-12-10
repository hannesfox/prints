//! Wiederverwendbare SQL-Abfragen.

use rusqlite::Connection;

use super::DbError;

/// Anzahl der Projekte in der Bibliothek.
pub fn count_projects(conn: &Connection) -> Result<u64, DbError> {
    let n: i64 = conn.query_row("SELECT COUNT(*) FROM projects", [], |r| r.get(0))?;
    Ok(u64::try_from(n).unwrap_or(0))
}
