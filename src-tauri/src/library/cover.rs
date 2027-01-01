//! Titelbild eines Projekts: entweder die Vorschau einer bestimmten Datei oder
//! ein eigenes Foto (vom Frontend verkleinert, abgelegt in `.printvault/covers`).

use std::fs;

use rusqlite::{params, OptionalExtension};

use super::{io_err, naming, LibraryError, LibraryService};

const MAX_COVER: usize = 8 * 1024 * 1024;
const PNG: &[u8] = &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
const JPEG: &[u8] = &[0xFF, 0xD8, 0xFF];

impl LibraryService {
    fn cover_image(&self, project_id: &str) -> Result<Option<String>, LibraryError> {
        self.db
            .conn()?
            .query_row(
                "SELECT cover_image FROM projects WHERE id = ?1 AND deleted_at IS NULL",
                [project_id],
                |r| r.get(0),
            )
            .optional()?
            .ok_or_else(|| LibraryError::ProjectNotFound(project_id.into()))
    }

    pub(super) fn remove_cover_file(&self, name: &str) {
        if naming::is_safe_component(name) {
            let _ = fs::remove_file(self.layout.covers_dir().join(name));
        }
    }

    /// Vorschau der Datei `file_id` als Titelbild; `None` = automatisch wählen.
    /// Ein eigenes Foto wird dabei entfernt.
    pub fn set_cover_file(
        &self,
        project_id: &str,
        file_id: Option<&str>,
    ) -> Result<(), LibraryError> {
        let old = self.cover_image(project_id)?;
        {
            let conn = self.db.conn()?;
            if let Some(file_id) = file_id {
                conn.query_row(
                    "SELECT 1 FROM files WHERE id = ?1 AND project_id = ?2 AND deleted_at IS NULL",
                    [file_id, project_id],
                    |_| Ok(()),
                )
                .optional()?
                .ok_or_else(|| crate::vcs::VcsError::FileNotFound(file_id.into()))?;
            }
            conn.execute(
                "UPDATE projects SET cover_file_id = ?1, cover_image = NULL WHERE id = ?2",
                params![file_id, project_id],
            )?;
        }
        if let Some(name) = old {
            self.remove_cover_file(&name);
        }
        Ok(())
    }

    /// Eigenes Foto (PNG oder JPEG) als Titelbild.
    pub fn set_cover_image(&self, project_id: &str, image: &[u8]) -> Result<(), LibraryError> {
        let ext = match image {
            i if i.len() > MAX_COVER => return Err(LibraryError::InvalidCover),
            i if i.starts_with(PNG) => "png",
            i if i.starts_with(JPEG) => "jpg",
            _ => return Err(LibraryError::InvalidCover),
        };
        let old = self.cover_image(project_id)?;
        // Neuer Name bei jedem Wechsel, damit die Oberfläche kein altes Bild zeigt.
        let name = format!("{}.{ext}", uuid::Uuid::new_v4());
        let dir = self.layout.covers_dir();
        fs::create_dir_all(&dir).map_err(io_err(&dir))?;
        let path = dir.join(&name);
        let tmp = self.layout.tmp_dir().join(&name);
        fs::write(&tmp, image).map_err(io_err(&tmp))?;
        fs::rename(&tmp, &path).map_err(io_err(&path))?;
        let saved = self.db.conn()?.execute(
            "UPDATE projects SET cover_image = ?1 WHERE id = ?2",
            params![name, project_id],
        );
        if let Err(e) = saved {
            self.remove_cover_file(&name);
            return Err(e.into());
        }
        if let Some(old) = old {
            self.remove_cover_file(&old);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::projects::ProjectQuery;
    use crate::vcs::VersionSource;

    #[test]
    fn file_and_photo_as_cover() {
        let dir = tempfile::tempdir().unwrap();
        let lib = LibraryService::open(dir.path()).unwrap();
        let src = dir.path().join("a.stl");
        fs::write(&src, "solid\nendsolid\n").unwrap();
        let day = chrono::NaiveDate::from_ymd_opt(2026, 12, 10).unwrap();
        let p = lib
            .create_project_from_loose(
                &src,
                day,
                "2026-12-10T09:00:00Z",
                VersionSource::Import,
                "x",
            )
            .unwrap();
        fs::write(dir.path().join("a_2026-12-10/b.stl"), "solid b\nendsolid\n").unwrap();
        let (b, vb) = lib
            .add_file_to_project(
                &p.project_id,
                "a_2026-12-10",
                "b.stl",
                VersionSource::Watch,
                "x",
            )
            .unwrap();
        let first = || {
            lib.list_projects(&ProjectQuery::default())
                .unwrap()
                .items
                .remove(0)
        };
        assert_ne!(first().cover_version_id, Some(vb.id.clone()));
        lib.set_cover_file(&p.project_id, Some(&b)).unwrap();
        assert_eq!(first().cover_version_id, Some(vb.id));
        assert!(lib.set_cover_file(&p.project_id, Some("fremd")).is_err());

        assert!(matches!(
            lib.set_cover_image(&p.project_id, b"GIF89a"),
            Err(LibraryError::InvalidCover)
        ));
        lib.set_cover_image(&p.project_id, b"\xFF\xD8\xFFeins")
            .unwrap();
        let one = first().thumbnail_path.unwrap();
        lib.set_cover_image(&p.project_id, b"\xFF\xD8\xFFzwei")
            .unwrap();
        let two = first().thumbnail_path.unwrap();
        assert!(!std::path::Path::new(&one).exists() && std::path::Path::new(&two).is_file());
        assert!(!first().thumbnail_pending);

        lib.set_cover_file(&p.project_id, None).unwrap();
        assert!(!std::path::Path::new(&two).exists());
        assert!(first().thumbnail_path.is_none());
    }
}
