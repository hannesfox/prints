//! Windows: %ProgramFiles%, %LOCALAPPDATA%\Programs und Uninstall-Einträge der
//! Registry. Erkennung ist reine Logik (überall testbar); Registry-Zugriff und
//! Prozess-Flags nur unter `cfg(windows)`. Manuell testen auf: Windows 11.

use std::path::PathBuf;
use std::process::Command;

use super::{normalize, Fs, LaunchKind, SlicerInfo, UninstallEntry, KNOWN};

pub fn detect(fs: &dyn Fs) -> Vec<SlicerInfo> {
    let mut roots: Vec<PathBuf> = ["ProgramFiles", "ProgramW6432", "ProgramFiles(x86)"]
        .iter()
        .filter_map(|k| fs.env(k).map(PathBuf::from))
        .collect();
    if let Some(local) = fs.env("LOCALAPPDATA") {
        roots.push(PathBuf::from(local).join("Programs"));
    }
    let registry = fs.uninstall_entries();

    let mut found = Vec::new();
    for known in KNOWN {
        let from_dirs = roots
            .iter()
            .flat_map(|r| known.win_paths.iter().map(move |p| r.join(p)))
            .find(|p| fs.is_file(p));
        let path =
            from_dirs.or_else(|| from_registry(fs, &registry, known.win_display, known.win_exe));
        if let Some(path) = path {
            found.push(SlicerInfo {
                id: known.id.to_string(),
                name: known.name.to_string(),
                path,
                launch: LaunchKind::Direct,
                detected: true,
            });
        }
    }
    found
}

fn from_registry(
    fs: &dyn Fs,
    entries: &[UninstallEntry],
    display: &str,
    exe: &str,
) -> Option<PathBuf> {
    let wanted = normalize(display);
    entries
        .iter()
        .filter(|e| normalize(&e.display_name).starts_with(&wanted))
        .filter_map(|e| e.install_location.as_ref().map(|l| l.join(exe)))
        .find(|p| fs.is_file(p))
}

/// Kein Konsolenfenster, vom Elternprozess gelöst.
#[cfg(windows)]
pub fn detach(cmd: &mut Command) {
    use std::os::windows::process::CommandExt;
    const DETACHED_PROCESS: u32 = 0x0000_0008;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    cmd.creation_flags(DETACHED_PROCESS | CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
pub fn detach(_cmd: &mut Command) {}

/// Uninstall-Einträge aus HKLM (64/32 Bit) und HKCU.
#[cfg(windows)]
pub fn registry_uninstall_entries() -> Vec<UninstallEntry> {
    use winreg::enums::{
        HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_32KEY, KEY_WOW64_64KEY,
    };
    use winreg::RegKey;
    const PATH: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall";
    let sources = [
        (HKEY_LOCAL_MACHINE, KEY_READ | KEY_WOW64_64KEY),
        (HKEY_LOCAL_MACHINE, KEY_READ | KEY_WOW64_32KEY),
        (HKEY_CURRENT_USER, KEY_READ),
    ];
    let mut out = Vec::new();
    for (hive, flags) in sources {
        let Ok(key) = RegKey::predef(hive).open_subkey_with_flags(PATH, flags) else {
            continue;
        };
        for name in key.enum_keys().filter_map(Result::ok) {
            let Ok(sub) = key.open_subkey_with_flags(&name, flags) else {
                continue;
            };
            let Ok(display_name) = sub.get_value::<String, _>("DisplayName") else {
                continue;
            };
            let install_location = sub
                .get_value::<String, _>("InstallLocation")
                .ok()
                .filter(|s| !s.trim().is_empty())
                .map(|s| PathBuf::from(s.trim().trim_matches('"')));
            out.push(UninstallEntry {
                display_name,
                install_location,
            });
        }
    }
    out
}

#[cfg(not(windows))]
pub fn registry_uninstall_entries() -> Vec<UninstallEntry> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::slicer::tests::MockFs;

    #[test]
    fn finds_program_files_and_registry_installs() {
        // Pfade so bauen wie der Code (join), damit der Test auf jedem System gilt
        let bambu = PathBuf::from("C:\\Program Files").join("Bambu Studio\\bambu-studio.exe");
        let orca = PathBuf::from("D:\\Tools\\Orca").join("orca-slicer.exe");
        let mut fs = MockFs::default();
        fs.files.insert(bambu);
        fs.files.insert(orca.clone());
        fs.env
            .insert("ProgramFiles".into(), "C:\\Program Files".into());
        fs.uninstall.push(UninstallEntry {
            display_name: "OrcaSlicer 2.2.0".into(),
            install_location: Some(PathBuf::from("D:\\Tools\\Orca")),
        });
        fs.uninstall.push(UninstallEntry {
            display_name: "PrusaSlicer 2.9".into(),
            install_location: Some(PathBuf::from("E:\\weg")), // Datei fehlt → nicht listen
        });
        let found = detect(&fs);
        let ids: Vec<_> = found.iter().map(|s| s.id.as_str()).collect();
        assert_eq!(ids, ["bambu", "orca"]);
        assert_eq!(
            found[1].path,
            PathBuf::from("D:\\Tools\\Orca").join("orca-slicer.exe")
        );
        assert!(found.iter().all(|s| s.launch == LaunchKind::Direct));
    }
}
