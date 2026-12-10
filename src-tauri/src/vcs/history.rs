//! Lesen des Verlaufs, Labels und Metadaten-Vergleich.

use std::collections::BTreeMap;

use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::Serialize;

use super::{VcsError, VersionInfo, VersionSource};

const SELECT_VERSION: &str = "
SELECT v.id, v.file_id, v.number, v.parent_id, v.blob_hash, v.size, v.created_at,
       v.message, v.source, v.restored_from, r.number, v.label,
       COALESCE(f.head_version_id = v.id, 0)
FROM versions v
JOIN files f ON f.id = v.file_id
LEFT JOIN versions r ON r.id = v.restored_from";

fn map_version(row: &Row<'_>) -> rusqlite::Result<VersionInfo> {
    let source: String = row.get(8)?;
    let size: i64 = row.get(5)?;
    Ok(VersionInfo {
        id: row.get(0)?,
        file_id: row.get(1)?,
        number: row.get(2)?,
        parent_id: row.get(3)?,
        blob_hash: row.get(4)?,
        size: u64::try_from(size).unwrap_or(0),
        created_at: row.get(6)?,
        message: row.get(7)?,
        source: VersionSource::parse(&source).unwrap_or(VersionSource::Manual),
        restored_from: row.get(9)?,
        restored_from_number: row.get(10)?,
        label: row.get(11)?,
        is_head: row.get(12)?,
    })
}

pub fn get_version(conn: &Connection, version_id: &str) -> Result<VersionInfo, VcsError> {
    conn.query_row(
        &format!("{SELECT_VERSION} WHERE v.id = ?1"),
        [version_id],
        map_version,
    )
    .optional()?
    .ok_or_else(|| VcsError::VersionNotFound(version_id.to_string()))
}

/// HEAD-Version einer Datei (None, wenn die Datei noch keine Version hat).
pub fn head_version(conn: &Connection, file_id: &str) -> Result<Option<VersionInfo>, VcsError> {
    let head: Option<Option<String>> = conn
        .query_row(
            "SELECT head_version_id FROM files WHERE id = ?1",
            [file_id],
            |r| r.get(0),
        )
        .optional()?;
    match head {
        None => Err(VcsError::FileNotFound(file_id.to_string())),
        Some(None) => Ok(None),
        Some(Some(id)) => get_version(conn, &id).map(Some),
    }
}

/// Alle Versionen einer Datei, neueste zuerst.
pub fn list_versions(conn: &Connection, file_id: &str) -> Result<Vec<VersionInfo>, VcsError> {
    let mut stmt = conn.prepare(&format!(
        "{SELECT_VERSION} WHERE v.file_id = ?1 ORDER BY v.number DESC"
    ))?;
    let rows = stmt.query_map([file_id], map_version)?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Label setzen (leer/None entfernt es).
pub fn set_label(conn: &Connection, version_id: &str, label: Option<&str>) -> Result<(), VcsError> {
    let label = label.map(str::trim).filter(|l| !l.is_empty());
    let n = conn.execute(
        "UPDATE versions SET label = ?1 WHERE id = ?2",
        params![label, version_id],
    )?;
    if n == 0 {
        return Err(VcsError::VersionNotFound(version_id.to_string()));
    }
    Ok(())
}

pub fn load_meta(
    conn: &Connection,
    version_id: &str,
) -> Result<BTreeMap<String, String>, VcsError> {
    let mut stmt = conn.prepare("SELECT key, value FROM meta WHERE version_id = ?1")?;
    let rows = stmt.query_map([version_id], |r| Ok((r.get(0)?, r.get(1)?)))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MetaDiffEntry {
    pub key: String,
    pub a: Option<String>,
    pub b: Option<String>,
    pub changed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MetaDiff {
    pub a: VersionInfo,
    pub b: VersionInfo,
    pub same_content: bool,
    pub entries: Vec<MetaDiffEntry>,
}

/// Vergleicht die Metadaten zweier Versionen (Druckzeit, Filament, Gewicht, …).
pub fn compare_versions(conn: &Connection, a: &str, b: &str) -> Result<MetaDiff, VcsError> {
    let va = get_version(conn, a)?;
    let vb = get_version(conn, b)?;
    let ma = load_meta(conn, a)?;
    let mb = load_meta(conn, b)?;
    let mut keys: Vec<&String> = ma.keys().chain(mb.keys()).collect();
    keys.sort();
    keys.dedup();
    let entries = keys
        .into_iter()
        .map(|k| {
            let (x, y) = (ma.get(k).cloned(), mb.get(k).cloned());
            MetaDiffEntry {
                key: k.clone(),
                changed: x != y,
                a: x,
                b: y,
            }
        })
        .collect();
    Ok(MetaDiff {
        same_content: va.blob_hash == vb.blob_hash,
        a: va,
        b: vb,
        entries,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vcs::test_util::Fixture;

    #[test]
    fn labels_are_trimmed_and_removable() {
        let fx = Fixture::new();
        let (_, v1) = fx.add("Benchy.3mf", b"v1");
        let conn = fx.db.conn().unwrap();
        set_label(&conn, &v1.id, Some("  funktioniert gut ")).unwrap();
        assert_eq!(
            get_version(&conn, &v1.id).unwrap().label.as_deref(),
            Some("funktioniert gut")
        );
        set_label(&conn, &v1.id, Some("   ")).unwrap();
        assert_eq!(get_version(&conn, &v1.id).unwrap().label, None);
        assert!(matches!(
            set_label(&conn, "gibt-es-nicht", None),
            Err(VcsError::VersionNotFound(_))
        ));
    }

    #[test]
    fn compare_lists_changed_meta() {
        let fx = Fixture::new();
        let (file_id, v1) = fx.add("Benchy.3mf", b"v1");
        let v2 = fx.change(&file_id, "Benchy.3mf", b"v2");
        let conn = fx.db.conn().unwrap();
        for (v, time, weight) in [(&v1.id, "100", "14"), (&v2.id, "200", "14")] {
            conn.execute(
                "INSERT INTO meta (version_id, key, value) VALUES (?1, 'print_time_s', ?2), (?1, 'weight_g', ?3)",
                params![v, time, weight],
            )
            .unwrap();
        }
        conn.execute(
            "INSERT INTO meta (version_id, key, value) VALUES (?1, 'printer', 'X1C')",
            [&v2.id],
        )
        .unwrap();

        let diff = compare_versions(&conn, &v1.id, &v2.id).unwrap();
        assert!(!diff.same_content);
        let by_key: BTreeMap<_, _> = diff.entries.iter().map(|e| (e.key.as_str(), e)).collect();
        assert!(by_key["print_time_s"].changed);
        assert!(!by_key["weight_g"].changed);
        assert_eq!(by_key["printer"].a, None);
        assert_eq!(by_key["printer"].b.as_deref(), Some("X1C"));
    }
}
