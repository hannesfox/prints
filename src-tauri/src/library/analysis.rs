//! Analyse-Warteschlange: Metadaten + eingebettete Vorschaubilder neuer Versionen.
//! Gleicher Inhalt (Blob) wird nur einmal analysiert und sonst übernommen.

use std::fs;

use rusqlite::{params, OptionalExtension};

use super::{LibraryError, LibraryService};
use crate::formats::{self, FileKind};
use crate::thumbnails;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Analyzed {
    pub version_id: String,
    pub project_id: String,
    pub kind: FileKind,
    pub has_thumbnail: bool,
}

struct Pending {
    version_id: String,
    blob_hash: String,
    kind: FileKind,
    project_id: String,
}

impl LibraryService {
    /// Analysiert bis zu `limit` noch nicht analysierte Versionen (neueste zuerst).
    /// Eine leere Liste heißt: nichts mehr zu tun.
    pub fn analyze_pending(&self, limit: usize) -> Result<Vec<Analyzed>, LibraryError> {
        let pending: Vec<Pending> = {
            let conn = self.db.conn()?;
            let mut stmt = conn.prepare(
                "SELECT v.id, v.blob_hash, f.kind, f.project_id
                 FROM versions v JOIN files f ON f.id = v.file_id
                 WHERE v.analyzed = 0
                 ORDER BY v.created_at DESC LIMIT ?1",
            )?;
            let rows = stmt.query_map([limit as i64], |r| {
                let kind: String = r.get(2)?;
                Ok(Pending {
                    version_id: r.get(0)?,
                    blob_hash: r.get(1)?,
                    kind: FileKind::parse(&kind).unwrap_or(FileKind::Stl),
                    project_id: r.get(3)?,
                })
            })?;
            rows.collect::<Result<_, _>>()?
        };

        let mut done = Vec::with_capacity(pending.len());
        for p in pending {
            let has_thumbnail = match self.analyze_one(&p) {
                Ok(t) => t,
                Err(e) => {
                    tracing::warn!(version = %p.version_id, error = %e, "Analyse fehlgeschlagen");
                    // Nicht endlos erneut versuchen.
                    self.db.conn()?.execute(
                        "UPDATE versions SET analyzed = 1 WHERE id = ?1",
                        [&p.version_id],
                    )?;
                    false
                }
            };
            done.push(Analyzed {
                version_id: p.version_id,
                project_id: p.project_id,
                kind: p.kind,
                has_thumbnail,
            });
        }
        Ok(done)
    }

    fn analyze_one(&self, p: &Pending) -> Result<bool, LibraryError> {
        let thumbs = self.layout.thumbnails_dir();

        // Gleicher Inhalt schon analysiert? → übernehmen.
        let twin: Option<(String, Option<String>)> = self
            .db
            .conn()?
            .query_row(
                "SELECT v.id, t.path FROM versions v LEFT JOIN thumbnails t ON t.version_id = v.id
                 WHERE v.blob_hash = ?1 AND v.analyzed = 1 AND v.id != ?2 LIMIT 1",
                params![p.blob_hash, p.version_id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        if let Some((twin_id, twin_thumb)) = twin {
            let mut has_thumb = false;
            if let Some(rel) = twin_thumb {
                if let Ok(png) = fs::read(thumbs.join(rel)) {
                    thumbnails::write_file(&thumbs, &p.version_id, &png)
                        .map_err(super::io_err(&thumbs))?;
                    has_thumb = true;
                }
            }
            let conn = self.db.conn()?;
            let tx = conn.unchecked_transaction()?;
            tx.execute(
                "INSERT OR REPLACE INTO meta (version_id, key, value)
                 SELECT ?1, key, value FROM meta WHERE version_id = ?2",
                params![p.version_id, twin_id],
            )?;
            if has_thumb {
                let source: String = tx
                    .query_row(
                        "SELECT source FROM thumbnails WHERE version_id = ?1",
                        [&twin_id],
                        |r| r.get(0),
                    )
                    .unwrap_or_else(|_| thumbnails::SOURCE_EMBEDDED.to_string());
                thumbnails::record(&tx, &p.version_id, &source)?;
            }
            tx.execute(
                "UPDATE versions SET analyzed = 1 WHERE id = ?1",
                [&p.version_id],
            )?;
            tx.commit()?;
            return Ok(has_thumb);
        }

        let blob = self.store.blob_path(&p.blob_hash);
        let analysis = formats::analyze(&blob, p.kind).map_err(super::io_err(&blob))?;
        let has_thumb = match &analysis.thumbnail_png {
            Some(png) => {
                thumbnails::write_file(&thumbs, &p.version_id, png)
                    .map_err(super::io_err(&thumbs))?;
                true
            }
            None => false,
        };
        let conn = self.db.conn()?;
        let tx = conn.unchecked_transaction()?;
        for (k, v) in &analysis.meta {
            tx.execute(
                "INSERT OR REPLACE INTO meta (version_id, key, value) VALUES (?1, ?2, ?3)",
                params![p.version_id, k, v],
            )?;
        }
        if has_thumb {
            thumbnails::record(&tx, &p.version_id, thumbnails::SOURCE_EMBEDDED)?;
        }
        tx.execute(
            "UPDATE versions SET analyzed = 1 WHERE id = ?1",
            [&p.version_id],
        )?;
        tx.commit()?;
        Ok(has_thumb)
    }

    /// Absoluter Pfad des Vorschaubilds einer Version.
    pub fn thumbnail_path(
        &self,
        version_id: &str,
    ) -> Result<Option<std::path::PathBuf>, LibraryError> {
        Ok(thumbnails::path_for(
            &*self.db.conn()?,
            &self.layout.thumbnails_dir(),
            version_id,
        )?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::formats::threemf::tests::{bambu_fixture, PNG_1X1};
    use crate::vcs::history::load_meta;
    use crate::vcs::VersionSource;
    use chrono::NaiveDate;

    fn day() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 10).unwrap()
    }

    #[test]
    fn analyzes_new_versions_once_and_reuses_twins() {
        let dir = tempfile::tempdir().unwrap();
        let lib = LibraryService::open(dir.path()).unwrap();
        let a = dir.path().join("Benchy.3mf");
        bambu_fixture(&a);
        let b = dir.path().join("Kopie.3mf");
        fs::copy(&a, &b).unwrap();
        let s = dir.path().join("Teil.stl");
        fs::write(&s, "solid t\nfacet normal 0 0 1\nouter loop\nvertex 0 0 0\nvertex 1 0 0\nvertex 0 1 0\nendloop\nendfacet\nendsolid t\n").unwrap();
        let pa = lib
            .create_project_from_loose(
                &a,
                day(),
                "2026-12-10T09:00:00.000Z",
                VersionSource::Import,
                "x",
            )
            .unwrap();
        let pb = lib
            .create_project_from_loose(
                &b,
                day(),
                "2026-12-10T09:00:00.000Z",
                VersionSource::Import,
                "x",
            )
            .unwrap();
        let ps = lib
            .create_project_from_loose(
                &s,
                day(),
                "2026-12-10T09:00:00.000Z",
                VersionSource::Import,
                "x",
            )
            .unwrap();

        let done = lib.analyze_pending(10).unwrap();
        assert_eq!(done.len(), 3);
        assert!(lib.analyze_pending(10).unwrap().is_empty());

        for p in [&pa, &pb] {
            let path = lib
                .thumbnail_path(&p.version.id)
                .unwrap()
                .expect("Vorschaubild");
            assert_eq!(fs::read(path).unwrap(), PNG_1X1);
            let meta = load_meta(&lib.db().conn().unwrap(), &p.version.id).unwrap();
            assert_eq!(meta["print_time_s"], "6025");
        }
        let stl = done.iter().find(|d| d.version_id == ps.version.id).unwrap();
        assert!(!stl.has_thumbnail);
        assert_eq!(stl.kind, FileKind::Stl);
        assert_eq!(
            load_meta(&lib.db().conn().unwrap(), &ps.version.id).unwrap()["triangles"],
            "1"
        );
    }

    #[test]
    fn broken_file_is_marked_analyzed_without_meta() {
        let dir = tempfile::tempdir().unwrap();
        let lib = LibraryService::open(dir.path()).unwrap();
        let a = dir.path().join("Kaputt.3mf");
        fs::write(&a, b"kein zip").unwrap();
        let p = lib
            .create_project_from_loose(
                &a,
                day(),
                "2026-12-10T09:00:00.000Z",
                VersionSource::Import,
                "x",
            )
            .unwrap();
        let done = lib.analyze_pending(10).unwrap();
        assert_eq!(done.len(), 1);
        assert!(!done[0].has_thumbnail);
        assert!(lib.analyze_pending(10).unwrap().is_empty());
        assert!(load_meta(&lib.db().conn().unwrap(), &p.version.id)
            .unwrap()
            .is_empty());
    }
}
