//! Im Frontend gerenderte Vorschaubilder (CLAUDE.md 10.3).
//!
//! Das Backend merkt sich nur, welche HEAD-Versionen noch ein Bild brauchen;
//! das Frontend holt sich diese Liste (`thumbnail_jobs`), rendert und schickt
//! das PNG zurück. Gleicher Inhalt (Blob) bekommt dasselbe Bild.

use std::collections::BTreeSet;

use rusqlite::params;
use serde::Serialize;

use super::{LibraryError, LibraryService};
use crate::formats::FileKind;
use crate::thumbnails;

/// Größtes akzeptiertes PNG (512×512 mit Alpha bleibt weit darunter).
pub const MAX_RENDERED_PNG: usize = 8 * 1024 * 1024;
const PNG_SIGNATURE: &[u8] = &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ThumbnailJob {
    pub version_id: String,
    pub project_id: String,
    pub kind: FileKind,
    pub size: u64,
}

impl LibraryService {
    /// HEAD-Versionen ohne Vorschaubild, die analysiert sind und deren Rendern
    /// nicht schon fehlgeschlagen ist. Neueste zuerst.
    pub fn thumbnail_jobs(&self, limit: usize) -> Result<Vec<ThumbnailJob>, LibraryError> {
        let conn = self.db.conn()?;
        let mut stmt = conn.prepare(
            "SELECT v.id, f.project_id, f.kind, v.size
             FROM files f JOIN versions v ON v.id = f.head_version_id
             WHERE f.deleted_at IS NULL AND v.analyzed = 1 AND v.thumbnail_failed = 0
               AND NOT EXISTS (SELECT 1 FROM thumbnails t WHERE t.version_id = v.id)
             ORDER BY v.created_at DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map([limit as i64], |r| {
            let kind: String = r.get(2)?;
            Ok(ThumbnailJob {
                version_id: r.get(0)?,
                project_id: r.get(1)?,
                kind: FileKind::parse(&kind).unwrap_or(FileKind::Stl),
                size: r.get::<_, i64>(3)? as u64,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Speichert ein gerendertes PNG für die Version und alle Versionen mit
    /// gleichem Inhalt, die noch kein Bild haben. Ein eingebettetes Bild wird
    /// nie überschrieben. Liefert die betroffenen Projekt-IDs.
    pub fn save_rendered_thumbnail(
        &self,
        version_id: &str,
        png: &[u8],
    ) -> Result<Vec<String>, LibraryError> {
        if png.len() > MAX_RENDERED_PNG || !png.starts_with(PNG_SIGNATURE) {
            return Err(LibraryError::InvalidThumbnail);
        }
        let targets: Vec<(String, String)> = {
            let conn = self.db.conn()?;
            let mut stmt = conn.prepare(
                "SELECT v.id, f.project_id FROM versions v JOIN files f ON f.id = v.file_id
                 WHERE v.blob_hash = (SELECT blob_hash FROM versions WHERE id = ?1)
                   AND NOT EXISTS (SELECT 1 FROM thumbnails t WHERE t.version_id = v.id)",
            )?;
            let rows = stmt.query_map([version_id], |r| Ok((r.get(0)?, r.get(1)?)))?;
            rows.collect::<Result<_, _>>()?
        };
        if targets.is_empty() {
            // Unbekannte Version oder schon versorgt.
            let exists: bool = self.db.conn()?.query_row(
                "SELECT EXISTS (SELECT 1 FROM versions WHERE id = ?1)",
                [version_id],
                |r| r.get(0),
            )?;
            if !exists {
                return Err(crate::vcs::VcsError::VersionNotFound(version_id.into()).into());
            }
            return Ok(Vec::new());
        }

        let dir = self.layout.thumbnails_dir();
        for (vid, _) in &targets {
            thumbnails::write_file(&dir, vid, png).map_err(super::io_err(&dir))?;
        }
        let conn = self.db.conn()?;
        let tx = conn.unchecked_transaction()?;
        for (vid, _) in &targets {
            thumbnails::record(&tx, vid, thumbnails::SOURCE_RENDERED)?;
            tx.execute(
                "UPDATE versions SET thumbnail_failed = 0 WHERE id = ?1",
                [vid],
            )?;
        }
        tx.commit()?;
        let projects: BTreeSet<String> = targets.into_iter().map(|(_, p)| p).collect();
        Ok(projects.into_iter().collect())
    }

    /// Rendern ist fehlgeschlagen → bis zum nächsten Öffnen nicht erneut versuchen.
    /// Gilt für alle Versionen mit gleichem Inhalt. Liefert die Projekt-IDs.
    pub fn mark_thumbnail_failed(&self, version_id: &str) -> Result<Vec<String>, LibraryError> {
        let conn = self.db.conn()?;
        conn.execute(
            "UPDATE versions SET thumbnail_failed = 1
             WHERE blob_hash = (SELECT blob_hash FROM versions WHERE id = ?1)",
            params![version_id],
        )?;
        let mut stmt = conn.prepare(
            "SELECT DISTINCT f.project_id FROM versions v JOIN files f ON f.id = v.file_id
             WHERE v.blob_hash = (SELECT blob_hash FROM versions WHERE id = ?1)",
        )?;
        let rows = stmt.query_map([version_id], |r| r.get(0))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Beim Öffnen: Fehlversuche vergessen, damit sie einmal neu probiert werden.
    pub fn reset_thumbnail_failures(&self) -> Result<(), LibraryError> {
        self.db.conn()?.execute(
            "UPDATE versions SET thumbnail_failed = 0 WHERE thumbnail_failed = 1",
            [],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::formats::threemf::tests::{bambu_fixture, PNG_1X1};
    use crate::vcs::VersionSource;
    use chrono::NaiveDate;
    use std::fs;

    const STL: &str = "solid t\nfacet normal 0 0 1\nouter loop\nvertex 0 0 0\nvertex 1 0 0\nvertex 0 1 0\nendloop\nendfacet\nendsolid t\n";

    fn add(lib: &LibraryService, dir: &std::path::Path, name: &str) -> (String, String) {
        let p = dir.join(name);
        if name.ends_with(".3mf") {
            bambu_fixture(&p);
        } else {
            fs::write(&p, STL).unwrap();
        }
        let day = NaiveDate::from_ymd_opt(2026, 12, 10).unwrap();
        let c = lib
            .create_project_from_loose(
                &p,
                day,
                "2026-12-10T09:00:00.000Z",
                VersionSource::Import,
                "x",
            )
            .unwrap();
        (c.project_id, c.version.id)
    }

    #[test]
    fn jobs_list_only_analyzed_heads_without_image() {
        let dir = tempfile::tempdir().unwrap();
        let lib = LibraryService::open(dir.path()).unwrap();
        let (_, v3mf) = add(&lib, dir.path(), "Benchy.3mf");
        let (_, vstl) = add(&lib, dir.path(), "Teil.stl");
        assert!(
            lib.thumbnail_jobs(10).unwrap().is_empty(),
            "vor der Analyse nichts"
        );
        lib.analyze_pending(10).unwrap();
        let jobs = lib.thumbnail_jobs(10).unwrap();
        assert_eq!(jobs.len(), 1);
        assert_eq!(jobs[0].version_id, vstl);
        assert_eq!(jobs[0].kind, FileKind::Stl);
        assert!(lib.thumbnail_path(&v3mf).unwrap().is_some());
    }

    #[test]
    fn saving_covers_twins_and_removes_job() {
        let dir = tempfile::tempdir().unwrap();
        let lib = LibraryService::open(dir.path()).unwrap();
        let (pa, va) = add(&lib, dir.path(), "A.stl");
        let (pb, vb) = add(&lib, dir.path(), "B.stl"); // gleicher Inhalt
        lib.analyze_pending(10).unwrap();
        assert_eq!(lib.thumbnail_jobs(10).unwrap().len(), 2);

        let mut projects = lib.save_rendered_thumbnail(&va, PNG_1X1).unwrap();
        projects.sort();
        let mut expected = vec![pa, pb];
        expected.sort();
        assert_eq!(projects, expected);
        assert!(lib.thumbnail_jobs(10).unwrap().is_empty());
        for v in [&va, &vb] {
            let p = lib.thumbnail_path(v).unwrap().expect("Bild");
            assert_eq!(fs::read(p).unwrap(), PNG_1X1);
        }
        let source: String = lib
            .db()
            .conn()
            .unwrap()
            .query_row(
                "SELECT source FROM thumbnails WHERE version_id = ?1",
                [&vb],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(source, thumbnails::SOURCE_RENDERED);
    }

    #[test]
    fn embedded_image_is_never_replaced() {
        let dir = tempfile::tempdir().unwrap();
        let lib = LibraryService::open(dir.path()).unwrap();
        let (_, v) = add(&lib, dir.path(), "Benchy.3mf");
        lib.analyze_pending(10).unwrap();
        let mut other = PNG_1X1.to_vec();
        other.extend_from_slice(b"anders");
        assert!(lib.save_rendered_thumbnail(&v, &other).unwrap().is_empty());
        let p = lib.thumbnail_path(&v).unwrap().unwrap();
        assert_eq!(fs::read(p).unwrap(), PNG_1X1);
    }

    #[test]
    fn rejects_non_png_and_unknown_versions() {
        let dir = tempfile::tempdir().unwrap();
        let lib = LibraryService::open(dir.path()).unwrap();
        let (_, v) = add(&lib, dir.path(), "Teil.stl");
        assert!(matches!(
            lib.save_rendered_thumbnail(&v, b"GIF89a"),
            Err(LibraryError::InvalidThumbnail)
        ));
        assert!(lib
            .save_rendered_thumbnail("gibt-es-nicht", PNG_1X1)
            .is_err());
    }

    #[test]
    fn failures_are_skipped_until_reset() {
        let dir = tempfile::tempdir().unwrap();
        let lib = LibraryService::open(dir.path()).unwrap();
        let (p, v) = add(&lib, dir.path(), "Teil.stl");
        lib.analyze_pending(10).unwrap();
        assert_eq!(lib.mark_thumbnail_failed(&v).unwrap(), vec![p]);
        assert!(lib.thumbnail_jobs(10).unwrap().is_empty());
        lib.reset_thumbnail_failures().unwrap();
        assert_eq!(lib.thumbnail_jobs(10).unwrap().len(), 1);
    }
}
