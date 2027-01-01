//! Statistik: Filament, Druckzeit und Anzahl je Monat, Filamenttyp und Drucker.
//!
//! Grundlage sind die Angaben des Slicers in den aktuellen Versionen; jede
//! Datei zählt einmal. Wie oft etwas gedruckt wurde, weiß Prints nicht. Liegt
//! G-Code neben einer 3MF mit Gewichtsangabe, zählt nur die 3MF.

use serde::Serialize;

use super::{LibraryError, LibraryService};

/// Zählt die Datei `f` mit? G-Code neben einer 3MF mit Gewicht ist derselbe Druck.
const COUNTED: &str = "f.deleted_at IS NULL AND (f.kind <> 'gcode' OR NOT EXISTS (
     SELECT 1 FROM files f2
     JOIN meta m2 ON m2.version_id = f2.head_version_id AND m2.key = 'weight_g'
     WHERE f2.project_id = f.project_id AND f2.kind = '3mf' AND f2.deleted_at IS NULL))";

/// Das geschätzte Gewicht `e` zählt nicht, wenn G-Code im Projekt das genaue liefert.
const ESTIMATE_COUNTS: &str = "NOT EXISTS (
     SELECT 1 FROM files f3
     JOIN meta m3 ON m3.version_id = f3.head_version_id AND m3.key = 'weight_g'
     WHERE f3.project_id = f.project_id AND f3.kind = 'gcode' AND f3.deleted_at IS NULL)";

/// SQL: Druckzeit über die Dateien des Projekts `p`, `NULL` ohne Angabe.
pub(super) fn project_time() -> String {
    format!(
        "(SELECT SUM(CAST(m.value AS REAL)) FROM files f
           JOIN meta m ON m.version_id = f.head_version_id AND m.key = 'print_time_s'
           WHERE f.project_id = p.id AND {COUNTED})"
    )
}

/// SQL: Gewicht des Projekts `p`, genau oder geschätzt (`select` rechnet mit `w` und `e`).
fn project_weight_query(select: &str) -> String {
    format!(
        "(SELECT {select} FROM files f
           LEFT JOIN meta w ON w.version_id = f.head_version_id AND w.key = 'weight_g'
           LEFT JOIN meta e ON e.version_id = f.head_version_id AND e.key = 'weight_est_g'
             AND w.value IS NULL AND {ESTIMATE_COUNTS}
           WHERE f.project_id = p.id AND {COUNTED})"
    )
}

pub(super) fn project_weight() -> String {
    project_weight_query("SUM(CAST(COALESCE(w.value, e.value) AS REAL))")
}

/// SQL: 1, wenn mindestens ein Teil des Gewichts geschätzt ist.
pub(super) fn project_weight_estimated() -> String {
    project_weight_query("COUNT(e.value) > 0")
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StatRow {
    /// `JJJJ-MM` (lokale Zeit, Erstellung des Projekts)
    pub month: String,
    /// „PLA“, „PETG, PLA“ oder leer
    pub filament: String,
    pub printer: String,
    pub files: u32,
    pub weight_g: f64,
    pub print_time_s: f64,
    /// Gewicht ganz oder teilweise geschätzt
    pub estimated: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Statistics {
    pub projects: u32,
    pub files: u32,
    pub versions: u32,
    /// Nur Dateien mit Gewichts- oder Zeitangabe
    pub rows: Vec<StatRow>,
}

impl LibraryService {
    pub fn statistics(&self) -> Result<Statistics, LibraryError> {
        let conn = self.db.conn()?;
        let (projects, files, versions) = conn.query_row(
            "SELECT (SELECT COUNT(*) FROM projects WHERE deleted_at IS NULL),
                    (SELECT COUNT(*) FROM files f JOIN projects p ON p.id = f.project_id
                      WHERE f.deleted_at IS NULL AND p.deleted_at IS NULL),
                    (SELECT COUNT(*) FROM versions v JOIN files f ON f.id = v.file_id
                      JOIN projects p ON p.id = f.project_id
                      WHERE f.deleted_at IS NULL AND p.deleted_at IS NULL)",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )?;
        let mut stmt = conn.prepare(&format!(
            "SELECT strftime('%Y-%m', p.created_at, 'localtime') AS month,
                    COALESCE(fil.value, '') AS filament, COALESCE(prn.value, '') AS printer,
                    COUNT(*), TOTAL(CAST(COALESCE(w.value, e.value) AS REAL)),
                    TOTAL(CAST(t.value AS REAL)), COUNT(e.value) > 0
             FROM files f
             JOIN projects p ON p.id = f.project_id
             LEFT JOIN meta w ON w.version_id = f.head_version_id AND w.key = 'weight_g'
             LEFT JOIN meta e ON e.version_id = f.head_version_id AND e.key = 'weight_est_g'
               AND w.value IS NULL AND {ESTIMATE_COUNTS}
             LEFT JOIN meta t ON t.version_id = f.head_version_id AND t.key = 'print_time_s'
             LEFT JOIN meta fil ON fil.version_id = f.head_version_id AND fil.key = 'filament_type'
             LEFT JOIN meta prn ON prn.version_id = f.head_version_id AND prn.key = 'printer'
             WHERE p.deleted_at IS NULL AND {COUNTED}
               AND COALESCE(w.value, e.value, t.value) IS NOT NULL
             GROUP BY month, filament, printer ORDER BY month"
        ))?;
        let rows = stmt.query_map([], |r| {
            Ok(StatRow {
                month: r.get::<_, Option<String>>(0)?.unwrap_or_default(),
                filament: r.get(1)?,
                printer: r.get(2)?,
                files: r.get(3)?,
                weight_g: r.get(4)?,
                print_time_s: r.get(5)?,
                estimated: r.get(6)?,
            })
        })?;
        Ok(Statistics {
            projects,
            files,
            versions,
            rows: rows.collect::<Result<_, _>>()?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::formats::threemf::tests::bambu_fixture;
    use crate::library::importer::run_import;
    use crate::library::manage::DeleteMode;
    use crate::library::projects::{ProjectQuery, ProjectSort};
    use std::fs;

    #[test]
    fn estimated_weight_counts_until_gcode_has_the_exact_one() {
        let dir = tempfile::tempdir().unwrap();
        let lib = LibraryService::open(dir.path()).unwrap();
        fs::create_dir(dir.path().join("Teil")).unwrap();
        bambu_fixture(&dir.path().join("Teil/a.3mf"));
        run_import(&lib, Default::default(), &mut |_| {}).unwrap();
        while !lib.analyze_pending(16).unwrap().is_empty() {}
        // 3MF ohne Angabe des Slicers, nur geschätzt
        let conn = lib.db().conn().unwrap();
        conn.execute("DELETE FROM meta WHERE key = 'print_time_s'", [])
            .unwrap();
        conn.execute(
            "UPDATE meta SET key = 'weight_est_g', value = '12' WHERE key = 'weight_g'",
            [],
        )
        .unwrap();
        drop(conn);
        let project = || lib.list_projects(&Default::default()).unwrap().items[0].clone();
        assert_eq!(
            (project().weight_g, project().weight_estimated),
            (Some(12.0), true)
        );
        let s = lib.statistics().unwrap();
        assert_eq!((s.rows[0].weight_g, s.rows[0].estimated), (12.0, true));

        fs::write(
            dir.path().join("Teil/a.gcode"),
            "; filament used [g] = 10\n; estimated printing time (normal mode) = 1h 0m 0s\n",
        )
        .unwrap();
        run_import(&lib, Default::default(), &mut |_| {}).unwrap();
        while !lib.analyze_pending(16).unwrap().is_empty() {}
        assert_eq!(
            (project().weight_g, project().weight_estimated),
            (Some(10.0), false)
        );
        assert_eq!(project().print_time_s, Some(3600.0));
        let s = lib.statistics().unwrap();
        assert_eq!(s.rows.iter().map(|r| r.weight_g).sum::<f64>(), 10.0);
    }

    #[test]
    fn counts_each_file_once_and_skips_gcode_next_to_3mf() {
        let dir = tempfile::tempdir().unwrap();
        let lib = LibraryService::open(dir.path()).unwrap();
        let gcode =
            "; filament used [g] = 10\n; estimated printing time (normal mode) = 1h 0m 0s\n\
                     ; filament_type = PETG\n; printer_model = MK4\n";
        fs::create_dir(dir.path().join("Beides")).unwrap();
        bambu_fixture(&dir.path().join("Beides/a.3mf"));
        fs::write(dir.path().join("Beides/a.gcode"), gcode).unwrap();
        fs::write(dir.path().join("Solo.gcode"), format!("{gcode}; solo\n")).unwrap();
        fs::write(dir.path().join("Ohne.stl"), "solid\nendsolid\n").unwrap();
        run_import(&lib, Default::default(), &mut |_| {}).unwrap();
        while !lib.analyze_pending(16).unwrap().is_empty() {}

        let s = lib.statistics().unwrap();
        assert_eq!((s.projects, s.files, s.versions), (3, 4, 4));
        assert_eq!(s.rows.iter().map(|r| r.files).sum::<u32>(), 2);
        let petg = s.rows.iter().find(|r| r.filament == "PETG").unwrap();
        assert_eq!((petg.weight_g, petg.print_time_s), (10.0, 3600.0));
        assert_eq!(petg.printer, "MK4");

        // Raster: Summe je Projekt, sortiert nach Gewicht, ohne Angabe ans Ende.
        let by_weight = ProjectQuery {
            sort: ProjectSort::WeightDesc,
            ..Default::default()
        };
        let items = lib.list_projects(&by_weight).unwrap().items;
        let find = |n: &str| items.iter().find(|p| p.name == n).unwrap();
        assert_eq!(find("Solo").weight_g, Some(10.0));
        assert_eq!(find("Solo").print_time_s, Some(3600.0));
        let threemf = s.rows.iter().find(|r| r.filament != "PETG").unwrap();
        assert_eq!(find("Beides").weight_g, Some(threemf.weight_g));
        assert_eq!(find("Ohne").weight_g, None);
        assert_eq!(items[2].name, "Ohne");
        assert!(items[0].weight_g >= items[1].weight_g);

        for p in items {
            lib.delete_project(&p.id, DeleteMode::MoveToTrash).unwrap();
        }
        assert_eq!(lib.statistics().unwrap(), Statistics::default());
    }
}
