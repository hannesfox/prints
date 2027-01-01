//! Favorit, Tags, Notizen eines Projekts (+ Suchindex aktuell halten).
//! Diese Angaben ändern `updated_at` bewusst nicht – „Zuletzt geändert“
//! bezieht sich auf die Dateien.

use rusqlite::{params, OptionalExtension};

use super::{LibraryError, LibraryService};
use crate::db::queries;
use crate::search::{self, FacetValue, Facets};

/// Längste erlaubte Tag-Bezeichnung.
pub const MAX_TAG_LEN: usize = 40;
/// Längste erlaubte Notiz (Zeichen).
pub const MAX_NOTES_LEN: usize = 20_000;

/// Säubert Tags: `#` vorne weg, trimmen, Leerraum zusammenfassen, kürzen,
/// Duplikate (ohne Groß-/Kleinschreibung) entfernen. Reihenfolge bleibt.
pub fn normalize_tags(tags: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for raw in tags {
        let t = raw
            .trim()
            .trim_start_matches('#')
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        let t: String = t.chars().take(MAX_TAG_LEN).collect();
        if !t.is_empty() && !out.iter().any(|o| o.to_lowercase() == t.to_lowercase()) {
            out.push(t);
        }
    }
    out
}

impl LibraryService {
    fn ensure_project(&self, conn: &rusqlite::Connection, id: &str) -> Result<(), LibraryError> {
        conn.query_row(
            "SELECT 1 FROM projects WHERE id = ?1 AND deleted_at IS NULL",
            [id],
            |_| Ok(()),
        )
        .optional()?
        .ok_or_else(|| LibraryError::ProjectNotFound(id.to_string()))
    }

    pub fn set_favorite(&self, id: &str, favorite: bool) -> Result<(), LibraryError> {
        let conn = self.db.conn()?;
        self.ensure_project(&conn, id)?;
        conn.execute(
            "UPDATE projects SET favorite = ?1 WHERE id = ?2",
            params![favorite as i64, id],
        )?;
        Ok(())
    }

    pub fn set_notes(&self, id: &str, notes: &str) -> Result<(), LibraryError> {
        let notes: String = notes.chars().take(MAX_NOTES_LEN).collect();
        let conn = self.db.conn()?;
        self.ensure_project(&conn, id)?;
        let tx = conn.unchecked_transaction()?;
        tx.execute(
            "UPDATE projects SET notes = ?1 WHERE id = ?2",
            params![notes, id],
        )?;
        queries::refresh_search_index(&tx, id)?;
        tx.commit()?;
        Ok(())
    }

    /// Ersetzt die Tags eines Projekts; liefert die gespeicherten Tags.
    pub fn set_tags(&self, id: &str, tags: &[String]) -> Result<Vec<String>, LibraryError> {
        let tags = normalize_tags(tags);
        let conn = self.db.conn()?;
        self.ensure_project(&conn, id)?;
        let tx = conn.unchecked_transaction()?;
        tx.execute("DELETE FROM project_tags WHERE project_id = ?1", [id])?;
        let mut stored = Vec::with_capacity(tags.len());
        for tag in &tags {
            // Vorhandene Schreibweise wiederverwenden (Tags sind NOCASE-eindeutig)
            let existing: Option<(String, String)> = tx
                .query_row(
                    "SELECT id, name FROM tags WHERE name = ?1 COLLATE NOCASE",
                    [tag],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()?;
            let (tag_id, name) = match existing {
                Some(e) => e,
                None => {
                    let tag_id = uuid::Uuid::new_v4().to_string();
                    tx.execute(
                        "INSERT INTO tags (id, name) VALUES (?1, ?2)",
                        params![tag_id, tag],
                    )?;
                    (tag_id, tag.clone())
                }
            };
            tx.execute(
                "INSERT OR IGNORE INTO project_tags (project_id, tag_id) VALUES (?1, ?2)",
                params![id, tag_id],
            )?;
            stored.push(name);
        }
        // Nicht mehr verwendete Tags aufräumen
        tx.execute(
            "DELETE FROM tags WHERE id NOT IN (SELECT tag_id FROM project_tags)",
            [],
        )?;
        queries::refresh_search_index(&tx, id)?;
        tx.commit()?;
        Ok(stored)
    }

    pub fn list_tags(&self) -> Result<Vec<FacetValue>, LibraryError> {
        Ok(self.facets()?.tags)
    }

    pub fn facets(&self) -> Result<Facets, LibraryError> {
        Ok(search::facets(&*self.db.conn()?)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::projects::{DateField, ProjectQuery, ProjectSort};
    use crate::vcs::VersionSource;
    use chrono::NaiveDate;
    use std::fs;

    #[test]
    fn tags_are_normalized() {
        let raw = ["#Deko", " deko ", "Ersatz   teil", "", &"x".repeat(60)].map(String::from);
        let t = normalize_tags(&raw);
        assert_eq!(t[..2], ["Deko".to_string(), "Ersatz teil".to_string()]);
        assert_eq!(t[2].chars().count(), MAX_TAG_LEN);
        assert_eq!(t.len(), 3);
    }

    struct Lib {
        _dir: tempfile::TempDir,
        lib: LibraryService,
    }

    fn setup() -> (Lib, Vec<String>) {
        let dir = tempfile::tempdir().unwrap();
        let lib = LibraryService::open(dir.path()).unwrap();
        let day = NaiveDate::from_ymd_opt(2026, 12, 10).unwrap();
        let mut ids = Vec::new();
        for (name, created) in [
            ("Benchy.stl", "2026-01-15T10:00:00.000Z"),
            ("Halterung Kamera.stl", "2026-06-01T10:00:00.000Z"),
            ("Überhangtest.stl", "2026-12-01T10:00:00.000Z"),
        ] {
            let p = dir.path().join(name);
            fs::write(&p, format!("solid {name}\nendsolid\n")).unwrap();
            ids.push(
                lib.create_project_from_loose(&p, day, created, VersionSource::Import, "x")
                    .unwrap()
                    .project_id,
            );
        }
        (Lib { _dir: dir, lib }, ids)
    }

    fn ids(lib: &LibraryService, q: ProjectQuery) -> Vec<String> {
        lib.list_projects(&q)
            .unwrap()
            .items
            .into_iter()
            .map(|p| p.id)
            .collect()
    }

    #[test]
    fn favorite_notes_tags_and_search() {
        let (l, p) = setup();
        let lib = &l.lib;
        lib.set_favorite(&p[0], true).unwrap();
        lib.set_notes(&p[1], "Für die Sony α7 – Schraube M4")
            .unwrap();
        assert_eq!(
            lib.set_tags(&p[0], &["deko".into(), "#Boot".into()])
                .unwrap(),
            ["deko", "Boot"]
        );
        // gleiche Schreibweise wird wiederverwendet
        assert_eq!(lib.set_tags(&p[2], &["DEKO".into()]).unwrap(), ["deko"]);
        assert!(matches!(
            lib.set_favorite("weg", true),
            Err(LibraryError::ProjectNotFound(_))
        ));

        let d = lib.get_project(&p[0]).unwrap();
        assert!(d.favorite);
        assert_eq!(d.tags, ["Boot", "deko"]);

        let q = |text: &str| ProjectQuery {
            text: text.into(),
            ..Default::default()
        };
        assert_eq!(ids(lib, q("benc")), [p[0].clone()], "Präfix");
        assert_eq!(ids(lib, q("schraube")), [p[1].clone()], "Notizen");
        assert_eq!(ids(lib, q("uberhang")), [p[2].clone()], "ohne Umlaut");
        assert_eq!(ids(lib, q("kam halt")), [p[1].clone()], "alle Begriffe");
        assert_eq!(ids(lib, q("boot")), [p[0].clone()], "Tags im Index");
        assert!(ids(lib, q("nichtda")).is_empty());

        let tagged = ProjectQuery {
            tags: vec!["Deko".into()],
            ..Default::default()
        };
        assert_eq!(ids(lib, tagged), [p[2].clone(), p[0].clone()]);
        let both = ProjectQuery {
            tags: vec!["deko".into(), "boot".into()],
            ..Default::default()
        };
        assert_eq!(ids(lib, both), [p[0].clone()]);

        let range = ProjectQuery {
            from: Some("2026-05-01T00:00:00.000Z".into()),
            to: Some("2026-12-01T10:00:00.000Z".into()),
            ..Default::default()
        };
        assert_eq!(ids(lib, range), [p[1].clone()], "to ist exklusiv");
        let updated = ProjectQuery {
            date_field: DateField::Updated,
            from: Some("2026-12-01T00:00:00.000Z".into()),
            ..Default::default()
        };
        assert_eq!(ids(lib, updated), [p[2].clone()]);

        // Tags entfernen räumt ungenutzte Tags auf
        lib.set_tags(&p[0], &[]).unwrap();
        let tags = lib.list_tags().unwrap();
        assert_eq!(
            tags,
            [FacetValue {
                value: "deko".into(),
                count: 1
            }]
        );
        assert!(ids(
            lib,
            ProjectQuery {
                text: "boot".into(),
                ..Default::default()
            }
        )
        .is_empty());
    }

    #[test]
    fn meta_filters_sorting_and_facets() {
        let (l, p) = setup();
        let lib = &l.lib;
        {
            let conn = lib.db().conn().unwrap();
            let meta = [
                (&p[0], "printer", "Bambu Lab X1 Carbon"),
                (&p[0], "filament_type", "PETG, PLA"),
                (&p[0], "print_time_s", "600"),
                (&p[1], "printer", "MK4"),
                (&p[1], "filament_type", "PLA"),
                (&p[1], "print_time_s", "9000"),
                (&p[1], "slicer", "PrusaSlicer"),
            ];
            for (pid, k, v) in meta {
                conn.execute(
                    "INSERT INTO meta (version_id, key, value)
                     SELECT head_version_id, ?2, ?3 FROM files WHERE project_id = ?1",
                    params![pid, k, v],
                )
                .unwrap();
            }
        }
        let f = |printers: &[&str], filaments: &[&str]| ProjectQuery {
            printers: printers.iter().map(|s| s.to_string()).collect(),
            filaments: filaments.iter().map(|s| s.to_string()).collect(),
            ..Default::default()
        };
        assert_eq!(ids(lib, f(&["MK4"], &[])), [p[1].clone()]);
        assert_eq!(ids(lib, f(&[], &["PETG"])), [p[0].clone()]);
        assert_eq!(ids(lib, f(&[], &["PLA"])).len(), 2);
        assert!(
            ids(lib, f(&[], &["PL"])).is_empty(),
            "kein Teilwort-Treffer"
        );
        assert_eq!(ids(lib, f(&["MK4"], &["PETG"])).len(), 0);

        let by_time = ProjectQuery {
            sort: ProjectSort::PrintTimeDesc,
            ..Default::default()
        };
        assert_eq!(
            ids(lib, by_time),
            [p[1].clone(), p[0].clone(), p[2].clone()]
        );

        let facets = lib.facets().unwrap();
        let vals = |v: &[FacetValue]| {
            v.iter()
                .map(|x| (x.value.clone(), x.count))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            vals(&facets.filaments),
            [("PLA".into(), 2), ("PETG".into(), 1)]
        );
        assert_eq!(
            vals(&facets.printers),
            [("Bambu Lab X1 Carbon".into(), 1), ("MK4".into(), 1)]
        );
        assert_eq!(vals(&facets.slicers), [("PrusaSlicer".into(), 1)]);
    }
}
