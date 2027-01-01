//! Speicherplatz: Aufbewahrungsregel („max. N Versionen pro Datei“),
//! Aufräumen nicht referenzierter Blobs und Statistik.

use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::Path;
use std::time::{Duration, SystemTime};

use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;

use super::{io_err, ObjectStore, VcsError};
use crate::db::Database;

/// Wie alt eine nicht in der DB verzeichnete Blob-Datei sein muss, bevor GC sie
/// löscht (schützt einen gerade laufenden Commit).
pub const ORPHAN_MIN_AGE: Duration = Duration::from_secs(60 * 60);

/// Löscht die ältesten Versionen einer Datei, sodass höchstens `keep` übrig bleiben.
/// `keep = 0` heißt unbegrenzt. Versionen mit Label und HEAD bleiben immer erhalten.
/// Gibt die Anzahl gelöschter Versionen zurück. Blobs entfernt erst `run_gc`.
pub fn apply_retention(db: &Database, file_id: &str, keep: u32) -> Result<u32, VcsError> {
    if keep == 0 {
        return Ok(0);
    }
    let mut conn = db.conn()?;
    let tx = conn.transaction()?;
    let head: Option<String> = tx
        .query_row(
            "SELECT head_version_id FROM files WHERE id = ?1",
            [file_id],
            |r| r.get(0),
        )
        .optional()?
        .flatten();

    let rows: Vec<(String, Option<String>, String, Option<String>)> = {
        let mut stmt = tx.prepare(
            "SELECT id, parent_id, blob_hash, label FROM versions WHERE file_id = ?1 ORDER BY number DESC",
        )?;
        let mapped = stmt.query_map([file_id], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
        })?;
        mapped.collect::<Result<_, _>>()?
    };

    let mut removed = 0;
    // Von neu nach alt: der Parent einer gelöschten Version existiert dann noch.
    for (id, parent, hash, label) in rows.into_iter().skip(keep as usize) {
        if label.is_some() || head.as_deref() == Some(id.as_str()) {
            continue;
        }
        delete_version(&tx, &id, parent.as_deref(), &hash)?;
        removed += 1;
    }
    tx.commit()?;
    Ok(removed)
}

pub(crate) fn delete_version(
    tx: &Connection,
    id: &str,
    parent: Option<&str>,
    hash: &str,
) -> Result<(), VcsError> {
    // Verlauf linear halten: Kinder an den eigenen Parent hängen.
    tx.execute(
        "UPDATE versions SET parent_id = ?1 WHERE parent_id = ?2",
        params![parent, id],
    )?;
    // Die Nachricht „Wiederhergestellt aus Version n“ bleibt, nur der Verweis entfällt.
    tx.execute(
        "UPDATE versions SET restored_from = NULL WHERE restored_from = ?1",
        [id],
    )?;
    tx.execute(
        "UPDATE blobs SET refcount = refcount - 1 WHERE hash = ?1",
        [hash],
    )?;
    tx.execute("DELETE FROM versions WHERE id = ?1", [id])?;
    Ok(())
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GcReport {
    pub removed_blobs: u64,
    pub freed_bytes: u64,
    pub removed_thumbnails: u64,
}

/// Entfernt Blobs mit `refcount = 0`, verwaiste Blob-Dateien (älter als
/// `orphan_min_age`) und Vorschaubilder gelöschter Versionen.
pub fn run_gc(
    db: &Database,
    store: &ObjectStore,
    thumbnails_dir: &Path,
    orphan_min_age: Duration,
) -> Result<GcReport, VcsError> {
    let mut report = GcReport::default();

    // 1. Blobs ohne Referenz.
    let candidates: Vec<String> = {
        let conn = db.conn()?;
        let mut stmt = conn.prepare("SELECT hash FROM blobs WHERE refcount <= 0")?;
        let rows = stmt.query_map([], |r| r.get(0))?;
        rows.collect::<Result<_, _>>()?
    };
    for hash in candidates {
        {
            let conn = db.conn()?;
            // Sicherheitsnetz: falls der Refcount falsch ist, reparieren statt löschen.
            let used: i64 = conn.query_row(
                "SELECT COUNT(*) FROM versions WHERE blob_hash = ?1",
                [&hash],
                |r| r.get(0),
            )?;
            if used > 0 {
                tracing::warn!(%hash, used, "Refcount korrigiert statt Blob gelöscht");
                conn.execute(
                    "UPDATE blobs SET refcount = ?1 WHERE hash = ?2",
                    params![used, hash],
                )?;
                continue;
            }
            conn.execute("DELETE FROM blobs WHERE hash = ?1", [&hash])?;
        }
        let path = store.blob_path(&hash);
        report.freed_bytes += store.remove_blob(&hash).map_err(io_err(&path))?;
        report.removed_blobs += 1;
    }

    // 2. Blob-Dateien ohne DB-Eintrag (z. B. abgebrochener Commit).
    let known: HashSet<String> = {
        let conn = db.conn()?;
        let mut stmt = conn.prepare("SELECT hash FROM blobs")?;
        let rows = stmt.query_map([], |r| r.get(0))?;
        rows.collect::<Result<_, _>>()?
    };
    let now = SystemTime::now();
    for blob in store.list_blobs().map_err(io_err(Path::new("objects")))? {
        let old_enough = blob
            .modified
            .and_then(|m| now.duration_since(m).ok())
            .is_some_and(|age| age >= orphan_min_age);
        if !known.contains(&blob.hash) && old_enough {
            report.freed_bytes += store.remove_blob(&blob.hash).map_err(io_err(&blob.path))?;
            report.removed_blobs += 1;
        }
    }

    // 3. Vorschaubilder gelöschter Versionen (<version_id>.png).
    report.removed_thumbnails = remove_orphan_thumbnails(db, thumbnails_dir)?;
    Ok(report)
}

fn remove_orphan_thumbnails(db: &Database, dir: &Path) -> Result<u64, VcsError> {
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(0),
        Err(e) => return Err(io_err(dir)(e)),
    };
    let ids: HashSet<String> = {
        let conn = db.conn()?;
        let mut stmt = conn.prepare("SELECT id FROM versions")?;
        let rows = stmt.query_map([], |r| r.get(0))?;
        rows.collect::<Result<_, _>>()?
    };
    let mut removed = 0;
    for entry in entries {
        let path = entry.map_err(io_err(dir))?.path();
        let Some(stem) = path.file_stem().map(|s| s.to_string_lossy().into_owned()) else {
            continue;
        };
        if path.is_file() && !ids.contains(&stem) {
            fs::remove_file(&path).map_err(io_err(&path))?;
            removed += 1;
        }
    }
    Ok(removed)
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageStats {
    pub version_count: u64,
    pub blob_count: u64,
    /// Belegter Speicher aller gespeicherten Versionen (dedupliziert).
    pub history_bytes: u64,
}

pub fn storage_stats(db: &Database) -> Result<StorageStats, VcsError> {
    let conn = db.conn()?;
    let (blob_count, bytes): (i64, i64) = conn.query_row(
        "SELECT COUNT(*), COALESCE(SUM(size), 0) FROM blobs WHERE refcount > 0",
        [],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    let versions: i64 = conn.query_row("SELECT COUNT(*) FROM versions", [], |r| r.get(0))?;
    Ok(StorageStats {
        version_count: u64::try_from(versions).unwrap_or(0),
        blob_count: u64::try_from(blob_count).unwrap_or(0),
        history_bytes: u64::try_from(bytes).unwrap_or(0),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vcs::history::set_label;
    use crate::vcs::restore::restore_version;
    use crate::vcs::test_util::Fixture;

    #[test]
    fn retention_keeps_newest_labelled_and_head() {
        let fx = Fixture::new();
        let (file_id, v1) = fx.add("Benchy.3mf", b"1");
        let v2 = fx.change(&file_id, "Benchy.3mf", b"2");
        fx.change(&file_id, "Benchy.3mf", b"3");
        fx.change(&file_id, "Benchy.3mf", b"4");
        fx.change(&file_id, "Benchy.3mf", b"5");
        set_label(&fx.db.conn().unwrap(), &v2.id, Some("gut")).unwrap();

        let removed = apply_retention(&fx.db, &file_id, 2).unwrap();
        assert_eq!(removed, 2); // v1 und v3; v2 hat ein Label
        let left: Vec<u32> = fx.versions(&file_id).iter().map(|v| v.number).collect();
        assert_eq!(left, vec![5, 4, 2]);
        assert_eq!(fx.refcount(&v1.blob_hash), 0);

        // Verlauf bleibt verkettet: v4 → v2 (v3 gelöscht), v2 → None (v1 gelöscht).
        let all = fx.versions(&file_id);
        assert_eq!(all[1].parent_id.as_deref(), Some(v2.id.as_str()));
        assert_eq!(all[2].parent_id, None);
    }

    #[test]
    fn retention_zero_means_unlimited() {
        let fx = Fixture::new();
        let (file_id, _) = fx.add("Benchy.3mf", b"1");
        fx.change(&file_id, "Benchy.3mf", b"2");
        assert_eq!(apply_retention(&fx.db, &file_id, 0).unwrap(), 0);
        assert_eq!(fx.versions(&file_id).len(), 2);
    }

    #[test]
    fn retention_clears_restore_reference() {
        let fx = Fixture::new();
        let (file_id, v1) = fx.add("Benchy.3mf", b"1");
        fx.change(&file_id, "Benchy.3mf", b"2");
        let r = restore_version(&fx.db, &fx.store, fx.dir.path(), &v1.id).unwrap();
        apply_retention(&fx.db, &file_id, 1).unwrap();
        let left = fx.versions(&file_id);
        assert_eq!(left.len(), 1);
        assert_eq!(left[0].id, r.version.id);
        assert_eq!(left[0].restored_from, None);
        assert_eq!(left[0].message, "Wiederhergestellt aus Version 1");
    }

    #[test]
    fn gc_removes_only_unreferenced_blobs() {
        let fx = Fixture::new();
        let (file_id, v1) = fx.add("Benchy.3mf", b"1");
        let v2 = fx.change(&file_id, "Benchy.3mf", b"2");
        let v3 = fx.change(&file_id, "Benchy.3mf", b"3");
        // Eine zweite Datei teilt sich den Inhalt von v2.
        let (_, other) = fx.add("Kopie.3mf", b"2");
        assert_eq!(other.blob_hash, v2.blob_hash);

        apply_retention(&fx.db, &file_id, 1).unwrap(); // löscht v1, v2
        let report = run_gc(
            &fx.db,
            &fx.store,
            &fx.layout.thumbnails_dir(),
            ORPHAN_MIN_AGE,
        )
        .unwrap();
        assert_eq!(report.removed_blobs, 1);
        assert_eq!(report.freed_bytes, 1);
        assert!(!fx.store.contains(&v1.blob_hash));
        assert!(fx.store.contains(&v2.blob_hash)); // noch von Kopie.3mf benutzt
        assert!(fx.store.contains(&v3.blob_hash));
        assert_eq!(fx.refcount(&v1.blob_hash), -1); // Zeile entfernt
    }

    #[test]
    fn gc_repairs_wrong_refcount_instead_of_deleting() {
        let fx = Fixture::new();
        let (_, v1) = fx.add("Benchy.3mf", b"1");
        fx.db
            .conn()
            .unwrap()
            .execute("UPDATE blobs SET refcount = 0", [])
            .unwrap();
        let report = run_gc(
            &fx.db,
            &fx.store,
            &fx.layout.thumbnails_dir(),
            ORPHAN_MIN_AGE,
        )
        .unwrap();
        assert_eq!(report.removed_blobs, 0);
        assert!(fx.store.contains(&v1.blob_hash));
        assert_eq!(fx.refcount(&v1.blob_hash), 1);
    }

    #[test]
    fn gc_removes_orphan_files_and_thumbnails() {
        let fx = Fixture::new();
        let (_, v1) = fx.add("Benchy.3mf", b"1");
        // Blob-Datei ohne DB-Eintrag (abgebrochener Commit).
        let stray = fx.working_copy("stray.stl");
        fs::write(&stray, b"verwaist").unwrap();
        let orphan = fx.store.store_file(&stray).unwrap();
        let thumbs = fx.layout.thumbnails_dir();
        fs::write(thumbs.join(format!("{}.png", v1.id)), b"png").unwrap();
        fs::write(thumbs.join("geloeschte-version.png"), b"png").unwrap();

        // Zu jung → bleibt.
        let r = run_gc(&fx.db, &fx.store, &thumbs, ORPHAN_MIN_AGE).unwrap();
        assert!(fx.store.contains(&orphan.hash));
        assert_eq!(r.removed_thumbnails, 1);
        assert!(thumbs.join(format!("{}.png", v1.id)).is_file());

        let r = run_gc(&fx.db, &fx.store, &thumbs, Duration::ZERO).unwrap();
        assert_eq!(r.removed_blobs, 1);
        assert!(!fx.store.contains(&orphan.hash));
        assert!(fx.store.contains(&v1.blob_hash));
    }

    #[test]
    fn stats_count_deduplicated_storage() {
        let fx = Fixture::new();
        let (file_id, _) = fx.add("A.stl", b"12345");
        fx.add("B.stl", b"12345");
        fx.change(&file_id, "A.stl", b"123");
        let s = storage_stats(&fx.db).unwrap();
        assert_eq!(s.version_count, 3);
        assert_eq!(s.blob_count, 2);
        assert_eq!(s.history_bytes, 8);
    }
}
