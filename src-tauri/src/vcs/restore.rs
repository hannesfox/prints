//! Wiederherstellen (nicht-destruktiv) und Exportieren von Versionen.

use std::fs;
use std::path::{Path, PathBuf};

use super::commit::{commit_working_copy, insert_version};
use super::history::{get_version, head_version};
use super::{
    blob_read_err, io_err, BlobInfo, CommitOutcome, ObjectStore, VcsError, VersionInfo,
    VersionSource,
};
use crate::db::{queries, Database};

/// Nachricht der automatischen Sicherung vor dem Wiederherstellen.
pub const BACKUP_MESSAGE: &str = "Automatisch gesichert vor dem Wiederherstellen";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestoreResult {
    /// Neue HEAD-Version (bei identischem Inhalt die bisherige).
    pub version: VersionInfo,
    pub created: bool,
    /// Falls die Arbeitskopie ungesicherte Änderungen hatte: deren Sicherung.
    pub backup: Option<VersionInfo>,
    /// Absoluter Pfad der ersetzten Arbeitskopie (für die Watcher-Unterdrückung).
    pub working_copy: PathBuf,
}

/// Stellt `version_id` wieder her: erzeugt eine **neue** Version mit dem Inhalt der
/// alten (`source='restore'`, `restored_from`) und ersetzt danach die Arbeitskopie.
/// Ungesicherte Änderungen an der Arbeitskopie werden vorher als eigene Version gesichert.
pub fn restore_version(
    db: &Database,
    store: &ObjectStore,
    library_root: &Path,
    version_id: &str,
) -> Result<RestoreResult, VcsError> {
    let (target, location) = {
        let conn = db.conn()?;
        let target = get_version(&conn, version_id)?;
        let location = queries::file_location(&conn, &target.file_id)?
            .ok_or_else(|| VcsError::FileNotFound(target.file_id.clone()))?;
        (target, location)
    };
    let working_copy = library_root.join(location.relative_path());

    // 1. Nichts verlieren: abweichende Arbeitskopie zuerst sichern.
    let backup = if working_copy.is_file() {
        match commit_working_copy(
            db,
            store,
            &target.file_id,
            &working_copy,
            VersionSource::Manual,
            BACKUP_MESSAGE,
        )? {
            CommitOutcome::Created(v) => Some(v),
            CommitOutcome::Unchanged(_) => None,
        }
    } else {
        None
    };

    // 2. Inhalt neben die Arbeitskopie legen und dabei prüfen.
    if let Some(dir) = working_copy.parent() {
        fs::create_dir_all(dir).map_err(io_err(dir))?;
    }
    let blob_path = store.blob_path(&target.blob_hash);
    let staged = store
        .stage_copy(&target.blob_hash, &working_copy)
        .map_err(|e| blob_read_err(&target.blob_hash, &blob_path, e))?;

    // 3. Neue Version (nur wenn sich der Inhalt vom HEAD unterscheidet).
    let (version, created) = {
        let mut conn = db.conn()?;
        let tx = conn.transaction()?;
        let head = head_version(&tx, &target.file_id)?;
        let result = match head {
            Some(h) if h.blob_hash == target.blob_hash => (h, false),
            _ => {
                let blob = BlobInfo {
                    hash: target.blob_hash.clone(),
                    size: target.size,
                };
                let message = format!("Wiederhergestellt aus Version {}", target.number);
                let v = insert_version(
                    &tx,
                    &target.file_id,
                    &blob,
                    VersionSource::Restore,
                    &message,
                    Some(&target.id),
                )?;
                (v, true)
            }
        };
        tx.commit()?;
        result
    };

    // 4. Arbeitskopie atomar ersetzen.
    staged.commit().map_err(io_err(&working_copy))?;

    Ok(RestoreResult {
        version,
        created,
        backup,
        working_copy,
    })
}

/// „Als Kopie exportieren…“: Inhalt der Version nach `target` schreiben.
pub fn export_version(
    db: &Database,
    store: &ObjectStore,
    version_id: &str,
    target: &Path,
) -> Result<(), VcsError> {
    let version = get_version(&*db.conn()?, version_id)?;
    let blob_path = store.blob_path(&version.blob_hash);
    let staged = store
        .stage_copy(&version.blob_hash, target)
        .map_err(|e| blob_read_err(&version.blob_hash, &blob_path, e))?;
    staged.commit().map_err(io_err(target))
}

/// Kopie einer Version unter `preview_dir/<Name>_v<n>.<ext>` (zum Öffnen im Slicer).
/// Änderungen daran werden nicht versioniert.
pub fn preview_copy(
    db: &Database,
    store: &ObjectStore,
    version_id: &str,
    preview_dir: &Path,
) -> Result<PathBuf, VcsError> {
    let (version, location) = {
        let conn = db.conn()?;
        let v = get_version(&conn, version_id)?;
        let loc = queries::file_location(&conn, &v.file_id)?
            .ok_or_else(|| VcsError::FileNotFound(v.file_id.clone()))?;
        (v, loc)
    };
    let base = Path::new(
        location
            .file_name
            .rsplit('/')
            .next()
            .unwrap_or(&location.file_name),
    );
    let stem = base
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let name = match base.extension() {
        Some(ext) => format!("{stem}_v{}.{}", version.number, ext.to_string_lossy()),
        None => format!("{stem}_v{}", version.number),
    };
    fs::create_dir_all(preview_dir).map_err(io_err(preview_dir))?;
    let target = preview_dir.join(name);
    export_version(db, store, version_id, &target)?;
    Ok(target)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vcs::test_util::Fixture;

    #[test]
    fn restore_creates_new_version_and_keeps_history() {
        // Akzeptanzkriterium M6: Restore v1 bei HEAD v3 → v4 mit Inhalt v1, v3 bleibt.
        let fx = Fixture::new();
        let (file_id, v1) = fx.add("Benchy.3mf", b"eins");
        fx.change(&file_id, "Benchy.3mf", b"zwei");
        let v3 = fx.change(&file_id, "Benchy.3mf", b"drei");

        let r = restore_version(&fx.db, &fx.store, fx.dir.path(), &v1.id).unwrap();
        assert!(r.created);
        assert_eq!(r.backup, None);
        let v4 = r.version;
        assert_eq!(v4.number, 4);
        assert_eq!(v4.source, VersionSource::Restore);
        assert_eq!(v4.restored_from.as_deref(), Some(v1.id.as_str()));
        assert_eq!(v4.restored_from_number, Some(1));
        assert_eq!(v4.parent_id.as_deref(), Some(v3.id.as_str()));
        assert_eq!(v4.message, "Wiederhergestellt aus Version 1");
        assert!(v4.is_head);
        assert_eq!(fs::read(fx.working_copy("Benchy.3mf")).unwrap(), b"eins");
        assert_eq!(fx.refcount(&v1.blob_hash), 2);

        // v3 bleibt erreichbar und lässt sich ebenso zurückholen.
        let back = restore_version(&fx.db, &fx.store, fx.dir.path(), &v3.id).unwrap();
        assert_eq!(back.version.number, 5);
        assert_eq!(fs::read(fx.working_copy("Benchy.3mf")).unwrap(), b"drei");
        assert_eq!(fx.versions(&file_id).len(), 5);
    }

    #[test]
    fn restore_backs_up_unsaved_changes_first() {
        let fx = Fixture::new();
        let (file_id, v1) = fx.add("Benchy.3mf", b"eins");
        fx.change(&file_id, "Benchy.3mf", b"zwei");
        // Arbeitskopie geändert, aber (noch) nicht committet.
        fs::write(fx.working_copy("Benchy.3mf"), b"ungesichert").unwrap();

        let r = restore_version(&fx.db, &fx.store, fx.dir.path(), &v1.id).unwrap();
        let backup = r.backup.expect("Sicherung erwartet");
        assert_eq!(backup.number, 3);
        assert_eq!(backup.message, BACKUP_MESSAGE);
        assert_eq!(r.version.number, 4);
        assert_eq!(r.version.parent_id.as_deref(), Some(backup.id.as_str()));

        // Der ungesicherte Stand ist im Verlauf erhalten.
        let out = fx.dir.path().join("check.3mf");
        export_version(&fx.db, &fx.store, &backup.id, &out).unwrap();
        assert_eq!(fs::read(out).unwrap(), b"ungesichert");
    }

    #[test]
    fn restore_of_head_content_only_rewrites_missing_working_copy() {
        let fx = Fixture::new();
        let (file_id, v1) = fx.add("Benchy.3mf", b"eins");
        fs::remove_file(fx.working_copy("Benchy.3mf")).unwrap();
        let r = restore_version(&fx.db, &fx.store, fx.dir.path(), &v1.id).unwrap();
        assert!(!r.created);
        assert_eq!(r.version.id, v1.id);
        assert_eq!(fx.versions(&file_id).len(), 1);
        assert_eq!(fs::read(fx.working_copy("Benchy.3mf")).unwrap(), b"eins");
    }

    #[test]
    fn restore_with_missing_blob_fails_without_touching_anything() {
        let fx = Fixture::new();
        let (file_id, v1) = fx.add("Benchy.3mf", b"eins");
        fx.change(&file_id, "Benchy.3mf", b"zwei");
        fx.store.remove_blob(&v1.blob_hash).unwrap();

        let err = restore_version(&fx.db, &fx.store, fx.dir.path(), &v1.id).unwrap_err();
        assert!(matches!(err, VcsError::BlobUnavailable(_)));
        assert_eq!(fx.versions(&file_id).len(), 2);
        assert_eq!(fs::read(fx.working_copy("Benchy.3mf")).unwrap(), b"zwei");
    }

    #[test]
    fn export_and_preview_copy() {
        let fx = Fixture::new();
        let (file_id, v1) = fx.add("Benchy.3mf", b"eins");
        fx.change(&file_id, "Benchy.3mf", b"zwei");

        let out = fx.dir.path().join("export.3mf");
        export_version(&fx.db, &fx.store, &v1.id, &out).unwrap();
        assert_eq!(fs::read(&out).unwrap(), b"eins");

        let preview_dir = fx.layout.tmp_dir().join("preview");
        let p = preview_copy(&fx.db, &fx.store, &v1.id, &preview_dir).unwrap();
        assert_eq!(p.file_name().unwrap(), "Benchy_v1.3mf");
        assert_eq!(fs::read(&p).unwrap(), b"eins");
    }
}
