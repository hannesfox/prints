//! Unterdrückung eigener Schreibvorgänge (CLAUDE.md 8.3).
//!
//! Jede Datei, die die App selbst schreibt/verschiebt/ersetzt, wird mit Pfad und
//! erwartetem Hash für kurze Zeit eingetragen. Watcher-Events dazu werden verworfen –
//! außer die Datei hat inzwischen einen anderen Inhalt (dann hat jemand anderes
//! geschrieben).

use std::collections::HashMap;
use std::path::Path;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::vcs::ObjectStore;

pub const DEFAULT_TTL: Duration = Duration::from_secs(5);

#[derive(Debug)]
struct Entry {
    expected_hash: Option<String>,
    until: Instant,
}

#[derive(Debug)]
pub struct SuppressList {
    ttl: Duration,
    entries: Mutex<HashMap<String, Entry>>,
}

impl Default for SuppressList {
    fn default() -> Self {
        Self::new(DEFAULT_TTL)
    }
}

/// Schlüssel: Pfad, case-insensitive (macOS/Windows).
fn key(path: &Path) -> String {
    path.to_string_lossy().to_lowercase()
}

impl SuppressList {
    pub fn new(ttl: Duration) -> Self {
        Self {
            ttl,
            entries: Mutex::new(HashMap::new()),
        }
    }

    /// Eigenen Schreibvorgang ankündigen. `expected_hash = None` für Pfade, die
    /// verschwinden (Quelle eines Verschiebens).
    pub fn register(&self, path: &Path, expected_hash: Option<&str>) {
        if let Ok(mut map) = self.entries.lock() {
            let now = Instant::now();
            map.retain(|_, e| e.until > now);
            map.insert(
                key(path),
                Entry {
                    expected_hash: expected_hash.map(str::to_string),
                    until: now + self.ttl,
                },
            );
        }
    }

    /// Soll das Event zu `path` verworfen werden?
    pub fn is_suppressed(&self, path: &Path) -> bool {
        let expected = {
            let Ok(map) = self.entries.lock() else {
                return false;
            };
            match map.get(&key(path)) {
                Some(e) if e.until > Instant::now() => e.expected_hash.clone(),
                _ => return false,
            }
        };
        match expected {
            // Pfad sollte verschwinden: nur unterdrücken, solange er weg ist.
            None => !path.exists(),
            Some(hash) => match ObjectStore::hash_file(path) {
                Ok(info) => info.hash == hash,
                // Datei weg/unlesbar: nicht unterdrücken, Verarbeitung klärt das.
                Err(_) => false,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn suppresses_own_write_with_matching_hash() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("Benchy.3mf");
        fs::write(&p, b"eigen").unwrap();
        let hash = ObjectStore::hash_file(&p).unwrap().hash;
        let list = SuppressList::default();
        assert!(!list.is_suppressed(&p));
        list.register(&p, Some(&hash));
        assert!(list.is_suppressed(&p));
        // Groß-/Kleinschreibung egal
        assert!(list.is_suppressed(&dir.path().join("BENCHY.3MF")) || cfg!(target_os = "linux"));
        // Danach schreibt der Slicer etwas anderes → nicht unterdrücken.
        fs::write(&p, b"fremd").unwrap();
        assert!(!list.is_suppressed(&p));
    }

    #[test]
    fn suppresses_vanished_source_only_while_gone() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("Benchy.3mf");
        let list = SuppressList::default();
        list.register(&p, None);
        assert!(list.is_suppressed(&p));
        fs::write(&p, b"neu gespeichert").unwrap();
        assert!(!list.is_suppressed(&p));
    }

    #[test]
    fn entries_expire() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("x.stl");
        let list = SuppressList::new(Duration::ZERO);
        list.register(&p, None);
        assert!(!list.is_suppressed(&p));
    }
}
