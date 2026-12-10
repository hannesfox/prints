//! Erst-Import / Re-Scan. In M1 nur die Vorschau (Anzahl gefundener Dateien);
//! der eigentliche Import folgt in M3.

use std::path::Path;

use walkdir::WalkDir;

use super::INTERNAL_DIR;
use crate::formats;

/// Zählt alle unterstützten Dateien unterhalb von `root` (ohne `.printvault`
/// und ohne versteckte Ordner).
pub fn count_candidates(root: &Path) -> u64 {
    WalkDir::new(root)
        .follow_links(false)
        .into_iter()
        .filter_entry(|e| {
            if e.depth() == 0 {
                return true;
            }
            let name = e.file_name().to_string_lossy();
            !(e.file_type().is_dir() && (name == INTERNAL_DIR || name.starts_with('.')))
        })
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_file() && formats::is_candidate(e.path()))
        .count() as u64
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn counts_supported_files_recursively() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::write(root.join("Benchy.3mf"), b"x").unwrap();
        fs::write(root.join("readme.txt"), b"x").unwrap();
        fs::write(root.join(".hidden.stl"), b"x").unwrap();
        fs::create_dir_all(root.join("Halter/teile")).unwrap();
        fs::write(root.join("Halter/Halter.STEP"), b"x").unwrap();
        fs::write(root.join("Halter/teile/a.stl"), b"x").unwrap();
        fs::create_dir_all(root.join(".printvault/tmp")).unwrap();
        fs::write(root.join(".printvault/tmp/x.stl"), b"x").unwrap();
        fs::create_dir_all(root.join(".git")).unwrap();
        fs::write(root.join(".git/y.stl"), b"x").unwrap();
        assert_eq!(count_candidates(root), 3);
    }
}
