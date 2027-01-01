//! Suche & Filter: FTS5-Ausdruck, WHERE-Bedingungen und Facetten für die
//! Filter-Chips. Wird von `LibraryService::list_projects` verwendet.

use std::collections::BTreeMap;

use rusqlite::types::Value;
use rusqlite::Connection;
use serde::Serialize;

use crate::db::DbError;
use crate::library::projects::{DateField, ProjectQuery};

/// Nutzereingabe → FTS5-Ausdruck mit Präfixsuche: „benc halt“ → `"benc"* "halt"*`
/// (alle Begriffe müssen vorkommen). `None`, wenn nichts Suchbares übrig bleibt.
pub fn fts_query(text: &str) -> Option<String> {
    let terms: Vec<String> = text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| !t.is_empty())
        .map(|t| format!("\"{}\"*", t.replace('"', "\"\"")))
        .collect();
    (!terms.is_empty()).then(|| terms.join(" "))
}

/// Bedingung: ein HEAD-Metadatum des Projekts erfüllt `cond` (mit `m.value`).
fn head_meta_exists(key: &str, cond: &str) -> String {
    format!(
        "EXISTS (SELECT 1 FROM files f JOIN meta m ON m.version_id = f.head_version_id
          WHERE f.project_id = p.id AND f.deleted_at IS NULL AND m.key = '{key}' AND ({cond}))"
    )
}

/// WHERE-Klausel (inkl. „WHERE“) und Parameter für eine Abfrage.
pub fn filter_sql(q: &ProjectQuery) -> (String, Vec<Value>) {
    let mut filters: Vec<String> = vec!["p.deleted_at IS NULL".into()];
    let mut args: Vec<Value> = Vec::new();
    let text = |s: &str| Value::Text(s.to_string());

    if let Some(fts) = fts_query(&q.text) {
        filters.push(
            "p.id IN (SELECT project_id FROM search_index WHERE search_index MATCH ?)".into(),
        );
        args.push(Value::Text(fts));
    }
    if q.favorites_only {
        filters.push("p.favorite = 1".into());
    }
    let kinds: Vec<&str> = q
        .kinds
        .iter()
        .map(String::as_str)
        .filter(|k| crate::formats::FileKind::parse(k).is_some())
        .collect();
    if !kinds.is_empty() {
        let marks = vec!["?"; kinds.len()].join(",");
        filters.push(format!(
            "EXISTS (SELECT 1 FROM files f WHERE f.project_id = p.id AND f.deleted_at IS NULL AND f.kind IN ({marks}))"
        ));
        args.extend(kinds.iter().map(|k| text(k)));
    }
    // Alle gewählten Tags müssen vorhanden sein.
    for tag in q.tags.iter().map(|t| t.trim()).filter(|t| !t.is_empty()) {
        filters.push(
            "EXISTS (SELECT 1 FROM project_tags pt JOIN tags t ON t.id = pt.tag_id
              WHERE pt.project_id = p.id AND t.name = ? COLLATE NOCASE)"
                .into(),
        );
        args.push(text(tag));
    }
    let col = match q.date_field {
        DateField::Created => "p.created_at",
        DateField::Updated => "p.updated_at",
    };
    if let Some(from) = q.from.as_deref().filter(|s| !s.is_empty()) {
        filters.push(format!("{col} >= ?"));
        args.push(text(from));
    }
    if let Some(to) = q.to.as_deref().filter(|s| !s.is_empty()) {
        filters.push(format!("{col} < ?"));
        args.push(text(to));
    }
    // Drucker / Slicer: exakter Wert (einer der gewählten)
    for (key, values) in [("printer", &q.printers), ("slicer", &q.slicers)] {
        if !values.is_empty() {
            let marks = vec!["?"; values.len()].join(",");
            filters.push(head_meta_exists(key, &format!("m.value IN ({marks})")));
            args.extend(values.iter().map(|v| text(v)));
        }
    }
    // Filament: Wert ist eine Liste „PETG, PLA“ → als Element vergleichen
    if !q.filaments.is_empty() {
        let any = vec!["(', ' || m.value || ', ') LIKE ('%, ' || ? || ', %')"; q.filaments.len()]
            .join(" OR ");
        filters.push(head_meta_exists("filament_type", &any));
        args.extend(q.filaments.iter().map(|v| text(v)));
    }

    (format!("WHERE {}", filters.join(" AND ")), args)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FacetValue {
    pub value: String,
    pub count: u32,
}

/// Mögliche Filterwerte mit Projektanzahl (aus den HEAD-Versionen).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Facets {
    pub tags: Vec<FacetValue>,
    pub printers: Vec<FacetValue>,
    pub filaments: Vec<FacetValue>,
    pub slicers: Vec<FacetValue>,
}

fn sorted(map: BTreeMap<String, u32>) -> Vec<FacetValue> {
    let mut v: Vec<FacetValue> = map
        .into_iter()
        .map(|(value, count)| FacetValue { value, count })
        .collect();
    v.sort_by(|a, b| {
        b.count
            .cmp(&a.count)
            .then_with(|| a.value.to_lowercase().cmp(&b.value.to_lowercase()))
    });
    v
}

pub fn facets(conn: &Connection) -> Result<Facets, DbError> {
    let tags = {
        let mut stmt = conn.prepare(
            "SELECT t.name, COUNT(pt.project_id) FROM tags t JOIN project_tags pt ON pt.tag_id = t.id
             JOIN projects p ON p.id = pt.project_id WHERE p.deleted_at IS NULL
             GROUP BY t.id",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)? as u32))
        })?;
        sorted(rows.collect::<Result<_, _>>()?)
    };
    // (Projekt, Schlüssel, Wert) der HEAD-Versionen, je Projekt nur einmal zählen
    let mut stmt = conn.prepare(
        "SELECT DISTINCT f.project_id, m.key, m.value FROM files f
         JOIN meta m ON m.version_id = f.head_version_id
         JOIN projects p ON p.id = f.project_id
         WHERE f.deleted_at IS NULL AND p.deleted_at IS NULL AND m.key IN ('printer', 'filament_type', 'slicer')",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
        ))
    })?;
    let mut seen = std::collections::BTreeSet::new();
    let (mut printers, mut filaments, mut slicers) =
        (BTreeMap::new(), BTreeMap::new(), BTreeMap::new());
    for row in rows {
        let (project, key, value) = row?;
        let values: Vec<String> = if key == "filament_type" {
            value
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect()
        } else {
            vec![value]
        };
        for v in values {
            if !seen.insert((project.clone(), key.clone(), v.clone())) {
                continue;
            }
            let target = match key.as_str() {
                "printer" => &mut printers,
                "slicer" => &mut slicers,
                _ => &mut filaments,
            };
            *target.entry(v).or_insert(0) += 1;
        }
    }
    Ok(Facets {
        tags,
        printers: sorted(printers),
        filaments: sorted(filaments),
        slicers: sorted(slicers),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fts_query_builds_prefix_terms() {
        assert_eq!(fts_query("benc").as_deref(), Some("\"benc\"*"));
        assert_eq!(
            fts_query("  Halter  ung-3 ").as_deref(),
            Some("\"Halter\"* \"ung\"* \"3\"*")
        );
        assert_eq!(fts_query("Überhang").as_deref(), Some("\"Überhang\"*"));
        assert_eq!(fts_query("\"* - :"), None);
        assert_eq!(fts_query(""), None);
    }
}
