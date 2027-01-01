//! Projektlisten für das Bibliotheksraster: Sortierung, Filter, Paging.

use super::stats::{project_time, project_weight, project_weight_estimated};
use rusqlite::types::Value;
use serde::{Deserialize, Serialize};

use super::{LibraryError, LibraryService};

/// Höchstzahl Einträge pro Seite.
pub const MAX_PAGE: u32 = 1000;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ProjectSort {
    #[default]
    CreatedDesc,
    UpdatedDesc,
    NameAsc,
    /// Längste Druckzeit zuerst (ohne Angabe ans Ende)
    PrintTimeDesc,
    /// Schwerster Druck zuerst (ohne Angabe ans Ende)
    WeightDesc,
    /// Meiste Versionen zuerst
    VersionsDesc,
}

/// Welches Datum für den Zeitraum-Filter gilt.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DateField {
    #[default]
    Created,
    Updated,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ProjectQuery {
    pub sort: ProjectSort,
    pub favorites_only: bool,
    /// Leer = alle Dateitypen; sonst `3mf` / `stl` / `step` / `obj` / `gcode`.
    pub kinds: Vec<String>,
    /// Freitext (FTS5, Präfixsuche über Name, Dateinamen, Tags, Notizen)
    pub text: String,
    /// Alle müssen vorhanden sein
    pub tags: Vec<String>,
    pub date_field: DateField,
    /// ISO 8601 (UTC), inklusive
    pub from: Option<String>,
    /// ISO 8601 (UTC), exklusive
    pub to: Option<String>,
    pub printers: Vec<String>,
    pub filaments: Vec<String>,
    pub slicers: Vec<String>,
    /// Undurchsichtiger Cursor aus `Page::next_cursor`.
    pub cursor: Option<String>,
    pub limit: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectSummary {
    pub id: String,
    pub name: String,
    pub folder_name: String,
    pub created_at: String,
    pub updated_at: String,
    pub favorite: bool,
    pub kinds: Vec<String>,
    pub file_count: u32,
    /// Höchste HEAD-Versionsnummer der Dateien (Badge „v4“).
    pub version_count: u32,
    pub cover_version_id: Option<String>,
    /// Absoluter Pfad des Vorschaubilds (für `convertFileSrc`).
    pub thumbnail_path: Option<String>,
    /// Dateityp und Größe der Cover-Version (für Hover-Live-3D).
    pub cover_kind: Option<String>,
    pub cover_size: Option<u64>,
    /// Vorschaubild kann noch kommen (Analyse steht aus) → Platzhalter-Shimmer.
    pub thumbnail_pending: bool,
    /// Summe über die Dateien des Projekts, soweit der Slicer sie angibt.
    pub print_time_s: Option<f64>,
    pub weight_g: Option<f64>,
    /// Gewicht ganz oder teilweise geschätzt
    pub weight_estimated: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Page<T> {
    pub items: Vec<T>,
    pub next_cursor: Option<String>,
    pub total: u64,
}

impl LibraryService {
    pub fn list_projects(&self, q: &ProjectQuery) -> Result<Page<ProjectSummary>, LibraryError> {
        let limit = q.limit.unwrap_or(200).clamp(1, MAX_PAGE);
        let offset: u64 = q
            .cursor
            .as_deref()
            .and_then(|c| c.parse().ok())
            .unwrap_or(0);

        let (where_sql, mut args) = crate::search::filter_sql(q);
        let (time, weight) = (project_time(), project_weight());
        let estimated = project_weight_estimated();
        let by_time = format!("{time} DESC NULLS LAST, p.created_at DESC, p.id");
        let by_weight = format!("{weight} DESC NULLS LAST, p.created_at DESC, p.id");
        let order = match q.sort {
            ProjectSort::CreatedDesc => "p.created_at DESC, p.id",
            ProjectSort::UpdatedDesc => "p.updated_at DESC, p.id",
            ProjectSort::NameAsc => "p.name COLLATE NOCASE ASC, p.id",
            ProjectSort::PrintTimeDesc => &by_time,
            ProjectSort::WeightDesc => &by_weight,
            ProjectSort::VersionsDesc => {
                "(SELECT MAX(v.number) FROM files f JOIN versions v ON v.id = f.head_version_id
                  WHERE f.project_id = p.id AND f.deleted_at IS NULL) DESC NULLS LAST, p.created_at DESC, p.id"
            }
        };

        let conn = self.db.conn()?;
        let total: i64 = conn.query_row(
            &format!("SELECT COUNT(*) FROM projects p {where_sql}"),
            rusqlite::params_from_iter(args.iter()),
            |r| r.get(0),
        )?;

        let sql = format!(
            "SELECT q.id, q.name, q.folder_name, q.created_at, q.updated_at, q.favorite,
               q.kinds, q.file_count, q.version_count, q.cover, t.path,
               COALESCE((SELECT v.analyzed = 0 OR (t.path IS NULL AND v.thumbnail_failed = 0) FROM versions v WHERE v.id = q.cover), 0),
               (SELECT f.kind FROM versions v JOIN files f ON f.id = v.file_id WHERE v.id = q.cover),
               (SELECT v.size FROM versions v WHERE v.id = q.cover), q.cover_image,
               q.print_time, q.weight, q.estimated FROM (
               SELECT p.id, p.name, p.folder_name, p.created_at, p.updated_at, p.favorite,
                 (SELECT group_concat(DISTINCT f.kind) FROM files f
                    WHERE f.project_id = p.id AND f.deleted_at IS NULL) AS kinds,
                 (SELECT COUNT(*) FROM files f
                    WHERE f.project_id = p.id AND f.deleted_at IS NULL) AS file_count,
                 (SELECT MAX(v.number) FROM files f JOIN versions v ON v.id = f.head_version_id
                    WHERE f.project_id = p.id AND f.deleted_at IS NULL) AS version_count,
                 (SELECT f.head_version_id FROM files f
                    WHERE f.project_id = p.id AND f.deleted_at IS NULL
                    ORDER BY (f.id = p.cover_file_id) DESC,
                      EXISTS (SELECT 1 FROM thumbnails t WHERE t.version_id = f.head_version_id) DESC,
                      (f.kind = '3mf') DESC, f.file_name COLLATE NOCASE
                    LIMIT 1) AS cover,
                 p.cover_image, {time} AS print_time, {weight} AS weight,
                 {estimated} AS estimated
               FROM projects p {where_sql}
               ORDER BY {order} LIMIT ? OFFSET ?
             ) q LEFT JOIN thumbnails t ON t.version_id = q.cover"
        );
        args.push(Value::Integer(i64::from(limit)));
        args.push(Value::Integer(offset as i64));

        let thumbs = self.layout.thumbnails_dir();
        let covers = self.layout.covers_dir();
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map(rusqlite::params_from_iter(args.iter()), |r| {
            let kinds: Option<String> = r.get(6)?;
            let mut kinds: Vec<String> = kinds
                .map(|k| k.split(',').map(str::to_string).collect())
                .unwrap_or_default();
            kinds.sort();
            let thumb: Option<String> = r.get(10)?;
            let photo: Option<String> = r.get(14)?;
            Ok(ProjectSummary {
                id: r.get(0)?,
                name: r.get(1)?,
                folder_name: r.get(2)?,
                created_at: r.get(3)?,
                updated_at: r.get(4)?,
                favorite: r.get::<_, i64>(5)? != 0,
                kinds,
                file_count: r.get::<_, i64>(7)? as u32,
                version_count: r.get::<_, Option<i64>>(8)?.unwrap_or(0) as u32,
                cover_version_id: r.get(9)?,
                thumbnail_pending: photo.is_none() && r.get::<_, i64>(11)? != 0,
                thumbnail_path: photo
                    .map(|p| covers.join(p))
                    .or_else(|| thumb.map(|t| thumbs.join(t)))
                    .map(|p| p.to_string_lossy().into_owned()),
                cover_kind: r.get(12)?,
                cover_size: r.get::<_, Option<i64>>(13)?.map(|v| v as u64),
                print_time_s: r.get(15)?,
                weight_g: r.get(16)?,
                weight_estimated: r.get(17)?,
            })
        })?;
        let items = rows.collect::<Result<Vec<_>, _>>()?;
        let next = offset + items.len() as u64;
        Ok(Page {
            next_cursor: (next < total as u64).then(|| next.to_string()),
            total: total as u64,
            items,
        })
    }
}

/// Kurzinfo für das Tray-Menü „Zuletzt hinzugefügt“.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecentProject {
    pub id: String,
    pub name: String,
    pub created_at: String,
}

impl LibraryService {
    /// Die zuletzt angelegten Projekte, neueste zuerst.
    pub fn recent_projects(&self, limit: usize) -> Result<Vec<RecentProject>, LibraryError> {
        let conn = self.db.conn()?;
        let mut stmt = conn.prepare(
            "SELECT id, name, created_at FROM projects WHERE deleted_at IS NULL
             ORDER BY created_at DESC, name LIMIT ?1",
        )?;
        let rows = stmt.query_map([limit as i64], |r| {
            Ok(RecentProject {
                id: r.get(0)?,
                name: r.get(1)?,
                created_at: r.get(2)?,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::formats::threemf::tests::bambu_fixture;
    use crate::vcs::VersionSource;
    use chrono::NaiveDate;
    use std::fs;

    fn add(lib: &LibraryService, dir: &std::path::Path, name: &str, created: &str) -> String {
        let p = dir.join(name);
        if name.ends_with(".3mf") {
            bambu_fixture(&p);
        } else {
            fs::write(&p, format!("solid {name}\nendsolid\n")).unwrap();
        }
        let day = NaiveDate::from_ymd_opt(2026, 12, 10).unwrap();
        lib.create_project_from_loose(&p, day, created, VersionSource::Import, "x")
            .unwrap()
            .project_id
    }

    #[test]
    fn sorting_filters_paging_and_cover() {
        let dir = tempfile::tempdir().unwrap();
        let lib = LibraryService::open(dir.path()).unwrap();
        let a = add(&lib, dir.path(), "Anker.stl", "2026-10-01T10:00:00.000Z");
        let b = add(&lib, dir.path(), "Benchy.3mf", "2026-12-01T10:00:00.000Z");
        let c = add(&lib, dir.path(), "clip.stl", "2026-11-01T10:00:00.000Z");
        lib.db()
            .conn()
            .unwrap()
            .execute("UPDATE projects SET favorite = 1 WHERE id = ?1", [&c])
            .unwrap();

        let all = lib.list_projects(&ProjectQuery::default()).unwrap();
        assert_eq!(all.total, 3);
        assert_eq!(
            all.items.iter().map(|p| &p.id).collect::<Vec<_>>(),
            [&b, &c, &a]
        );
        assert_eq!(all.items[0].kinds, ["3mf"]);
        assert_eq!(all.items[0].version_count, 1);
        assert_eq!(all.items[0].file_count, 1);
        assert_eq!(all.items[0].cover_kind.as_deref(), Some("3mf"));
        assert!(all.items[0].cover_size.unwrap() > 0);
        assert!(
            all.items[0].thumbnail_path.is_none(),
            "noch nicht analysiert"
        );

        let by_name = lib
            .list_projects(&ProjectQuery {
                sort: ProjectSort::NameAsc,
                ..Default::default()
            })
            .unwrap();
        assert_eq!(
            by_name.items.iter().map(|p| &p.id).collect::<Vec<_>>(),
            [&a, &b, &c]
        );

        let fav = lib
            .list_projects(&ProjectQuery {
                favorites_only: true,
                ..Default::default()
            })
            .unwrap();
        assert_eq!(fav.items.len(), 1);
        assert!(fav.items[0].favorite);

        let stl = lib
            .list_projects(&ProjectQuery {
                kinds: vec!["stl".into(), "unsinn".into()],
                ..Default::default()
            })
            .unwrap();
        assert_eq!(stl.total, 2);

        let p1 = lib
            .list_projects(&ProjectQuery {
                limit: Some(2),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(p1.items.len(), 2);
        let p2 = lib
            .list_projects(&ProjectQuery {
                limit: Some(2),
                cursor: p1.next_cursor.clone(),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(p2.items.len(), 1);
        assert_eq!(p2.items[0].id, a);
        assert_eq!(p2.next_cursor, None);

        lib.analyze_pending(10).unwrap();
        let all = lib.list_projects(&ProjectQuery::default()).unwrap();
        let thumb = all.items[0].thumbnail_path.as_ref().expect("Vorschaubild");
        assert!(std::path::Path::new(thumb).is_file());
        // 3MF hat ein eingebettetes Bild; STL wartet auf das Rendern im Frontend …
        let pending = |all: &Page<ProjectSummary>| {
            all.items
                .iter()
                .filter(|p| p.thumbnail_pending)
                .map(|p| p.cover_kind.clone().unwrap_or_default())
                .collect::<Vec<_>>()
        };
        assert!(pending(&all).iter().all(|k| k == "stl"));
        assert!(!pending(&all).is_empty());
        // … bis es gespeichert oder als fehlgeschlagen gemeldet ist.
        for job in lib.thumbnail_jobs(10).unwrap() {
            lib.mark_thumbnail_failed(&job.version_id).unwrap();
        }
        let all = lib.list_projects(&ProjectQuery::default()).unwrap();
        assert!(pending(&all).is_empty());
    }
}

#[cfg(test)]
mod perf {
    use super::*;
    use std::time::Instant;

    /// 10.000 Projekte mit je 2 Dateien: eine volle Seite muss schnell kommen.
    #[test]
    fn listing_many_projects_is_fast() {
        let dir = tempfile::tempdir().unwrap();
        let lib = LibraryService::open(dir.path()).unwrap();
        {
            let conn = lib.db().conn().unwrap();
            let tx = conn.unchecked_transaction().unwrap();
            for i in 0..10_000 {
                let pid = format!("p{i}");
                let day = 1 + i % 28;
                tx.execute(
                    "INSERT INTO projects (id, name, folder_name, created_at, updated_at)
                     VALUES (?1, ?1, ?1, ?2, ?2)",
                    rusqlite::params![
                        pid,
                        format!("2026-{:02}-{day:02}T10:00:00.000Z", 1 + i % 12)
                    ],
                )
                .unwrap();
                for (j, kind) in ["3mf", "stl"].iter().enumerate() {
                    let fid = format!("{pid}f{j}");
                    let vid = format!("{fid}v");
                    tx.execute(
                        "INSERT INTO files (id, project_id, file_name, kind) VALUES (?1, ?2, ?3, ?4)",
                        rusqlite::params![fid, pid, format!("{fid}.{kind}"), kind],
                    )
                    .unwrap();
                    tx.execute(
                        "INSERT INTO versions (id, file_id, number, blob_hash, size, created_at, message, source)
                         VALUES (?1, ?2, 1, 'h', 1, '2026-01-01T00:00:00Z', 'x', 'import')",
                        rusqlite::params![vid, fid],
                    )
                    .unwrap();
                    tx.execute(
                        "UPDATE files SET head_version_id = ?1 WHERE id = ?2",
                        rusqlite::params![vid, fid],
                    )
                    .unwrap();
                    tx.execute(
                        "INSERT INTO meta (version_id, key, value) VALUES (?1, 'printer', ?2), (?1, 'filament_type', 'PLA'),
                           (?1, 'print_time_s', '6000'), (?1, 'weight_g', '31.5')",
                        rusqlite::params![vid, if i % 3 == 0 { "MK4" } else { "X1C" }],
                    )
                    .unwrap();
                }
                if i % 10 == 0 {
                    let tag = format!("tag{}", i % 50);
                    tx.execute(
                        "INSERT OR IGNORE INTO tags (id, name) VALUES (?1, ?1)",
                        [&tag],
                    )
                    .unwrap();
                    tx.execute(
                        "INSERT INTO project_tags (project_id, tag_id) VALUES (?1, ?2)",
                        [&pid, &tag],
                    )
                    .unwrap();
                }
                crate::db::queries::refresh_search_index(&tx, &pid).unwrap();
            }
            tx.commit().unwrap();
        }
        let start = Instant::now();
        let mut cursor = None;
        let mut n = 0;
        loop {
            let page = lib
                .list_projects(&ProjectQuery {
                    cursor,
                    limit: Some(500),
                    ..Default::default()
                })
                .unwrap();
            n += page.items.len();
            cursor = page.next_cursor;
            if cursor.is_none() {
                break;
            }
        }
        let elapsed = start.elapsed();
        eprintln!("10.000 Projekte in {elapsed:?}");
        assert_eq!(n, 10_000);
        assert!(elapsed.as_secs_f64() < 5.0, "zu langsam: {elapsed:?}");

        // Akzeptanz M8: Suche nach Teilname, Datumsbereich, Tag, Dateityp < 100 ms (Release)
        let cases = [
            (
                "Teilname",
                ProjectQuery {
                    text: "p12".into(),
                    ..Default::default()
                },
            ),
            (
                "Datumsbereich",
                ProjectQuery {
                    from: Some("2026-03-01T00:00:00.000Z".into()),
                    to: Some("2026-04-01T00:00:00.000Z".into()),
                    ..Default::default()
                },
            ),
            (
                "Tag",
                ProjectQuery {
                    tags: vec!["tag10".into()],
                    ..Default::default()
                },
            ),
            (
                "Dateityp + Drucker",
                ProjectQuery {
                    kinds: vec!["stl".into()],
                    printers: vec!["MK4".into()],
                    ..Default::default()
                },
            ),
            (
                "alle, nach Gewicht",
                ProjectQuery {
                    sort: ProjectSort::WeightDesc,
                    ..Default::default()
                },
            ),
            (
                "alles kombiniert, nach Druckzeit",
                ProjectQuery {
                    text: "p1".into(),
                    kinds: vec!["3mf".into()],
                    filaments: vec!["PLA".into()],
                    sort: ProjectSort::PrintTimeDesc,
                    ..Default::default()
                },
            ),
        ];
        for (name, q) in cases {
            let q = ProjectQuery {
                limit: Some(500),
                ..q
            };
            let start = Instant::now();
            let page = lib.list_projects(&q).unwrap();
            let ms = start.elapsed().as_secs_f64() * 1000.0;
            eprintln!("Suche {name}: {} Treffer in {ms:.1} ms", page.total);
            assert!(page.total > 0, "{name}: keine Treffer");
            if !cfg!(debug_assertions) {
                assert!(ms < 100.0, "{name}: {ms:.1} ms");
            }
        }
    }
}
