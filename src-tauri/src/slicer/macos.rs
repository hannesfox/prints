//! macOS: `.app`-Bundles in /Applications, /Applications/Original Prusa Drivers
//! und ~/Applications; Start über `open -a`. Reine Logik, überall testbar.
//! Manuell testen auf: macOS (Apple Silicon + Intel).

use std::path::PathBuf;

use super::{display_name, normalize, pick_best, Fs, LaunchKind, SlicerInfo, KNOWN};

fn search_dirs(fs: &dyn Fs) -> Vec<PathBuf> {
    let mut dirs = vec![
        PathBuf::from("/Applications"),
        PathBuf::from("/Applications/Original Prusa Drivers"),
    ];
    if let Some(home) = fs.env("HOME") {
        dirs.push(PathBuf::from(home).join("Applications"));
    }
    dirs
}

pub fn detect(fs: &dyn Fs) -> Vec<SlicerInfo> {
    let dirs = search_dirs(fs);
    let mut found = Vec::new();
    for known in KNOWN {
        for dir in &dirs {
            let candidates: Vec<String> = fs
                .list_dir(dir)
                .into_iter()
                .filter(|n| {
                    let norm = normalize(n);
                    norm.starts_with(known.mac_prefix) && norm.ends_with(".app")
                })
                .filter(|n| fs.is_dir(&dir.join(n)))
                .collect();
            if let Some(best) = pick_best(candidates, known, ".app") {
                let stem = best.trim_end_matches(".app");
                found.push(SlicerInfo {
                    id: known.id.to_string(),
                    name: display_name(known, stem),
                    path: dir.join(&best),
                    launch: LaunchKind::MacOpenApp,
                    detected: true,
                });
                break; // erster Fundort gewinnt
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::slicer::tests::MockFs;

    #[test]
    fn finds_apps_including_versioned_and_user_folder() {
        let mut fs = MockFs::default()
            .dir("/Applications")
            .dir("/Applications/BambuStudio.app")
            .dir("/Applications/Original Prusa Drivers")
            .dir("/Applications/Original Prusa Drivers/PrusaSlicer-3.0.0-alpha15.app")
            .dir("/Users/a/Applications")
            .dir("/Users/a/Applications/OrcaSlicer.app")
            .file("/Applications/PrusaSlicer.app"); // kein Bundle → ignorieren
        fs.env.insert("HOME".into(), "/Users/a".into());
        let found = detect(&fs);
        let ids: Vec<_> = found
            .iter()
            .map(|s| (s.id.as_str(), s.name.as_str()))
            .collect();
        assert_eq!(
            ids,
            [
                ("bambu", "Bambu Studio"),
                ("orca", "OrcaSlicer"),
                ("prusa", "PrusaSlicer (3.0.0-alpha15)")
            ]
        );
        assert!(found
            .iter()
            .all(|s| s.launch == LaunchKind::MacOpenApp && s.detected));
        assert_eq!(
            found[1].path,
            PathBuf::from("/Users/a/Applications/OrcaSlicer.app")
        );
    }

    #[test]
    fn nothing_installed_is_fine() {
        assert!(detect(&MockFs::default()).is_empty());
    }
}
