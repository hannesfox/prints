//! Versionen anlegen (atomarer Commit-Ablauf, CLAUDE.md 7.3).

use std::path::Path;

use rusqlite::{params, Connection};

use super::history::{get_version, head_version};
use super::{
    io_err, now_iso, BlobInfo, CommitOutcome, ObjectStore, VcsError, VersionInfo, VersionSource,
};
use crate::db::{queries, Database};
use crate::formats::FileKind;

/// Übernimmt den aktuellen Inhalt von `path` als neue Version der Datei `file_id`,
/// sofern er sich vom HEAD unterscheidet.
pub fn commit_working_copy(
    db: &Database,
    store: &ObjectStore,
    file_id: &str,
    path: &Path,
    source: VersionSource,
    message: &str,
) -> Result<CommitOutcome, VcsError> {
    let head = head_version(&*db.conn()?, file_id)?;

    // 1.–2. Hash berechnen; identisch mit HEAD → keine neue Version.
    let quick = ObjectStore::hash_file(path).map_err(io_err(path))?;
    if let Some(h) = head.as_ref().filter(|h| h.blob_hash == quick.hash) {
        return Ok(CommitOutcome::Unchanged(h.clone()));
    }

    // 3. Blob ablegen (ohne DB-Sperre; kann bei großen Dateien dauern).
    //    Maßgeblich ist der Hash des tatsächlich kopierten Inhalts.
    let blob = store.store_file(path).map_err(io_err(path))?;
    if let Some(h) = head.as_ref().filter(|h| h.blob_hash == blob.hash) {
        return Ok(CommitOutcome::Unchanged(h.clone()));
    }

    // 4. DB-Transaktion.
    let mut conn = db.conn()?;
    let tx = conn.transaction()?;
    let version = insert_version(&tx, file_id, &blob, source, message, None)?;
    tx.commit()?;
    Ok(CommitOutcome::Created(version))
}

/// Nimmt eine neue Datei ins Projekt auf: Dateieintrag + Version 1.
#[allow(clippy::too_many_arguments)]
pub fn add_file(
    db: &Database,
    store: &ObjectStore,
    project_id: &str,
    file_name: &str,
    kind: FileKind,
    path: &Path,
    source: VersionSource,
    message: &str,
) -> Result<(String, VersionInfo), VcsError> {
    let blob = store.store_file(path).map_err(io_err(path))?;
    let mut conn = db.conn()?;
    let tx = conn.transaction()?;
    let file_id = queries::insert_file(&tx, project_id, file_name, kind)?;
    let version = insert_version(&tx, &file_id, &blob, source, message, None)?;
    tx.commit()?;
    Ok((file_id, version))
}

/// Fügt eine Version an (number = max+1, parent = HEAD), erhöht den Blob-Refcount
/// und setzt HEAD. Muss innerhalb einer Transaktion aufgerufen werden.
pub(crate) fn insert_version(
    tx: &Connection,
    file_id: &str,
    blob: &BlobInfo,
    source: VersionSource,
    message: &str,
    restored_from: Option<&str>,
) -> Result<VersionInfo, VcsError> {
    let parent = head_version(tx, file_id)?.map(|v| v.id);
    let number: u32 = tx.query_row(
        "SELECT COALESCE(MAX(number), 0) + 1 FROM versions WHERE file_id = ?1",
        [file_id],
        |r| r.get(0),
    )?;
    let id = uuid::Uuid::new_v4().to_string();
    let now = now_iso();
    let size = i64::try_from(blob.size).unwrap_or(i64::MAX);

    tx.execute(
        "INSERT INTO blobs (hash, size, refcount) VALUES (?1, ?2, 1)
         ON CONFLICT(hash) DO UPDATE SET refcount = refcount + 1",
        params![blob.hash, size],
    )?;
    tx.execute(
        "INSERT INTO versions (id, file_id, number, parent_id, blob_hash, size, created_at, message, source, restored_from)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![id, file_id, number, parent, blob.hash, size, now, message, source.as_str(), restored_from],
    )?;
    tx.execute(
        "UPDATE files SET head_version_id = ?1, deleted_at = NULL WHERE id = ?2",
        params![id, file_id],
    )?;
    tx.execute(
        "UPDATE projects SET updated_at = ?1 WHERE id = (SELECT project_id FROM files WHERE id = ?2)",
        params![now, file_id],
    )?;
    get_version(tx, &id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vcs::test_util::Fixture;

    #[test]
    fn first_version_has_number_one_and_no_parent() {
        let fx = Fixture::new();
        let (_, v1) = fx.add("Benchy.3mf", b"eins");
        assert_eq!(v1.number, 1);
        assert_eq!(v1.parent_id, None);
        assert!(v1.is_head);
        assert_eq!(v1.source, VersionSource::Watch);
        assert!(fx.store.contains(&v1.blob_hash));
    }

    #[test]
    fn identical_content_creates_no_new_version() {
        let fx = Fixture::new();
        let (file_id, v1) = fx.add("Benchy.3mf", b"eins");
        let path = fx.working_copy("Benchy.3mf");
        // Slicer speichert erneut ohne Änderung.
        std::fs::write(&path, b"eins").unwrap();
        let out = commit_working_copy(
            &fx.db,
            &fx.store,
            &file_id,
            &path,
            VersionSource::Watch,
            "x",
        )
        .unwrap();
        assert_eq!(out, CommitOutcome::Unchanged(v1));
        assert_eq!(fx.versions(&file_id).len(), 1);
    }

    #[test]
    fn changed_content_creates_linked_version() {
        let fx = Fixture::new();
        let (file_id, v1) = fx.add("Benchy.3mf", b"eins");
        let v2 = fx.change(&file_id, "Benchy.3mf", b"zwei");
        assert_eq!(v2.number, 2);
        assert_eq!(v2.parent_id.as_deref(), Some(v1.id.as_str()));
        assert!(v2.is_head);
        let all = fx.versions(&file_id);
        assert_eq!(all.iter().map(|v| v.number).collect::<Vec<_>>(), vec![2, 1]);
        assert!(!all[1].is_head);
    }

    #[test]
    fn same_content_is_deduplicated_across_files() {
        let fx = Fixture::new();
        let (_, a) = fx.add("A.stl", b"gleich");
        let (_, b) = fx.add("B.stl", b"gleich");
        assert_eq!(a.blob_hash, b.blob_hash);
        assert_eq!(fx.store.list_blobs().unwrap().len(), 1);
        assert_eq!(fx.refcount(&a.blob_hash), 2);
    }

    #[test]
    fn commit_unknown_file_fails() {
        let fx = Fixture::new();
        let path = fx.working_copy("x.stl");
        std::fs::write(&path, b"x").unwrap();
        assert!(matches!(
            commit_working_copy(&fx.db, &fx.store, "nope", &path, VersionSource::Watch, "x"),
            Err(VcsError::FileNotFound(_))
        ));
    }
}
