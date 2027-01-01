//! `AppError` – Fehler an der Command-Grenze. Serialisiert zu `{ code, message }`
//! mit deutscher, nutzerfreundlicher Nachricht.

use serde::ser::SerializeStruct;
use serde::{Serialize, Serializer};

use crate::config::ConfigError;
use crate::db::DbError;
use crate::library::LibraryError;
use crate::slicer::SlicerError;
use crate::vcs::VcsError;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("Es ist keine Bibliothek geöffnet.")]
    NoLibrary,
    #[error(transparent)]
    Library(#[from] LibraryError),
    #[error(transparent)]
    Db(#[from] DbError),
    #[error(transparent)]
    Config(#[from] ConfigError),
    #[error("Es läuft bereits ein Import.")]
    ImportRunning,
    #[error(transparent)]
    Slicer(#[from] SlicerError),
    #[error("„{0}“ fehlt im Projektordner. Stelle zuerst die letzte Version wieder her.")]
    WorkingCopyMissing(String),
    #[error("Im Dateimanager zeigen fehlgeschlagen: {0}")]
    Reveal(String),
    #[error("Interner Fehler: {0}")]
    Internal(String),
}

impl AppError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::NoLibrary => "no_library",
            Self::ImportRunning => "import_running",
            Self::Slicer(SlicerError::NotFound(_)) => "slicer_not_found",
            Self::Slicer(SlicerError::NoneAvailable) => "no_slicer",
            Self::Slicer(SlicerError::Launch { .. }) => "slicer_launch",
            Self::Slicer(SlicerError::InvalidPath(_)) => "invalid_slicer_path",
            Self::Slicer(SlicerError::UnsupportedPathChar(_)) => "slicer_path_chars",
            Self::WorkingCopyMissing(_) => "working_copy_missing",
            Self::Reveal(_) => "reveal_failed",
            Self::Library(LibraryError::NotADirectory(_)) => "invalid_library_path",
            Self::Library(LibraryError::FormatTooNew { .. }) => "library_too_new",
            Self::Library(LibraryError::InvalidLibraryJson { .. }) => "library_corrupt",
            Self::Library(LibraryError::Io { .. }) => "io",
            Self::Library(LibraryError::Db(_)) | Self::Db(_) => "database",
            Self::Library(LibraryError::Vcs(e)) => match e {
                VcsError::VersionNotFound(_) => "version_not_found",
                VcsError::FileNotFound(_) => "file_not_found",
                VcsError::BlobUnavailable(_) => "blob_unavailable",
                VcsError::Io { .. } => "io",
                VcsError::Db(_) => "database",
            },
            Self::Library(LibraryError::Poisoned) => "internal",
            Self::Library(LibraryError::UnsupportedFile(_)) => "unsupported_file",
            Self::Library(LibraryError::TargetExists(_)) => "target_exists",
            Self::Library(LibraryError::ChangedDuringMove(_)) => "changed_during_move",
            Self::Library(LibraryError::InvalidPathEncoding(_)) => "invalid_path",
            Self::Library(LibraryError::ProjectNotFound(_)) => "project_not_found",
            Self::Library(LibraryError::ExportInsideLibrary) => "export_inside_library",
            Self::Library(LibraryError::FileStillPresent(_)) => "file_still_present",
            Self::Library(LibraryError::InvalidThumbnail) => "invalid_thumbnail",
            Self::Library(LibraryError::InvalidCover) => "invalid_cover",
            Self::Library(LibraryError::CannotSplit) => "cannot_split",
            Self::Library(LibraryError::NestedLibrary(_)) => "nested_library",
            Self::Library(LibraryError::LibraryActive) => "library_active",
            Self::Library(LibraryError::InvalidName) => "invalid_name",
            Self::Library(LibraryError::Trash(_)) => "trash_failed",
            Self::Library(LibraryError::UnsafePath(_)) => "unsafe_path",
            Self::Library(LibraryError::BackupInsideLibrary) => "backup_inside_library",
            Self::Library(LibraryError::BackupRunning) => "backup_running",
            Self::Library(LibraryError::AlbumNotFound(_)) => "album_not_found",
            Self::Library(LibraryError::InvalidAlbumQuery) => "invalid_album_query",
            Self::Config(_) => "settings",
            Self::Internal(_) => "internal",
        }
    }
}

impl Serialize for AppError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut s = serializer.serialize_struct("AppError", 2)?;
        s.serialize_field("code", self.code())?;
        s.serialize_field("message", &self.to_string())?;
        s.end()
    }
}

impl From<tauri::Error> for AppError {
    fn from(e: tauri::Error) -> Self {
        Self::Internal(e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_code_and_message() {
        let json = serde_json::to_value(AppError::NoLibrary).unwrap();
        assert_eq!(json["code"], "no_library");
        assert_eq!(json["message"], "Es ist keine Bibliothek geöffnet.");
    }
}
