//! Duplikate finden: Dateien, deren aktuelle Version (HEAD) denselben Inhalt
//! hat. Der Inhalt liegt dank Deduplizierung im Object-Store ohnehin nur
//! einmal – doppelt sind die Arbeitskopien in den Projektordnern.

use std::collections::BTreeMap;

use serde::Serialize;

use super::{LibraryError, LibraryService};
use crate::formats::FileKind;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DuplicateFile {
    pub project_id: String,
    pub project_name: String,
    pub file_id: String,
    pub file_name: String,
    pub version_id: String,
    pub kind: FileKind,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DuplicateGroup {
    pub hash: String,
    pub size: u64,
    /// Belegter Platz der überzähligen Arbeitskopien: `size × (Anzahl − 1)`
    pub redundant_bytes: u64,
    pub files: Vec<DuplicateFile>,
}

impl LibraryService {
    /// Gruppen gleichen Inhalts (mindestens zwei Dateien), größte zuerst.
    pub fn find_duplicates(&self) -> Result<Vec<DuplicateGroup>, LibraryError> {
        let conn = self.db.conn()?;
        let mut stmt = conn.prepare(
            "SELECT v.blob_hash, v.size, p.id, p.name, f.id, f.file_name, v.id, f.kind,
                    p.updated_at
             FROM files f
             JOIN versions v ON v.id = f.head_version_id
             JOIN projects p ON p.id = f.project_id
             WHERE f.deleted_at IS NULL AND p.deleted_at IS NULL
               AND v.blob_hash IN (
                 SELECT v2.blob_hash FROM files f2
                 JOIN versions v2 ON v2.id = f2.head_version_id
                 JOIN projects p2 ON p2.id = f2.project_id
                 WHERE f2.deleted_at IS NULL AND p2.deleted_at IS NULL
                 GROUP BY v2.blob_hash HAVING COUNT(*) > 1)
             ORDER BY p.updated_at DESC, f.file_name COLLATE NOCASE",
        )?;
        let rows = stmt.query_map([], |r| {
            let kind: String = r.get(7)?;
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, i64>(1)?,
                DuplicateFile {
                    project_id: r.get(2)?,
                    project_name: r.get(3)?,
                    file_id: r.get(4)?,
                    file_name: r.get(5)?,
                    version_id: r.get(6)?,
                    kind: FileKind::parse(&kind).unwrap_or(FileKind::Stl),
                    updated_at: r.get(8)?,
                },
            ))
        })?;

        let mut groups: BTreeMap<String, DuplicateGroup> = BTreeMap::new();
        for row in rows {
            let (hash, size, file) = row?;
            let size = size.max(0) as u64;
            groups
                .entry(hash.clone())
                .or_insert_with(|| DuplicateGroup {
                    hash,
                    size,
                    redundant_bytes: 0,
                    files: Vec::new(),
                })
                .files
                .push(file);
        }
        let mut out: Vec<DuplicateGroup> = groups
            .into_values()
            .map(|mut g| {
                g.redundant_bytes = g.size * (g.files.len() as u64 - 1);
                g
            })
            .collect();
        out.sort_by(|a, b| {
            b.redundant_bytes
                .cmp(&a.redundant_bytes)
                .then_with(|| a.files[0].file_name.cmp(&b.files[0].file_name))
        });
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use chrono::NaiveDate;

    use super::*;
    use crate::vcs::VersionSource;

    fn day() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 10).unwrap()
    }

    fn add(lib: &LibraryService, root: &std::path::Path, name: &str, content: &[u8]) -> String {
        let src = root.join(name);
        fs::write(&src, content).unwrap();
        lib.create_project_from_loose(
            &src,
            day(),
            "2026-12-10T10:00:00.000Z",
            VersionSource::Import,
            "Importiert",
        )
        .unwrap()
        .file_id
    }

    #[test]
    fn groups_files_with_same_head_content() {
        let dir = tempfile::tempdir().unwrap();
        let lib = LibraryService::open(dir.path()).unwrap();
        add(&lib, dir.path(), "a.stl", b"same");
        add(&lib, dir.path(), "b.stl", b"same");
        add(&lib, dir.path(), "c.stl", b"same");
        add(&lib, dir.path(), "big1.3mf", &[7u8; 100]);
        add(&lib, dir.path(), "big2.3mf", &[7u8; 100]);
        add(&lib, dir.path(), "single.stl", b"unique");

        let groups = lib.find_duplicates().unwrap();
        assert_eq!(groups.len(), 2);
        // größte Verschwendung zuerst
        assert_eq!(groups[0].size, 100);
        assert_eq!(groups[0].redundant_bytes, 100);
        assert_eq!(groups[0].files.len(), 2);
        assert_eq!(groups[1].files.len(), 3);
        assert_eq!(groups[1].redundant_bytes, 8);
        assert!(groups
            .iter()
            .all(|g| g.files.iter().all(|f| f.file_name != "single.stl")));
    }

    #[test]
    fn only_current_versions_count() {
        let dir = tempfile::tempdir().unwrap();
        let lib = LibraryService::open(dir.path()).unwrap();
        add(&lib, dir.path(), "a.stl", b"v1");
        let b = add(&lib, dir.path(), "b.stl", b"v1");
        assert_eq!(lib.find_duplicates().unwrap().len(), 1);

        // b ändert sich → nur noch alte Version gleich, kein Duplikat mehr
        let (path, _) = lib.file_target(&b).unwrap();
        fs::write(&path, b"v2").unwrap();
        lib.sync_working_copy(&b, VersionSource::Watch, "x")
            .unwrap();
        assert!(lib.find_duplicates().unwrap().is_empty());
    }
}
