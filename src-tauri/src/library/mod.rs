//! `LibraryService` – zentrale Fassade für eine geöffnete Bibliothek.
//!
//! Aufbau auf der Festplatte: siehe CLAUDE.md, Abschnitt 5.

pub mod importer;

#[cfg(windows)]
mod hide_windows;

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::db::{queries, Database, DbError};

/// Name des internen Ordners innerhalb der Bibliothek.
pub const INTERNAL_DIR: &str = ".printvault";

/// Version des Formats von `library.json` und der Ordnerstruktur.
pub const LIBRARY_FORMAT_VERSION: u32 = 1;

#[derive(Debug, thiserror::Error)]
pub enum LibraryError {
    #[error("Der Ordner „{0}“ existiert nicht oder ist kein Ordner.")]
    NotADirectory(PathBuf),
    #[error(
        "Die Bibliothek „{path}“ hat Format-Version {found}, diese App kennt nur bis {supported}."
    )]
    FormatTooNew {
        path: PathBuf,
        found: u32,
        supported: u32,
    },
    #[error("„{path}“ ist beschädigt: {source}")]
    InvalidLibraryJson {
        path: PathBuf,
        source: serde_json::Error,
    },
    #[error("Dateizugriff auf „{path}“ fehlgeschlagen: {source}")]
    Io { path: PathBuf, source: io::Error },
    #[error(transparent)]
    Db(#[from] DbError),
}

fn io_err(path: &Path) -> impl FnOnce(io::Error) -> LibraryError + '_ {
    move |source| LibraryError::Io {
        path: path.to_path_buf(),
        source,
    }
}

/// Pfade innerhalb einer Bibliothek.
#[derive(Debug, Clone)]
pub struct LibraryLayout {
    root: PathBuf,
}

impl LibraryLayout {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }
    pub fn root(&self) -> &Path {
        &self.root
    }
    pub fn internal_dir(&self) -> PathBuf {
        self.root.join(INTERNAL_DIR)
    }
    pub fn db_path(&self) -> PathBuf {
        self.internal_dir().join("library.db")
    }
    pub fn objects_dir(&self) -> PathBuf {
        self.internal_dir().join("objects")
    }
    pub fn thumbnails_dir(&self) -> PathBuf {
        self.internal_dir().join("thumbnails")
    }
    pub fn tmp_dir(&self) -> PathBuf {
        self.internal_dir().join("tmp")
    }
    pub fn library_json(&self) -> PathBuf {
        self.internal_dir().join("library.json")
    }
    /// Gibt es hier schon eine PrintVault-Bibliothek?
    pub fn exists(&self) -> bool {
        self.library_json().is_file()
    }
}

/// Inhalt von `.printvault/library.json`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LibraryInfo {
    pub library_id: String,
    pub format_version: u32,
    pub created_at: DateTime<Utc>,
}

/// Eine geöffnete Bibliothek.
pub struct LibraryService {
    layout: LibraryLayout,
    info: LibraryInfo,
    db: Database,
}

impl LibraryService {
    /// Öffnet die Bibliothek im Ordner `root`. Legt `.printvault` samt Datenbank an,
    /// falls noch nicht vorhanden, und räumt verwaiste Dateien in `tmp/` auf.
    pub fn open(root: &Path) -> Result<Self, LibraryError> {
        if !root.is_dir() {
            return Err(LibraryError::NotADirectory(root.to_path_buf()));
        }
        let layout = LibraryLayout::new(root);

        for dir in [
            layout.internal_dir(),
            layout.objects_dir(),
            layout.thumbnails_dir(),
            layout.tmp_dir(),
        ] {
            fs::create_dir_all(&dir).map_err(io_err(&dir))?;
        }
        hide_internal_dir(&layout.internal_dir());

        let info = load_or_create_info(&layout)?;
        clean_tmp(&layout.tmp_dir())?;
        let db = Database::open(&layout.db_path())?;

        tracing::info!(root = %root.display(), library_id = %info.library_id, "Bibliothek geöffnet");
        Ok(Self { layout, info, db })
    }

    pub fn layout(&self) -> &LibraryLayout {
        &self.layout
    }
    pub fn root(&self) -> &Path {
        self.layout.root()
    }
    pub fn info(&self) -> &LibraryInfo {
        &self.info
    }
    pub fn db(&self) -> &Database {
        &self.db
    }

    pub fn project_count(&self) -> Result<u64, LibraryError> {
        let conn = self.db.conn()?;
        Ok(queries::count_projects(&conn)?)
    }
}

fn load_or_create_info(layout: &LibraryLayout) -> Result<LibraryInfo, LibraryError> {
    let path = layout.library_json();
    if path.is_file() {
        let text = fs::read_to_string(&path).map_err(io_err(&path))?;
        let info: LibraryInfo =
            serde_json::from_str(&text).map_err(|source| LibraryError::InvalidLibraryJson {
                path: path.clone(),
                source,
            })?;
        if info.format_version > LIBRARY_FORMAT_VERSION {
            return Err(LibraryError::FormatTooNew {
                path: layout.root().to_path_buf(),
                found: info.format_version,
                supported: LIBRARY_FORMAT_VERSION,
            });
        }
        return Ok(info);
    }

    let info = LibraryInfo {
        library_id: uuid::Uuid::new_v4().to_string(),
        format_version: LIBRARY_FORMAT_VERSION,
        created_at: Utc::now(),
    };
    let json =
        serde_json::to_string_pretty(&info).map_err(|source| LibraryError::InvalidLibraryJson {
            path: path.clone(),
            source,
        })?;
    // Atomar schreiben: erst tmp, dann umbenennen.
    let tmp = layout.tmp_dir().join("library.json.new");
    fs::write(&tmp, json).map_err(io_err(&tmp))?;
    fs::rename(&tmp, &path).map_err(io_err(&path))?;
    Ok(info)
}

/// Löscht alles in `tmp/` – dort liegen nur Zwischenstände abgebrochener Vorgänge
/// und Vorschaukopien, nie Nutzerdaten.
fn clean_tmp(tmp: &Path) -> Result<(), LibraryError> {
    for entry in fs::read_dir(tmp).map_err(io_err(tmp))? {
        let entry = entry.map_err(io_err(tmp))?;
        let path = entry.path();
        let result = if entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
            fs::remove_dir_all(&path)
        } else {
            fs::remove_file(&path)
        };
        if let Err(e) = result {
            // Nicht fatal: z. B. eine noch geöffnete Vorschaudatei.
            tracing::warn!(path = %path.display(), error = %e, "tmp-Eintrag nicht löschbar");
        }
    }
    Ok(())
}

#[cfg(windows)]
fn hide_internal_dir(path: &Path) {
    hide_windows::set_hidden(path);
}

#[cfg(not(windows))]
fn hide_internal_dir(_path: &Path) {
    // Unter macOS/Linux reicht der führende Punkt.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_creates_internal_structure() {
        let dir = tempfile::tempdir().unwrap();
        let lib = LibraryService::open(dir.path()).unwrap();
        let l = lib.layout();
        assert!(l.db_path().is_file());
        assert!(l.objects_dir().is_dir());
        assert!(l.thumbnails_dir().is_dir());
        assert!(l.tmp_dir().is_dir());
        assert!(l.library_json().is_file());
        assert_eq!(lib.info().format_version, LIBRARY_FORMAT_VERSION);
        assert_eq!(lib.project_count().unwrap(), 0);
    }

    #[test]
    fn reopen_keeps_library_id() {
        let dir = tempfile::tempdir().unwrap();
        let id = LibraryService::open(dir.path())
            .unwrap()
            .info()
            .library_id
            .clone();
        let again = LibraryService::open(dir.path()).unwrap();
        assert_eq!(again.info().library_id, id);
    }

    #[test]
    fn open_cleans_tmp() {
        let dir = tempfile::tempdir().unwrap();
        let layout = LibraryLayout::new(dir.path());
        drop(LibraryService::open(dir.path()).unwrap());
        fs::write(layout.tmp_dir().join("orphan"), b"x").unwrap();
        fs::create_dir_all(layout.tmp_dir().join("preview")).unwrap();
        fs::write(layout.tmp_dir().join("preview/a.stl"), b"x").unwrap();
        drop(LibraryService::open(dir.path()).unwrap());
        assert_eq!(fs::read_dir(layout.tmp_dir()).unwrap().count(), 0);
    }

    #[test]
    fn open_rejects_missing_folder() {
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("gibt-es-nicht");
        assert!(matches!(
            LibraryService::open(&missing),
            Err(LibraryError::NotADirectory(_))
        ));
    }

    #[test]
    fn open_rejects_newer_format() {
        let dir = tempfile::tempdir().unwrap();
        let layout = LibraryLayout::new(dir.path());
        fs::create_dir_all(layout.internal_dir()).unwrap();
        fs::write(
            layout.library_json(),
            r#"{"libraryId":"x","formatVersion":999,"createdAt":"2026-01-01T00:00:00Z"}"#,
        )
        .unwrap();
        assert!(matches!(
            LibraryService::open(dir.path()),
            Err(LibraryError::FormatTooNew { .. })
        ));
    }
}
