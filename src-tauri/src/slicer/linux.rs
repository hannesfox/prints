//! Linux: Programme im PATH, Flatpaks (`flatpak info`) und AppImages in
//! ~/Applications. Reine Logik, überall testbar. Manuell testen auf: Ubuntu LTS.

use std::path::PathBuf;

use super::{display_name, normalize, pick_best, Fs, LaunchKind, SlicerInfo, KNOWN};

pub fn detect(fs: &dyn Fs) -> Vec<SlicerInfo> {
    let appimage_dirs: Vec<PathBuf> = fs
        .env("HOME")
        .map(|h| {
            vec![
                PathBuf::from(&h).join("Applications"),
                PathBuf::from(&h).join("AppImages"),
            ]
        })
        .unwrap_or_default();
    let mut found = Vec::new();
    for known in KNOWN {
        let info = |path: PathBuf, launch: LaunchKind, name: String| SlicerInfo {
            id: known.id.to_string(),
            name,
            path,
            launch,
            detected: true,
        };
        if let Some(p) = known.linux_bins.iter().find_map(|b| fs.which(b)) {
            found.push(info(p, LaunchKind::Direct, known.name.to_string()));
            continue;
        }
        if let Some(id) = known.flatpaks.iter().find(|id| fs.flatpak_installed(id)) {
            found.push(info(
                PathBuf::from(id),
                LaunchKind::Flatpak,
                known.name.to_string(),
            ));
            continue;
        }
        for dir in &appimage_dirs {
            let names: Vec<String> = fs
                .list_dir(dir)
                .into_iter()
                .filter(|n| {
                    let norm = normalize(n);
                    norm.starts_with(known.appimage_prefix) && norm.ends_with(".appimage")
                })
                .filter(|n| fs.is_file(&dir.join(n)))
                .collect();
            if let Some(best) = pick_best(names, known, ".appimage") {
                let stem = best[..best.len() - ".AppImage".len()].to_string();
                found.push(info(
                    dir.join(&best),
                    LaunchKind::Direct,
                    display_name(known, &stem),
                ));
                break;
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
    fn path_flatpak_and_appimage() {
        let mut fs = MockFs::default()
            .dir("/home/a/Applications")
            .file("/home/a/Applications/PrusaSlicer-2.9.0+linux-x64.AppImage")
            .file("/home/a/Applications/OrcaSlicer_Linux_V2.2.0.AppImage");
        fs.env.insert("HOME".into(), "/home/a".into());
        fs.path_bins.insert(
            "bambu-studio".into(),
            PathBuf::from("/usr/bin/bambu-studio"),
        );
        fs.flatpaks.insert("io.github.softfever.OrcaSlicer".into());
        let found = detect(&fs);
        let summary: Vec<_> = found
            .iter()
            .map(|s| (s.id.as_str(), s.launch, s.name.as_str()))
            .collect();
        assert_eq!(
            summary,
            [
                ("bambu", LaunchKind::Direct, "Bambu Studio"),
                ("orca", LaunchKind::Flatpak, "OrcaSlicer"), // Flatpak vor AppImage
                ("prusa", LaunchKind::Direct, "PrusaSlicer (2.9.0+linux-x64)"),
            ]
        );
        assert_eq!(
            found[1].path,
            PathBuf::from("io.github.softfever.OrcaSlicer")
        );
    }
}
