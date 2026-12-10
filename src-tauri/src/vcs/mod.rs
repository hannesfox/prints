//! Git-artige Versionierung (CLAUDE.md, Abschnitt 7), selbst implementiert.
//!
//! | Git | PrintVault |
//! |---|---|
//! | Blob | `.printvault/objects/<hash>` |
//! | Commit mit Parent | `versions` mit `parent_id` |
//! | HEAD | `files.head_version_id` |
//! | Working Tree | Datei im Projektordner |
//! | Checkout alter Stand | Wiederherstellen = neue Version mit altem Inhalt |
//! | Tag | `versions.label` |

pub mod commit;
pub mod gc;
pub mod history;
pub mod object_store;
pub mod restore;
pub mod verify;

#[cfg(test)]
pub(crate) mod test_util;

use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::db::DbError;

pub use object_store::{BlobInfo, ObjectStore};

/// Woher eine Version stammt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum VersionSource {
    Import,
    Watch,
    Restore,
    Manual,
}

impl VersionSource {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Import => "import",
            Self::Watch => "watch",
            Self::Restore => "restore",
            Self::Manual => "manual",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "import" => Some(Self::Import),
            "watch" => Some(Self::Watch),
            "restore" => Some(Self::Restore),
            "manual" => Some(Self::Manual),
            _ => None,
        }
    }
}

/// Eine Version, wie sie das Frontend sieht.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VersionInfo {
    pub id: String,
    pub file_id: String,
    pub number: u32,
    pub parent_id: Option<String>,
    pub blob_hash: String,
    pub size: u64,
    pub created_at: String,
    pub message: String,
    pub source: VersionSource,
    pub restored_from: Option<String>,
    /// Nummer der Version, aus der wiederhergestellt wurde (für „↺ aus v2“).
    pub restored_from_number: Option<u32>,
    pub label: Option<String>,
    pub is_head: bool,
}

/// Ergebnis eines Commit-Versuchs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommitOutcome {
    /// Inhalt identisch mit HEAD – keine neue Version.
    Unchanged(VersionInfo),
    Created(VersionInfo),
}

impl CommitOutcome {
    pub fn version(&self) -> &VersionInfo {
        match self {
            Self::Unchanged(v) | Self::Created(v) => v,
        }
    }
    pub fn is_created(&self) -> bool {
        matches!(self, Self::Created(_))
    }
}

#[derive(Debug, thiserror::Error)]
pub enum VcsError {
    #[error("Dateizugriff auf „{path}“ fehlgeschlagen: {source}")]
    Io { path: PathBuf, source: io::Error },
    #[error(transparent)]
    Db(#[from] DbError),
    #[error("Die Version wurde nicht gefunden.")]
    VersionNotFound(String),
    #[error("Die Datei wurde in der Bibliothek nicht gefunden.")]
    FileNotFound(String),
    #[error("Der gespeicherte Inhalt dieser Version fehlt oder ist beschädigt. Bitte „Bibliothek prüfen“ ausführen.")]
    BlobUnavailable(String),
}

impl From<rusqlite::Error> for VcsError {
    fn from(e: rusqlite::Error) -> Self {
        Self::Db(DbError::Sqlite(e))
    }
}

pub(crate) fn io_err(path: &Path) -> impl FnOnce(io::Error) -> VcsError + '_ {
    move |source| VcsError::Io {
        path: path.to_path_buf(),
        source,
    }
}

/// Fehler beim Auslesen eines Blobs: fehlend/beschädigt gesondert melden.
pub(crate) fn blob_read_err(hash: &str, path: &Path, e: io::Error) -> VcsError {
    match e.kind() {
        io::ErrorKind::NotFound | io::ErrorKind::InvalidData => {
            VcsError::BlobUnavailable(hash.to_string())
        }
        _ => VcsError::Io {
            path: path.to_path_buf(),
            source: e,
        },
    }
}

/// Aktueller Zeitstempel für die DB (ISO 8601, UTC).
pub fn now_iso() -> String {
    chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}
