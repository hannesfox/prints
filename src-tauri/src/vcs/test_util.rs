//! Testhilfen: temporäre Bibliothek mit einem Projekt.

use std::fs;
use std::path::PathBuf;

use tempfile::TempDir;

use super::commit::{add_file, commit_working_copy};
use super::history::list_versions;
use super::{CommitOutcome, ObjectStore, VersionInfo, VersionSource};
use crate::db::{queries, Database};
use crate::formats::FileKind;
use crate::library::LibraryLayout;

pub struct Fixture {
    pub dir: TempDir,
    pub layout: LibraryLayout,
    pub db: Database,
    pub store: ObjectStore,
    pub project_id: String,
    pub folder: String,
}

impl Fixture {
    pub fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let layout = LibraryLayout::new(dir.path());
        for d in [
            layout.objects_dir(),
            layout.tmp_dir(),
            layout.thumbnails_dir(),
        ] {
            fs::create_dir_all(d).unwrap();
        }
        let db = Database::open_in_memory().unwrap();
        let store = ObjectStore::from_layout(&layout);
        let folder = "Benchy_2026-12-10".to_string();
        fs::create_dir_all(dir.path().join(&folder)).unwrap();
        let project_id = queries::insert_project(
            &db.conn().unwrap(),
            "Benchy",
            &folder,
            "2026-12-10T10:00:00.000Z",
        )
        .unwrap();
        Self {
            dir,
            layout,
            db,
            store,
            project_id,
            folder,
        }
    }

    pub fn working_copy(&self, name: &str) -> PathBuf {
        self.dir.path().join(&self.folder).join(name)
    }

    /// Neue Datei mit Inhalt anlegen und als Version 1 aufnehmen.
    pub fn add(&self, name: &str, content: &[u8]) -> (String, VersionInfo) {
        let path = self.working_copy(name);
        fs::write(&path, content).unwrap();
        let kind = FileKind::from_path(&path).unwrap_or(FileKind::Stl);
        add_file(
            &self.db,
            &self.store,
            &self.project_id,
            name,
            kind,
            &path,
            VersionSource::Watch,
            "Hinzugefügt",
        )
        .unwrap()
    }

    /// Arbeitskopie ändern und committen; erwartet eine neue Version.
    pub fn change(&self, file_id: &str, name: &str, content: &[u8]) -> VersionInfo {
        let path = self.working_copy(name);
        fs::write(&path, content).unwrap();
        match commit_working_copy(
            &self.db,
            &self.store,
            file_id,
            &path,
            VersionSource::Watch,
            "Gespeichert",
        )
        .unwrap()
        {
            CommitOutcome::Created(v) => v,
            CommitOutcome::Unchanged(_) => panic!("erwartete neue Version"),
        }
    }

    pub fn versions(&self, file_id: &str) -> Vec<VersionInfo> {
        list_versions(&self.db.conn().unwrap(), file_id).unwrap()
    }

    pub fn refcount(&self, hash: &str) -> i64 {
        self.db
            .conn()
            .unwrap()
            .query_row("SELECT refcount FROM blobs WHERE hash = ?1", [hash], |r| {
                r.get(0)
            })
            .unwrap_or(-1)
    }
}
