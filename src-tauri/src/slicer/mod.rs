//! Slicer-Integration: Erkennung (Bambu Studio, OrcaSlicer, PrusaSlicer),
//! eigene Slicer, Start mit einer Datei.
//!
//! Die Erkennungslogik je Plattform (`macos`, `windows`, `linux`) ist reine
//! Logik über dem Trait [`Fs`] und wird auf allen Systemen kompiliert und
//! getestet; echte Systemzugriffe (Registry, Prozess-Flags) stehen hinter `cfg`.

pub mod linux;
pub mod macos;
pub mod prusa_path;
pub mod windows;

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LaunchKind {
    /// Programm direkt mit der Datei als Argument starten
    Direct,
    /// macOS: `open -n -a <App.app> <Datei>` (eigene Instanz)
    MacOpenApp,
    /// `flatpak run <id> <Datei>`
    Flatpak,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SlicerInfo {
    /// "bambu" | "orca" | "prusa" | "custom-<uuid>"
    pub id: String,
    pub name: String,
    /// Programm, `.app`-Bundle oder Flatpak-ID
    pub path: PathBuf,
    pub launch: LaunchKind,
    /// automatisch gefunden (true) oder manuell hinzugefügt (false)
    pub detected: bool,
}

/// Vom Nutzer hinzugefügter Slicer (gespeichert in den App-Einstellungen).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomSlicer {
    pub id: String,
    pub name: String,
    pub path: PathBuf,
}

/// Bekannte Slicer mit ihren Fundorten je Plattform. Beim Aktualisieren gegen
/// die aktuellen Installer prüfen (CLAUDE.md, Abschnitt 11).
pub struct Known {
    pub id: &'static str,
    pub name: &'static str,
    /// macOS: Bundle-Namen beginnen (normalisiert, ohne Leerzeichen/Bindestriche, klein) hiermit,
    /// z. B. „PrusaSlicer-3.0.0-alpha15.app“ → „prusaslicer…“.
    pub mac_prefix: &'static str,
    /// Windows: relativ zu %ProgramFiles% bzw. %LOCALAPPDATA%\Programs
    pub win_paths: &'static [&'static str],
    /// Windows: `DisplayName` im Uninstall-Schlüssel beginnt hiermit
    pub win_display: &'static str,
    /// Windows: Programmdatei innerhalb von `InstallLocation`
    pub win_exe: &'static str,
    /// Linux: Programmname im PATH
    pub linux_bins: &'static [&'static str],
    pub flatpaks: &'static [&'static str],
    /// Linux: AppImage-Dateinamen beginnen (normalisiert) hiermit
    pub appimage_prefix: &'static str,
}

pub const KNOWN: &[Known] = &[
    Known {
        id: "bambu",
        name: "Bambu Studio",
        mac_prefix: "bambustudio",
        win_paths: &["Bambu Studio\\bambu-studio.exe"],
        win_display: "Bambu Studio",
        win_exe: "bambu-studio.exe",
        linux_bins: &["bambu-studio"],
        flatpaks: &["com.bambulab.BambuStudio"],
        appimage_prefix: "bambustudio",
    },
    Known {
        id: "orca",
        name: "OrcaSlicer",
        mac_prefix: "orcaslicer",
        win_paths: &["OrcaSlicer\\orca-slicer.exe"],
        win_display: "OrcaSlicer",
        win_exe: "orca-slicer.exe",
        linux_bins: &["orca-slicer"],
        flatpaks: &[
            "io.github.softfever.OrcaSlicer",
            "com.orcaslicer.OrcaSlicer",
        ],
        appimage_prefix: "orcaslicer",
    },
    Known {
        id: "prusa",
        name: "PrusaSlicer",
        mac_prefix: "prusaslicer",
        win_paths: &["Prusa3D\\PrusaSlicer\\prusa-slicer.exe"],
        win_display: "PrusaSlicer",
        win_exe: "prusa-slicer.exe",
        linux_bins: &["prusa-slicer"],
        flatpaks: &["com.prusa3d.PrusaSlicer"],
        appimage_prefix: "prusaslicer",
    },
];

/// Uninstall-Eintrag aus der Windows-Registry.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UninstallEntry {
    pub display_name: String,
    pub install_location: Option<PathBuf>,
}

/// Dateisystem-/Systemzugriffe der Erkennung (für Tests austauschbar).
pub trait Fs {
    fn is_dir(&self, p: &Path) -> bool;
    fn is_file(&self, p: &Path) -> bool;
    /// Namen der Einträge eines Ordners (leer, wenn nicht lesbar)
    fn list_dir(&self, p: &Path) -> Vec<String>;
    fn which(&self, bin: &str) -> Option<PathBuf>;
    fn flatpak_installed(&self, id: &str) -> bool;
    fn env(&self, key: &str) -> Option<String>;
    fn uninstall_entries(&self) -> Vec<UninstallEntry>;
}

/// Kleinbuchstaben ohne Leerzeichen, Binde- und Unterstriche.
pub(crate) fn normalize(name: &str) -> String {
    name.chars()
        .filter(|c| !matches!(c, ' ' | '-' | '_'))
        .flat_map(char::to_lowercase)
        .collect()
}

/// Versionszusatz aus einem Bundle-/Dateinamen, z. B. „3.0.0-alpha15“.
pub(crate) fn version_suffix(file_stem: &str, known_name: &str) -> Option<String> {
    let norm_known = normalize(known_name);
    // Position finden, ab der der normalisierte Präfix vollständig ist
    let mut seen = String::new();
    for (i, c) in file_stem.char_indices() {
        if !matches!(c, ' ' | '-' | '_') {
            seen.extend(c.to_lowercase());
        }
        if seen == norm_known {
            let rest =
                file_stem[i + c.len_utf8()..].trim_matches(|c: char| matches!(c, ' ' | '-' | '_'));
            return (!rest.is_empty()).then(|| rest.to_string());
        }
    }
    None
}

/// Unter mehreren Funden (z. B. mehrere Versionen) den bevorzugten wählen:
/// unversionierter Name vor allem anderen, sonst der lexikografisch größte.
pub(crate) fn pick_best(mut names: Vec<String>, known: &Known, ext: &str) -> Option<String> {
    let plain = format!("{}{ext}", normalize(known.name));
    if let Some(p) = names.iter().find(|n| normalize(n) == plain) {
        return Some(p.clone());
    }
    names.sort();
    names.pop()
}

/// Anzeigename, ggf. mit Version: „PrusaSlicer (3.0.0-alpha15)“.
pub(crate) fn display_name(known: &Known, file_stem: &str) -> String {
    match version_suffix(file_stem, known.name) {
        Some(v) => format!("{} ({v})", known.name),
        None => known.name.to_string(),
    }
}

/// Erkennt die installierten Slicer des aktuellen Systems. Schlägt nie fehl.
pub fn detect(fs: &dyn Fs) -> Vec<SlicerInfo> {
    #[cfg(target_os = "macos")]
    return macos::detect(fs);
    #[cfg(target_os = "windows")]
    return windows::detect(fs);
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    return linux::detect(fs);
}

/// Erkannte + eigene Slicer in Anzeige-Reihenfolge.
pub fn all_slicers(detected: Vec<SlicerInfo>, custom: &[CustomSlicer]) -> Vec<SlicerInfo> {
    let mut list = detected;
    list.extend(custom.iter().map(|c| SlicerInfo {
        id: c.id.clone(),
        name: c.name.clone(),
        launch: launch_kind_for(&c.path),
        path: c.path.clone(),
        detected: false,
    }));
    list
}

/// `.app`-Bundles werden über `open -a` gestartet, alles andere direkt.
pub fn launch_kind_for(path: &Path) -> LaunchKind {
    let is_app = path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("app"));
    if is_app {
        LaunchKind::MacOpenApp
    } else {
        LaunchKind::Direct
    }
}

#[derive(Debug, thiserror::Error)]
pub enum SlicerError {
    #[error("Der gewählte Slicer ist nicht (mehr) verfügbar.")]
    NotFound(String),
    #[error("Kein Slicer gefunden. Füge in den Einstellungen einen Slicer hinzu.")]
    NoneAvailable,
    #[error("„{name}“ konnte nicht gestartet werden: {source}")]
    Launch { name: String, source: io::Error },
    #[error("„{0}“ ist kein startbares Programm.")]
    InvalidPath(PathBuf),
    #[error("PrusaSlicer kann Dateien mit dem Zeichen „{0}“ im Ordner- oder Dateinamen nicht öffnen. Benenne das Projekt bzw. die Datei um oder wähle einen anderen Slicer.")]
    UnsupportedPathChar(char),
}

/// Welcher Slicer öffnet eine Datei? Explizit gewählt → Standard für den
/// Dateityp → erster verfügbarer.
pub fn resolve<'a>(
    slicers: &'a [SlicerInfo],
    defaults: &BTreeMap<String, String>,
    kind: &str,
    requested: Option<&str>,
) -> Result<&'a SlicerInfo, SlicerError> {
    if let Some(id) = requested {
        return slicers
            .iter()
            .find(|s| s.id == id)
            .ok_or_else(|| SlicerError::NotFound(id.to_string()));
    }
    defaults
        .get(kind)
        .and_then(|id| slicers.iter().find(|s| &s.id == id))
        .or_else(|| slicers.first())
        .ok_or(SlicerError::NoneAvailable)
}

/// PrusaSlicer (auch Vorabversionen wie „PrusaSlicer-3.0.0-alpha15.app“)?
pub fn is_prusa(slicer: &SlicerInfo) -> bool {
    if slicer.id == "prusa" {
        return true;
    }
    let name = slicer
        .path
        .file_name()
        .map(|n| {
            n.to_string_lossy()
                .to_lowercase()
                .replace(['-', ' ', '_'], "")
        })
        .unwrap_or_default();
    name.starts_with("prusaslicer")
        || name.starts_with("prusa3d.prusaslicer")
        || name.contains("prusa3d.prusaslicer")
}

/// PrusaSlicer übernimmt Dateien zuverlässig nur über `--single-instance`:
/// Läuft er schon, wird die Datei an das offene Fenster weitergereicht.
/// (PrusaSlicer 3.0 ignoriert das macOS-Ereignis „Dokument öffnen“.)
const PRUSA_SINGLE_INSTANCE: &str = "--single-instance";

/// Startbefehl für einen Slicer (ohne ihn auszuführen – testbar).
pub fn command_for(slicer: &SlicerInfo, file: &Path) -> Command {
    let mut cmd = match slicer.launch {
        LaunchKind::MacOpenApp => {
            // `-n`: immer eine eigene Instanz. Ohne `-n` reicht macOS die Datei
            // an ein schon offenes Fenster weiter, und Bambu Studio/OrcaSlicer
            // fügen sie dort dem gerade offenen Projekt hinzu – beim Speichern
            // würde dann eine fremde Projektdatei verändert.
            let mut c = Command::new("open");
            c.arg("-n").arg("-a").arg(&slicer.path);
            c
        }
        LaunchKind::Flatpak => {
            let mut c = Command::new("flatpak");
            c.arg("run").arg(&slicer.path);
            c
        }
        LaunchKind::Direct => Command::new(&slicer.path),
    };
    if is_prusa(slicer) && slicer.launch != LaunchKind::MacOpenApp {
        cmd.arg(PRUSA_SINGLE_INSTANCE);
    }
    cmd.arg(file)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    windows::detach(&mut cmd);
    cmd
}

/// Startet den Slicer, ohne auf sein Ende zu warten.
pub fn launch(slicer: &SlicerInfo, file: &Path) -> Result<(), SlicerError> {
    if slicer.launch == LaunchKind::MacOpenApp && is_prusa(slicer) {
        return macos::launch_prusa(slicer, file);
    }
    let mut child = command_for(slicer, file)
        .spawn()
        .map_err(|source| SlicerError::Launch {
            name: slicer.name.clone(),
            source,
        })?;
    tracing::info!(slicer = %slicer.name, file = %file.display(), "Slicer gestartet");
    // Prozess im Hintergrund einsammeln (keine Zombies unter Unix).
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

/// Prüft einen vom Nutzer gewählten Pfad.
pub fn validate_custom_path(path: &Path) -> Result<(), SlicerError> {
    let ok = match launch_kind_for(path) {
        LaunchKind::MacOpenApp => path.is_dir(),
        _ => path.is_file(),
    };
    if ok {
        Ok(())
    } else {
        Err(SlicerError::InvalidPath(path.to_path_buf()))
    }
}

/// Echte Systemzugriffe.
pub struct RealFs;

impl Fs for RealFs {
    fn is_dir(&self, p: &Path) -> bool {
        p.is_dir()
    }
    fn is_file(&self, p: &Path) -> bool {
        p.is_file()
    }
    fn list_dir(&self, p: &Path) -> Vec<String> {
        std::fs::read_dir(p)
            .map(|rd| {
                rd.filter_map(Result::ok)
                    .filter_map(|e| e.file_name().into_string().ok())
                    .collect()
            })
            .unwrap_or_default()
    }
    fn which(&self, bin: &str) -> Option<PathBuf> {
        which::which(bin).ok()
    }
    fn flatpak_installed(&self, id: &str) -> bool {
        if which::which("flatpak").is_err() {
            return false;
        }
        Command::new("flatpak")
            .args(["info", id])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success())
    }
    fn env(&self, key: &str) -> Option<String> {
        std::env::var(key).ok().filter(|v| !v.is_empty())
    }
    fn uninstall_entries(&self) -> Vec<UninstallEntry> {
        windows::registry_uninstall_entries()
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::collections::{BTreeSet, HashMap};

    /// Gemocktes System für die Erkennung.
    #[derive(Default)]
    pub struct MockFs {
        pub dirs: BTreeSet<PathBuf>,
        pub files: BTreeSet<PathBuf>,
        pub path_bins: HashMap<String, PathBuf>,
        pub flatpaks: BTreeSet<String>,
        pub env: HashMap<String, String>,
        pub uninstall: Vec<UninstallEntry>,
    }

    impl MockFs {
        pub fn dir(mut self, p: &str) -> Self {
            self.dirs.insert(PathBuf::from(p));
            self
        }
        pub fn file(mut self, p: &str) -> Self {
            self.files.insert(PathBuf::from(p));
            self
        }
    }

    impl Fs for MockFs {
        fn is_dir(&self, p: &Path) -> bool {
            self.dirs.contains(p)
        }
        fn is_file(&self, p: &Path) -> bool {
            self.files.contains(p)
        }
        fn list_dir(&self, p: &Path) -> Vec<String> {
            self.dirs
                .iter()
                .chain(self.files.iter())
                .filter(|x| x.parent() == Some(p))
                .filter_map(|x| x.file_name().and_then(|n| n.to_str()).map(str::to_string))
                .collect()
        }
        fn which(&self, bin: &str) -> Option<PathBuf> {
            self.path_bins.get(bin).cloned()
        }
        fn flatpak_installed(&self, id: &str) -> bool {
            self.flatpaks.contains(id)
        }
        fn env(&self, key: &str) -> Option<String> {
            self.env.get(key).cloned()
        }
        fn uninstall_entries(&self) -> Vec<UninstallEntry> {
            self.uninstall.clone()
        }
    }

    fn s(id: &str) -> SlicerInfo {
        SlicerInfo {
            id: id.into(),
            name: id.into(),
            path: PathBuf::from(format!("/x/{id}")),
            launch: LaunchKind::Direct,
            detected: true,
        }
    }

    #[test]
    fn version_suffix_and_names() {
        assert_eq!(normalize("Bambu Studio"), "bambustudio");
        let prusa = &KNOWN[2];
        assert_eq!(
            version_suffix("PrusaSlicer-3.0.0-alpha15", prusa.name).as_deref(),
            Some("3.0.0-alpha15")
        );
        assert_eq!(version_suffix("PrusaSlicer", prusa.name), None);
        assert_eq!(
            display_name(prusa, "PrusaSlicer-2.9.0"),
            "PrusaSlicer (2.9.0)"
        );
        assert_eq!(
            pick_best(
                vec!["PrusaSlicer-2.8.app".into(), "PrusaSlicer.app".into()],
                prusa,
                ".app"
            )
            .as_deref(),
            Some("PrusaSlicer.app")
        );
        assert_eq!(
            pick_best(
                vec!["PrusaSlicer-2.8.app".into(), "PrusaSlicer-2.9.app".into()],
                prusa,
                ".app"
            )
            .as_deref(),
            Some("PrusaSlicer-2.9.app")
        );
    }

    #[test]
    fn resolve_prefers_request_then_default_then_first() {
        let list = vec![s("bambu"), s("prusa")];
        let mut defaults = BTreeMap::new();
        assert_eq!(resolve(&list, &defaults, "stl", None).unwrap().id, "bambu");
        defaults.insert("stl".to_string(), "prusa".to_string());
        assert_eq!(resolve(&list, &defaults, "stl", None).unwrap().id, "prusa");
        assert_eq!(resolve(&list, &defaults, "3mf", None).unwrap().id, "bambu");
        assert_eq!(
            resolve(&list, &defaults, "stl", Some("bambu")).unwrap().id,
            "bambu"
        );
        assert!(matches!(
            resolve(&list, &defaults, "stl", Some("weg")),
            Err(SlicerError::NotFound(_))
        ));
        // Standard zeigt auf entfernten Slicer → erster verfügbarer
        defaults.insert("stl".to_string(), "weg".to_string());
        assert_eq!(resolve(&list, &defaults, "stl", None).unwrap().id, "bambu");
        assert!(matches!(
            resolve(&[], &defaults, "stl", None),
            Err(SlicerError::NoneAvailable)
        ));
    }

    #[test]
    fn commands_per_launch_kind() {
        let args = |c: &Command| {
            c.get_args()
                .map(|a| a.to_string_lossy().into_owned())
                .collect::<Vec<_>>()
        };
        let file = Path::new("/lib/Benchy_2026-12-10/Benchy.3mf");
        let mut sl = s("bambu");
        sl.launch = LaunchKind::MacOpenApp;
        sl.path = PathBuf::from("/Applications/BambuStudio.app");
        let c = command_for(&sl, file);
        assert_eq!(c.get_program(), "open");
        assert_eq!(
            args(&c),
            [
                "-n",
                "-a",
                "/Applications/BambuStudio.app",
                "/lib/Benchy_2026-12-10/Benchy.3mf"
            ]
        );

        sl.launch = LaunchKind::Flatpak;
        sl.path = PathBuf::from("com.bambulab.BambuStudio");
        let c = command_for(&sl, file);
        assert_eq!(c.get_program(), "flatpak");
        assert_eq!(
            args(&c),
            [
                "run",
                "com.bambulab.BambuStudio",
                "/lib/Benchy_2026-12-10/Benchy.3mf"
            ]
        );

        sl.launch = LaunchKind::Direct;
        sl.path = PathBuf::from("/usr/bin/bambu-studio");
        let c = command_for(&sl, file);
        assert_eq!(c.get_program(), "/usr/bin/bambu-studio");
        assert_eq!(args(&c), ["/lib/Benchy_2026-12-10/Benchy.3mf"]);
    }

    #[test]
    fn prusa_gets_single_instance_flag() {
        let file = Path::new("/lib/A/Teil.stl");
        let args = |c: &Command| {
            c.get_args()
                .map(|a| a.to_string_lossy().into_owned())
                .collect::<Vec<_>>()
        };
        let mut sl = s("prusa");
        sl.launch = LaunchKind::Direct;
        sl.path = PathBuf::from("/usr/bin/prusa-slicer");
        assert_eq!(
            args(&command_for(&sl, file)),
            ["--single-instance", "/lib/A/Teil.stl"]
        );
        sl.launch = LaunchKind::Flatpak;
        sl.path = PathBuf::from("com.prusa3d.PrusaSlicer");
        assert_eq!(
            args(&command_for(&sl, file)),
            [
                "run",
                "com.prusa3d.PrusaSlicer",
                "--single-instance",
                "/lib/A/Teil.stl"
            ]
        );
        // Eigener Slicer, der PrusaSlicer ist
        let custom = SlicerInfo {
            id: "custom-1".into(),
            name: "Prusa Alpha".into(),
            path: PathBuf::from("/Applications/PrusaSlicer-3.0.0-alpha15.app"),
            launch: LaunchKind::MacOpenApp,
            detected: false,
        };
        assert!(is_prusa(&custom));
        assert!(!is_prusa(&s("bambu")));
        let c = macos::prusa_forward_command(
            Path::new("/A.app/Contents/MacOS/PrusaSlicer"),
            file.as_os_str(),
        );
        assert_eq!(args(&c), ["--single-instance", "/lib/A/Teil.stl"]);
    }

    #[test]
    fn custom_slicers_and_launch_kind() {
        let custom = vec![
            CustomSlicer {
                id: "custom-1".into(),
                name: "Cura".into(),
                path: PathBuf::from("/Applications/UltiMaker Cura.app"),
            },
            CustomSlicer {
                id: "custom-2".into(),
                name: "SuperSlicer".into(),
                path: PathBuf::from("/opt/superslicer/superslicer"),
            },
        ];
        let all = all_slicers(vec![s("bambu")], &custom);
        assert_eq!(all.len(), 3);
        assert_eq!(all[1].launch, LaunchKind::MacOpenApp);
        assert_eq!(all[2].launch, LaunchKind::Direct);
        assert!(!all[2].detected);
    }

    #[cfg(unix)]
    #[test]
    fn launch_starts_program_with_file_without_waiting() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let marker = dir.path().join("marker.txt");
        let script = dir.path().join("fake-slicer");
        std::fs::write(
            &script,
            format!("#!/bin/sh\nprintf '%s' \"$1\" > '{}'\n", marker.display()),
        )
        .unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        let slicer = SlicerInfo {
            id: "custom-x".into(),
            name: "Fake".into(),
            path: script,
            launch: LaunchKind::Direct,
            detected: false,
        };
        let file = dir.path().join("Projekt mit Leerzeichen/Benchy.3mf");
        launch(&slicer, &file).unwrap();
        // Großzügig warten: macOS prüft ein frisch erzeugtes Skript beim ersten
        // Start, das kann unter Last mehrere Sekunden dauern.
        for _ in 0..200 {
            if marker.exists() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        assert_eq!(
            std::fs::read_to_string(&marker).unwrap(),
            file.to_string_lossy()
        );

        let missing = SlicerInfo {
            path: dir.path().join("gibt-es-nicht"),
            ..slicer
        };
        assert!(matches!(
            launch(&missing, &file),
            Err(SlicerError::Launch { .. })
        ));
    }

    #[test]
    fn validate_custom_path_checks_existence() {
        let dir = tempfile::tempdir().unwrap();
        let bin = dir.path().join("slicer");
        std::fs::write(&bin, b"#!/bin/sh").unwrap();
        assert!(validate_custom_path(&bin).is_ok());
        assert!(validate_custom_path(&dir.path().join("fehlt")).is_err());
        let app = dir.path().join("Slicer.app");
        std::fs::create_dir(&app).unwrap();
        assert!(validate_custom_path(&app).is_ok());
    }
}

#[cfg(test)]
mod real_system {
    /// Nur zur Kontrolle auf dem Entwicklungsrechner: `cargo test print_detected -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn print_detected() {
        for s in super::detect(&super::RealFs) {
            eprintln!(
                "{} | {} | {:?} | {}",
                s.id,
                s.name,
                s.launch,
                s.path.display()
            );
        }
    }

    /// Startet echt einen erkannten Slicer mit einer Datei (manueller Test):
    /// `PV_SLICER=orca PV_FILE=/pfad/Teil.3mf cargo test launch_real -- --ignored`
    #[test]
    #[ignore]
    fn launch_real() {
        let id = std::env::var("PV_SLICER").unwrap();
        let file = std::path::PathBuf::from(std::env::var("PV_FILE").unwrap());
        let list = super::detect(&super::RealFs);
        let slicer = list.iter().find(|s| s.id == id).unwrap();
        super::launch(slicer, &file).unwrap();
        // Prusa reicht die Datei aus einem Hintergrund-Thread nach, der bis
        // zum Programmstart wartet – so lange muss der Testprozess leben.
        let wait = if super::is_prusa(slicer) { 30 } else { 3 };
        std::thread::sleep(std::time::Duration::from_secs(wait));
    }
}
