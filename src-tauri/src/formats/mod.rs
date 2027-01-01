//! Erkennung der unterstützten Dateitypen, Filter für Kandidaten-Dateien und
//! Analyse (Metadaten + eingebettete Vorschaubilder).

pub mod gcode;
pub mod obj;
pub mod step;
pub mod stl;
pub mod threemf;
pub mod threemf_mesh;
pub mod weight;

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

/// Unterstützte 3D-Dateitypen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FileKind {
    #[serde(rename = "3mf")]
    ThreeMf,
    #[serde(rename = "stl")]
    Stl,
    #[serde(rename = "step")]
    Step,
    #[serde(rename = "obj")]
    Obj,
    #[serde(rename = "gcode")]
    Gcode,
}

impl FileKind {
    /// Erkennt den Typ anhand der Endung (Groß-/Kleinschreibung egal).
    pub fn from_path(path: &Path) -> Option<Self> {
        let ext = path.extension()?.to_str()?.to_ascii_lowercase();
        match ext.as_str() {
            "3mf" => Some(Self::ThreeMf),
            "stl" => Some(Self::Stl),
            "step" | "stp" => Some(Self::Step),
            "obj" => Some(Self::Obj),
            "gcode" | "gco" | "bgcode" => Some(Self::Gcode),
            _ => None,
        }
    }

    /// Wert, wie er in der Datenbank (`files.kind`) gespeichert wird.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ThreeMf => "3mf",
            Self::Stl => "stl",
            Self::Step => "step",
            Self::Obj => "obj",
            Self::Gcode => "gcode",
        }
    }
}

/// Ergebnis der Analyse einer Datei.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Analysis {
    /// Normalisierte Metadaten (`print_time_s`, `weight_g`, `printer`, …).
    pub meta: BTreeMap<String, String>,
    /// Eingebettetes Vorschaubild (PNG), falls vorhanden.
    pub thumbnail_png: Option<Vec<u8>>,
}

/// Analysiert eine Datei des angegebenen Typs (best effort).
pub fn analyze(path: &Path, kind: FileKind) -> std::io::Result<Analysis> {
    match kind {
        FileKind::ThreeMf => threemf::analyze(path),
        FileKind::Stl => stl::analyze(path),
        FileKind::Step => step::analyze(path),
        FileKind::Obj => obj::analyze(path),
        FileKind::Gcode => gcode::analyze(path),
    }
}

impl FileKind {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "3mf" => Some(Self::ThreeMf),
            "stl" => Some(Self::Stl),
            "step" => Some(Self::Step),
            "obj" => Some(Self::Obj),
            "gcode" => Some(Self::Gcode),
            _ => None,
        }
    }
}

/// Versteckte, temporäre oder Sperrdateien, die nie importiert werden.
pub fn is_ignored_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    name.starts_with('.')
        || name.starts_with('~')
        || lower.ends_with(".tmp")
        || lower.ends_with(".part")
        || lower.ends_with(".icloud")
}

/// Ist die Datei ein Import-/Watch-Kandidat? Prüft nur den Namen, nicht den Inhalt.
pub fn is_candidate(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
        return false;
    };
    !is_ignored_name(name) && FileKind::from_path(path).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_kinds_case_insensitive() {
        assert_eq!(
            FileKind::from_path(Path::new("Benchy.3MF")),
            Some(FileKind::ThreeMf)
        );
        assert_eq!(FileKind::from_path(Path::new("a.stl")), Some(FileKind::Stl));
        assert_eq!(
            FileKind::from_path(Path::new("a.STP")),
            Some(FileKind::Step)
        );
        assert_eq!(
            FileKind::from_path(Path::new("a.step")),
            Some(FileKind::Step)
        );
        assert_eq!(
            FileKind::from_path(Path::new("a.BGCODE")),
            Some(FileKind::Gcode)
        );
        assert_eq!(FileKind::from_path(Path::new("a.zip")), None);
        assert_eq!(FileKind::from_path(Path::new("stl")), None);
    }

    #[test]
    fn ignores_hidden_and_temp_files() {
        assert!(is_candidate(Path::new("/lib/Benchy.3mf")));
        assert!(!is_candidate(Path::new("/lib/.Benchy.3mf")));
        assert!(!is_candidate(Path::new("/lib/~Benchy.3mf")));
        assert!(!is_candidate(Path::new("/lib/.~lock.Benchy.3mf#")));
        assert!(!is_candidate(Path::new("/lib/Benchy.3mf.tmp")));
        assert!(!is_candidate(Path::new("/lib/Benchy.stl.part")));
        assert!(!is_candidate(Path::new("/lib/.Benchy.3mf.icloud")));
        assert!(!is_candidate(Path::new("/lib/notes.txt")));
    }
}
