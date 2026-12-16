//! Intelligente Alben: gespeicherte Suchen. Das Backend kennt den Inhalt der
//! Abfrage nicht (JSON aus dem Frontend), es speichert sie nur in der
//! Bibliothek – so wandern Alben mit, wenn die Bibliothek kopiert wird.

use rusqlite::{params, OptionalExtension};
use serde::Serialize;

use super::{LibraryError, LibraryService};

/// Längster erlaubter Albumname (Zeichen).
pub const MAX_ALBUM_NAME: usize = 100;
/// Größte gespeicherte Abfrage (Bytes JSON).
pub const MAX_ALBUM_QUERY: usize = 16 * 1024;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SmartAlbum {
    pub id: String,
    pub name: String,
    pub query: serde_json::Value,
    pub created_at: String,
}

fn clean_name(name: &str) -> Result<String, LibraryError> {
    let name: String = name.trim().chars().take(MAX_ALBUM_NAME).collect();
    let name = name.trim().to_string();
    if name.is_empty() {
        return Err(LibraryError::InvalidName);
    }
    Ok(name)
}

fn encode_query(query: &serde_json::Value) -> Result<String, LibraryError> {
    if !query.is_object() {
        return Err(LibraryError::InvalidAlbumQuery);
    }
    let json = query.to_string();
    if json.len() > MAX_ALBUM_QUERY {
        return Err(LibraryError::InvalidAlbumQuery);
    }
    Ok(json)
}

impl LibraryService {
    pub fn list_smart_albums(&self) -> Result<Vec<SmartAlbum>, LibraryError> {
        let conn = self.db.conn()?;
        let mut stmt = conn.prepare(
            "SELECT id, name, query, created_at FROM smart_albums
             ORDER BY name COLLATE NOCASE, created_at",
        )?;
        let rows = stmt.query_map([], |r| {
            let raw: String = r.get(2)?;
            Ok(SmartAlbum {
                id: r.get(0)?,
                name: r.get(1)?,
                // Beschädigtes JSON → leere Abfrage (zeigt alles) statt Fehler
                query: serde_json::from_str(&raw)
                    .unwrap_or_else(|_| serde_json::Value::Object(Default::default())),
                created_at: r.get(3)?,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub fn create_smart_album(
        &self,
        name: &str,
        query: &serde_json::Value,
    ) -> Result<SmartAlbum, LibraryError> {
        let album = SmartAlbum {
            id: uuid::Uuid::new_v4().to_string(),
            name: clean_name(name)?,
            query: query.clone(),
            created_at: crate::vcs::now_iso(),
        };
        let json = encode_query(query)?;
        self.db.conn()?.execute(
            "INSERT INTO smart_albums (id, name, query, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![album.id, album.name, json, album.created_at],
        )?;
        Ok(album)
    }

    /// Name und/oder Abfrage ändern.
    pub fn update_smart_album(
        &self,
        id: &str,
        name: Option<&str>,
        query: Option<&serde_json::Value>,
    ) -> Result<(), LibraryError> {
        let conn = self.db.conn()?;
        let exists = conn
            .query_row("SELECT 1 FROM smart_albums WHERE id = ?1", [id], |_| Ok(()))
            .optional()?
            .is_some();
        if !exists {
            return Err(LibraryError::AlbumNotFound(id.into()));
        }
        if let Some(name) = name {
            conn.execute(
                "UPDATE smart_albums SET name = ?1 WHERE id = ?2",
                params![clean_name(name)?, id],
            )?;
        }
        if let Some(query) = query {
            conn.execute(
                "UPDATE smart_albums SET query = ?1 WHERE id = ?2",
                params![encode_query(query)?, id],
            )?;
        }
        Ok(())
    }

    pub fn delete_smart_album(&self, id: &str) -> Result<(), LibraryError> {
        self.db
            .conn()?
            .execute("DELETE FROM smart_albums WHERE id = ?1", [id])?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn lib() -> (tempfile::TempDir, LibraryService) {
        let dir = tempfile::tempdir().unwrap();
        let lib = LibraryService::open(dir.path()).unwrap();
        (dir, lib)
    }

    #[test]
    fn create_list_update_delete() {
        let (_d, lib) = lib();
        let q = json!({ "text": "benchy", "tags": ["deko"], "datePreset": "7d" });
        let a = lib.create_smart_album("  Deko der Woche ", &q).unwrap();
        assert_eq!(a.name, "Deko der Woche");
        let b = lib.create_smart_album("Alle PETG", &json!({})).unwrap();

        let list = lib.list_smart_albums().unwrap();
        assert_eq!(
            list.iter().map(|a| a.name.as_str()).collect::<Vec<_>>(),
            ["Alle PETG", "Deko der Woche"]
        );
        assert_eq!(list[1].query, q);

        lib.update_smart_album(&a.id, Some("Deko"), Some(&json!({ "text": "x" })))
            .unwrap();
        let list = lib.list_smart_albums().unwrap();
        let a2 = list.iter().find(|x| x.id == a.id).unwrap();
        assert_eq!(a2.name, "Deko");
        assert_eq!(a2.query, json!({ "text": "x" }));

        lib.delete_smart_album(&b.id).unwrap();
        assert_eq!(lib.list_smart_albums().unwrap().len(), 1);
    }

    #[test]
    fn albums_survive_reopen() {
        let (dir, lib) = lib();
        lib.create_smart_album("A", &json!({ "favoritesOnly": true }))
            .unwrap();
        drop(lib);
        let lib = LibraryService::open(dir.path()).unwrap();
        assert_eq!(lib.list_smart_albums().unwrap()[0].name, "A");
    }

    #[test]
    fn invalid_input_is_rejected() {
        let (_d, lib) = lib();
        assert!(matches!(
            lib.create_smart_album("   ", &json!({})),
            Err(LibraryError::InvalidName)
        ));
        assert!(matches!(
            lib.create_smart_album("A", &json!([1, 2])),
            Err(LibraryError::InvalidAlbumQuery)
        ));
        let huge = json!({ "text": "x".repeat(MAX_ALBUM_QUERY) });
        assert!(matches!(
            lib.create_smart_album("A", &huge),
            Err(LibraryError::InvalidAlbumQuery)
        ));
        assert!(matches!(
            lib.update_smart_album("nope", Some("B"), None),
            Err(LibraryError::AlbumNotFound(_))
        ));
        let long = "ä".repeat(300);
        let a = lib.create_smart_album(&long, &json!({})).unwrap();
        assert_eq!(a.name.chars().count(), MAX_ALBUM_NAME);
    }
}
