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

// ── PrusaSlicer starten ──────────────────────────────────────────────────

use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use std::ffi::OsStr;

use super::{prusa_path, SlicerError, PRUSA_SINGLE_INSTANCE};

/// Wie lange auf den Prozess nach `open -a` gewartet wird.
const START_TIMEOUT: Duration = Duration::from_secs(20);
/// Pause nach dem Start, bevor die Datei weitergereicht wird. Prusa nimmt
/// Nachrichten erst nach dem Initialisieren an (gemessen ca. 1 s); kommt die
/// Datei zu früh, geht sie verloren.
const SETTLE: Duration = Duration::from_millis(3000);

/// Eintrag aus `Contents/Info.plist` eines Bundles.
fn bundle_string(app: &Path, key: &str) -> Option<String> {
    Command::new("plutil")
        .args(["-extract", key, "raw", "-o", "-"])
        .arg(app.join("Contents/Info.plist"))
        .stderr(Stdio::null())
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

/// Programmdatei im Bundle (`CFBundleExecutable`, sonst „PrusaSlicer“).
pub fn bundle_executable(app: &Path) -> PathBuf {
    let name = bundle_string(app, "CFBundleExecutable")
        .filter(|s| !s.contains('/'))
        .unwrap_or_else(|| "PrusaSlicer".to_string());
    app.join("Contents/MacOS").join(name)
}

/// Befehl, der die Datei an eine laufende PrusaSlicer-Instanz übergibt
/// (bzw. eine neue startet, falls keine läuft). `file_arg` siehe
/// [`super::prusa_path::forward_arg`].
pub fn prusa_forward_command(exe: &Path, file_arg: &OsStr) -> Command {
    let mut c = Command::new(exe);
    c.arg(PRUSA_SINGLE_INSTANCE)
        .arg(file_arg)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    c
}

fn is_running(exe: &Path) -> bool {
    Command::new("pgrep")
        .arg("-f")
        .arg(exe)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

/// PrusaSlicer ignoriert unter macOS (3.0) das Ereignis „Dokument öffnen“ und
/// Dateien beim Kaltstart. Verlässlich ist: App normal starten, warten, bis der
/// Prozess läuft, dann die Datei per `--single-instance` an ihn weiterreichen.
/// Läuft im Hintergrund; der Aufruf kehrt sofort zurück.
pub fn launch_prusa(slicer: &SlicerInfo, file: &Path) -> Result<(), SlicerError> {
    let exe = bundle_executable(&slicer.path);
    if !exe.is_file() {
        return Err(SlicerError::InvalidPath(slicer.path.clone()));
    }
    let version = bundle_string(&slicer.path, "CFBundleShortVersionString");
    let file_arg = if prusa_path::needs_workaround(version.as_deref()) {
        prusa_path::forward_arg(file).map_err(SlicerError::UnsupportedPathChar)?
    } else {
        file.as_os_str().to_os_string()
    };
    let app = slicer.path.clone();
    let file = file.to_path_buf();
    let name = slicer.name.clone();
    std::thread::spawn(move || {
        let was_running = is_running(&exe);
        // Startet bzw. holt das Fenster nach vorn.
        let _ = Command::new("open")
            .arg("-a")
            .arg(&app)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        if !was_running {
            let start = Instant::now();
            while !is_running(&exe) && start.elapsed() < START_TIMEOUT {
                std::thread::sleep(Duration::from_millis(250));
            }
            std::thread::sleep(SETTLE);
        }
        // Rückgabewert ist bei Prusa 3.0 auch bei Erfolg 1 – nicht auswerten.
        match prusa_forward_command(&exe, &file_arg).status() {
            Ok(_) => {
                tracing::info!(slicer = %name, file = %file.display(), "Datei an PrusaSlicer übergeben")
            }
            Err(e) => {
                tracing::warn!(slicer = %name, error = %e, "Übergabe an PrusaSlicer fehlgeschlagen")
            }
        }
    });
    Ok(())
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
