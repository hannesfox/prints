//! Integritätsprüfung („Bibliothek prüfen“, CLAUDE.md 7.4).

use std::path::Path;

use serde::Serialize;

use super::object_store::BlobState;
use super::{io_err, ObjectStore, VcsError};
use crate::db::queries::FileLocation;
use crate::db::Database;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkingCopyIssue {
    pub file_id: String,
    pub project_id: String,
    /// Pfad relativ zur Bibliothek, mit `/`.
    pub path: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VerifyReport {
    pub checked_blobs: u64,
    pub missing_blobs: Vec<String>,
    pub corrupt_blobs: Vec<String>,
    /// Arbeitskopie weicht vom HEAD ab → nach Bestätigung als neue Version übernehmen.
    pub modified_working_copies: Vec<WorkingCopyIssue>,
    /// Arbeitskopie fehlt → „Letzte Version wiederherstellen“ anbieten.
    pub missing_working_copies: Vec<WorkingCopyIssue>,
}

impl VerifyReport {
    pub fn is_clean(&self) -> bool {
        self.missing_blobs.is_empty()
            && self.corrupt_blobs.is_empty()
            && self.modified_working_copies.is_empty()
            && self.missing_working_copies.is_empty()
    }
}

/// Hasht alle Blobs neu und vergleicht alle Arbeitskopien mit ihrem HEAD.
/// Verändert nichts.
pub fn verify_library(
    db: &Database,
    store: &ObjectStore,
    root: &Path,
) -> Result<VerifyReport, VcsError> {
    let mut report = VerifyReport::default();

    let hashes: Vec<String> = {
        let conn = db.conn()?;
        let mut stmt = conn.prepare("SELECT hash FROM blobs WHERE refcount > 0 ORDER BY hash")?;
        let rows = stmt.query_map([], |r| r.get(0))?;
        rows.collect::<Result<_, _>>()?
    };
    for hash in hashes {
        report.checked_blobs += 1;
        let path = store.blob_path(&hash);
        match store.verify_blob(&hash).map_err(io_err(&path))? {
            BlobState::Ok => {}
            BlobState::Missing => report.missing_blobs.push(hash),
            BlobState::Corrupt => report.corrupt_blobs.push(hash),
        }
    }

    let files: Vec<(FileLocation, String)> = {
        let conn = db.conn()?;
        let mut stmt = conn.prepare(
            "SELECT f.id, f.project_id, p.folder_name, f.file_name, v.blob_hash
             FROM files f
             JOIN projects p ON p.id = f.project_id
             JOIN versions v ON v.id = f.head_version_id
             WHERE f.deleted_at IS NULL AND p.deleted_at IS NULL
             ORDER BY p.folder_name, f.file_name",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok((
                FileLocation {
                    file_id: r.get(0)?,
                    project_id: r.get(1)?,
                    folder_name: r.get(2)?,
                    file_name: r.get(3)?,
                },
                r.get(4)?,
            ))
        })?;
        rows.collect::<Result<_, _>>()?
    };
    for (loc, head_hash) in files {
        let path = root.join(loc.relative_path());
        let issue = WorkingCopyIssue {
            path: format!("{}/{}", loc.folder_name, loc.file_name),
            file_id: loc.file_id,
            project_id: loc.project_id,
        };
        if !path.is_file() {
            report.missing_working_copies.push(issue);
            continue;
        }
        let info = ObjectStore::hash_file(&path).map_err(io_err(&path))?;
        if info.hash != head_hash {
            report.modified_working_copies.push(issue);
        }
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vcs::commit::commit_working_copy;
    use crate::vcs::test_util::Fixture;
    use crate::vcs::VersionSource;
    use std::fs;

    #[test]
    fn clean_library_reports_nothing() {
        let fx = Fixture::new();
        let (file_id, _) = fx.add("Benchy.3mf", b"1");
        fx.change(&file_id, "Benchy.3mf", b"2");
        let r = verify_library(&fx.db, &fx.store, fx.dir.path()).unwrap();
        assert!(r.is_clean(), "{r:?}");
        assert_eq!(r.checked_blobs, 2);
    }

    #[test]
    fn finds_missing_corrupt_and_divergent_files() {
        let fx = Fixture::new();
        let (a_id, a1) = fx.add("A.stl", b"a1");
        let a2 = fx.change(&a_id, "A.stl", b"a2");
        let (b_id, _) = fx.add("B.stl", b"b1");

        fx.store.remove_blob(&a1.blob_hash).unwrap();
        // Blob von a2 beschädigen
        let p = fx.store.blob_path(&a2.blob_hash);
        let mut perms = fs::metadata(&p).unwrap().permissions();
        #[allow(clippy::permissions_set_readonly_false)]
        perms.set_readonly(false);
        fs::set_permissions(&p, perms).unwrap();
        fs::write(&p, b"kaputt").unwrap();
        // A.stl extern geändert, B.stl gelöscht
        fs::write(fx.working_copy("A.stl"), b"extern").unwrap();
        fs::remove_file(fx.working_copy("B.stl")).unwrap();

        let r = verify_library(&fx.db, &fx.store, fx.dir.path()).unwrap();
        assert_eq!(r.missing_blobs, vec![a1.blob_hash.clone()]);
        assert_eq!(r.corrupt_blobs, vec![a2.blob_hash.clone()]);
        assert_eq!(r.modified_working_copies.len(), 1);
        assert_eq!(r.modified_working_copies[0].file_id, a_id);
        assert_eq!(r.modified_working_copies[0].path, "Benchy_2026-12-10/A.stl");
        assert_eq!(r.missing_working_copies.len(), 1);
        assert_eq!(r.missing_working_copies[0].file_id, b_id);

        // Übernehmen der abweichenden Arbeitskopie (nach Bestätigung) = normaler Commit.
        let out = commit_working_copy(
            &fx.db,
            &fx.store,
            &a_id,
            &fx.working_copy("A.stl"),
            VersionSource::Manual,
            "Arbeitskopie übernommen",
        )
        .unwrap();
        assert!(out.is_created());
        let r = verify_library(&fx.db, &fx.store, fx.dir.path()).unwrap();
        assert!(r.modified_working_copies.is_empty());
    }
}
