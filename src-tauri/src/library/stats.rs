//! Statistik: Filament, Druckzeit und Anzahl je Monat, Filamenttyp und Drucker.
//!
//! Grundlage sind die Angaben des Slicers in den aktuellen Versionen; jede
//! Datei zählt einmal. Wie oft etwas gedruckt wurde, weiß Prints nicht. Liegt
//! G-Code neben einer 3MF mit Gewichtsangabe, zählt nur die 3MF.

use serde::Serialize;

use super::{LibraryError, LibraryService};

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
        let mut stmt = conn.prepare(
            "SELECT strftime('%Y-%m', p.created_at, 'localtime') AS month,
                    COALESCE(fil.value, '') AS filament, COALESCE(prn.value, '') AS printer,
                    COUNT(*), TOTAL(CAST(w.value AS REAL)), TOTAL(CAST(t.value AS REAL))
             FROM files f
             JOIN projects p ON p.id = f.project_id
             LEFT JOIN meta w ON w.version_id = f.head_version_id AND w.key = 'weight_g'
             LEFT JOIN meta t ON t.version_id = f.head_version_id AND t.key = 'print_time_s'
             LEFT JOIN meta fil ON fil.version_id = f.head_version_id AND fil.key = 'filament_type'
             LEFT JOIN meta prn ON prn.version_id = f.head_version_id AND prn.key = 'printer'
             WHERE f.deleted_at IS NULL AND p.deleted_at IS NULL
               AND (w.value IS NOT NULL OR t.value IS NOT NULL)
               AND (f.kind <> 'gcode' OR NOT EXISTS (
                 SELECT 1 FROM files f2
                 JOIN meta m2 ON m2.version_id = f2.head_version_id AND m2.key = 'weight_g'
                 WHERE f2.project_id = f.project_id AND f2.kind = '3mf' AND f2.deleted_at IS NULL))
             GROUP BY month, filament, printer ORDER BY month",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(StatRow {
                month: r.get::<_, Option<String>>(0)?.unwrap_or_default(),
                filament: r.get(1)?,
                printer: r.get(2)?,
                files: r.get(3)?,
                weight_g: r.get(4)?,
                print_time_s: r.get(5)?,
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
    use std::fs;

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

        for p in lib.list_projects(&Default::default()).unwrap().items {
            lib.delete_project(&p.id, DeleteMode::MoveToTrash).unwrap();
        }
        assert_eq!(lib.statistics().unwrap(), Statistics::default());
    }
}
