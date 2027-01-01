//! SQLite-Zugriff: Verbindung, PRAGMAs und Migrationen über `PRAGMA user_version`.

pub mod queries;

use std::path::Path;
use std::sync::{Mutex, MutexGuard};

use rusqlite::Connection;

/// Nummerierte Migrationen. Index 0 = Migration 1 usw. Nur anhängen, nie ändern.
const MIGRATIONS: &[&str] = &[
    include_str!("migrations/0001_init.sql"),
    include_str!("migrations/0002_file_fingerprint.sql"),
    include_str!("migrations/0003_version_analysis.sql"),
    include_str!("migrations/0004_thumbnail_render.sql"),
    include_str!("migrations/0005_ignored_folders.sql"),
    include_str!("migrations/0006_smart_albums.sql"),
    include_str!("migrations/0007_trash_cover.sql"),
    include_str!("migrations/0008_weight_estimate.sql"),
];

/// Schema-Version nach Anwendung aller Migrationen.
pub const SCHEMA_VERSION: u32 = MIGRATIONS.len() as u32;

#[derive(Debug, thiserror::Error)]
pub enum DbError {
    #[error(transparent)]
    Sqlite(#[from] rusqlite::Error),
    #[error("Die Datenbank hat Schema-Version {found}, diese App kennt nur bis {supported}.")]
    SchemaTooNew { found: u32, supported: u32 },
    #[error("Die Datenbankverbindung ist nach einem früheren Fehler blockiert.")]
    Poisoned,
}

/// Datenbank-Service mit einer einzigen, per Mutex geschützten Verbindung.
pub struct Database {
    conn: Mutex<Connection>,
}

impl Database {
    /// Öffnet (oder erzeugt) die Datenbank und führt ausstehende Migrationen aus.
    pub fn open(path: &Path) -> Result<Self, DbError> {
        Self::init(Connection::open(path)?)
    }

    /// In-Memory-Datenbank, v. a. für Tests.
    pub fn open_in_memory() -> Result<Self, DbError> {
        Self::init(Connection::open_in_memory()?)
    }

    fn init(mut conn: Connection) -> Result<Self, DbError> {
        // journal_mode liefert eine Ergebniszeile, daher query statt execute.
        conn.query_row("PRAGMA journal_mode=WAL", [], |_| Ok(()))?;
        conn.execute_batch("PRAGMA foreign_keys=ON; PRAGMA busy_timeout=5000;")?;
        migrate(&mut conn)?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    /// Exklusiver Zugriff auf die Verbindung.
    pub fn conn(&self) -> Result<MutexGuard<'_, Connection>, DbError> {
        self.conn.lock().map_err(|_| DbError::Poisoned)
    }

    pub fn schema_version(&self) -> Result<u32, DbError> {
        let conn = self.conn()?;
        user_version(&conn)
    }
}

fn user_version(conn: &Connection) -> Result<u32, DbError> {
    Ok(conn.query_row("PRAGMA user_version", [], |r| r.get(0))?)
}

fn migrate(conn: &mut Connection) -> Result<(), DbError> {
    let current = user_version(conn)?;
    if current > SCHEMA_VERSION {
        return Err(DbError::SchemaTooNew {
            found: current,
            supported: SCHEMA_VERSION,
        });
    }
    for (index, sql) in MIGRATIONS.iter().enumerate().skip(current as usize) {
        let version = index as u32 + 1;
        let tx = conn.transaction()?;
        tx.execute_batch(sql)?;
        tx.pragma_update(None, "user_version", version)?;
        tx.commit()?;
        tracing::info!(version, "Datenbank-Migration angewendet");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrates_fresh_database_to_latest_version() {
        let db = Database::open_in_memory().unwrap();
        assert_eq!(db.schema_version().unwrap(), SCHEMA_VERSION);
        let conn = db.conn().unwrap();
        for table in [
            "projects",
            "files",
            "versions",
            "blobs",
            "thumbnails",
            "meta",
            "tags",
            "project_tags",
            "search_index",
        ] {
            let n: i64 = conn
                .query_row(
                    "SELECT COUNT(*) FROM sqlite_master WHERE name = ?1",
                    [table],
                    |r| r.get(0),
                )
                .unwrap();
            assert_eq!(n, 1, "Tabelle {table} fehlt");
        }
    }

    #[test]
    fn reopening_does_not_rerun_migrations() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("library.db");
        Database::open(&path).unwrap();
        let db = Database::open(&path).unwrap();
        assert_eq!(db.schema_version().unwrap(), SCHEMA_VERSION);
    }

    #[test]
    fn upgrades_existing_v1_database_keeping_data() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("library.db");
        {
            let conn = Connection::open(&path).unwrap();
            conn.execute_batch(MIGRATIONS[0]).unwrap();
            conn.pragma_update(None, "user_version", 1).unwrap();
            conn.execute(
                "INSERT INTO projects (id, name, folder_name, created_at, updated_at) VALUES ('p', 'Benchy', 'Benchy_2026-12-10', 'x', 'x')",
                [],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO files (id, project_id, file_name, kind) VALUES ('f', 'p', 'Benchy.3mf', '3mf')",
                [],
            )
            .unwrap();
        }
        let db = Database::open(&path).unwrap();
        assert_eq!(db.schema_version().unwrap(), SCHEMA_VERSION);
        let conn = db.conn().unwrap();
        let (name, seen): (String, Option<i64>) = conn
            .query_row(
                "SELECT file_name, seen_size FROM files WHERE id = 'f'",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!(name, "Benchy.3mf");
        assert_eq!(seen, None);
    }

    #[test]
    fn rejects_newer_schema() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("library.db");
        {
            let conn = Connection::open(&path).unwrap();
            conn.pragma_update(None, "user_version", SCHEMA_VERSION + 1)
                .unwrap();
        }
        assert!(matches!(
            Database::open(&path),
            Err(DbError::SchemaTooNew { .. })
        ));
    }

    #[test]
    fn foreign_keys_and_fts5_work() {
        let db = Database::open_in_memory().unwrap();
        let conn = db.conn().unwrap();
        let fk: i64 = conn
            .query_row("PRAGMA foreign_keys", [], |r| r.get(0))
            .unwrap();
        assert_eq!(fk, 1);

        conn.execute(
            "INSERT INTO search_index (project_id, name, file_names, tags, notes) VALUES ('p1', 'Überhang Halterung', 'halterung.step', 'ersatzteil', '')",
            [],
        )
        .unwrap();
        // Präfixsuche + Diakritika-Entfernung (ü → u)
        let hits: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM search_index WHERE search_index MATCH 'halter* AND uberhang'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(hits, 1);
    }
}
