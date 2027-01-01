//! App-Einstellungen. Liegen nicht in der Bibliothek, sondern im App-Config-Verzeichnis
//! (`tauri-plugin-store`, Datei `settings.json`).

use std::path::{Path, PathBuf};

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::slicer::CustomSlicer;
use tauri::{AppHandle, Runtime};
use tauri_plugin_store::StoreExt;

pub const STORE_FILE: &str = "settings.json";
const STORE_KEY: &str = "settings";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

/// Sicherung von Hand oder nach Zeitplan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum BackupMode {
    #[default]
    Manual,
    Auto,
}

/// Eine der eingerichteten Bibliotheken (z. B. „Privat“, „Firma“).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryEntry {
    pub path: PathBuf,
    pub name: String,
}

/// Sicherungen einer Bibliothek (Schlüssel in den Einstellungen: Bibliotheks-ID).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct LibraryBackups {
    /// Letzte erfolgreiche Sicherung (ISO 8601 UTC)
    pub last_at: Option<String>,
    /// Automatisch angelegte ZIP-Dateien, älteste zuerst. Nur diese werden beim
    /// Ausdünnen gelöscht, von Hand erstellte nie.
    pub auto_files: Vec<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// Absoluter Pfad der geöffneten Bibliothek (nur hier absolut, nie in der DB).
    pub library_path: Option<PathBuf>,
    /// Alle eingerichteten Bibliotheken, die geöffnete eingeschlossen.
    pub libraries: Vec<LibraryEntry>,
    /// Ersteinrichtung abgeschlossen?
    pub onboarding_completed: bool,
    pub theme: Theme,
    /// Maximal N Versionen pro Datei behalten (0 = unbegrenzt).
    pub max_versions_per_file: u32,
    /// Periodischer Re-Scan in Minuten (0 = aus).
    pub rescan_interval_minutes: u32,
    /// Import: Unterordner als Projekte übernehmen.
    pub import_subfolders_as_projects: bool,
    /// Vom Nutzer hinzugefügte Slicer.
    pub custom_slicers: Vec<CustomSlicer>,
    /// Standard-Slicer je Dateityp (`3mf` / `stl` / `step` → Slicer-ID).
    pub default_slicers: BTreeMap<String, String>,
    /// Fenster schließen → App läuft im Menüleisten-/Tray-Symbol weiter
    /// (die Dateiüberwachung bleibt aktiv). Beenden über das Symbol bzw. Cmd+Q.
    pub close_to_tray: bool,
    /// Zuletzt gewählter Ordner für Sicherungen.
    pub backup_dir: Option<PathBuf>,
    /// Bis 0.5.x: Zeitpunkt der letzten Sicherung. Wandert in `library_backups`.
    #[serde(skip_serializing)]
    pub last_backup_at: Option<String>,
    pub backup_mode: BackupMode,
    /// Abstand automatischer Sicherungen in Tagen.
    pub backup_interval_days: u32,
    /// So viele automatische Sicherungen je Bibliothek behalten (0 = alle).
    pub backup_keep: u32,
    pub library_backups: BTreeMap<String, LibraryBackups>,
    /// Währung (ISO 4217) für Materialkosten.
    pub currency: String,
    /// Filamentpreis je Kilogramm (0 = nicht angegeben, keine Kosten anzeigen).
    pub filament_price_per_kg: f64,
    /// Abweichende Preise je Filamenttyp („PETG“ → Preis je kg).
    pub filament_prices: BTreeMap<String, f64>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            library_path: None,
            libraries: Vec::new(),
            onboarding_completed: false,
            theme: Theme::System,
            max_versions_per_file: 0,
            rescan_interval_minutes: 5,
            import_subfolders_as_projects: true,
            custom_slicers: Vec::new(),
            default_slicers: BTreeMap::new(),
            close_to_tray: true,
            backup_dir: None,
            last_backup_at: None,
            backup_mode: BackupMode::Manual,
            backup_interval_days: 7,
            backup_keep: 5,
            library_backups: BTreeMap::new(),
            currency: "EUR".into(),
            filament_price_per_kg: 0.0,
            filament_prices: BTreeMap::new(),
        }
    }
}

/// Teil-Aktualisierung aus dem Frontend. Der Bibliothekspfad wird bewusst
/// nur über `set_library_path` geändert.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsPatch {
    pub onboarding_completed: Option<bool>,
    pub theme: Option<Theme>,
    pub max_versions_per_file: Option<u32>,
    pub rescan_interval_minutes: Option<u32>,
    pub import_subfolders_as_projects: Option<bool>,
    pub default_slicers: Option<BTreeMap<String, String>>,
    pub close_to_tray: Option<bool>,
    pub backup_mode: Option<BackupMode>,
    pub backup_dir: Option<PathBuf>,
    pub backup_interval_days: Option<u32>,
    pub backup_keep: Option<u32>,
    pub currency: Option<String>,
    pub filament_price_per_kg: Option<f64>,
    pub filament_prices: Option<BTreeMap<String, f64>>,
}

/// Anzeigename einer Bibliothek aus ihrem Ordnernamen.
fn folder_label(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.to_string_lossy().into_owned())
}

fn valid_price(p: f64) -> bool {
    p.is_finite() && (0.0..=100_000.0).contains(&p)
}

impl Settings {
    /// Nimmt `path` in die Liste auf, falls noch nicht vorhanden.
    pub fn remember_library(&mut self, path: &Path) {
        if !self.libraries.iter().any(|l| l.path == path) {
            self.libraries.push(LibraryEntry {
                path: path.to_path_buf(),
                name: folder_label(path),
            });
        }
    }

    pub fn apply(&mut self, patch: SettingsPatch) {
        if let Some(v) = patch.onboarding_completed {
            self.onboarding_completed = v;
        }
        if let Some(v) = patch.theme {
            self.theme = v;
        }
        if let Some(v) = patch.max_versions_per_file {
            self.max_versions_per_file = v;
        }
        if let Some(v) = patch.rescan_interval_minutes {
            self.rescan_interval_minutes = v;
        }
        if let Some(v) = patch.import_subfolders_as_projects {
            self.import_subfolders_as_projects = v;
        }
        if let Some(v) = patch.close_to_tray {
            self.close_to_tray = v;
        }
        if let Some(v) = patch.backup_mode {
            self.backup_mode = v;
        }
        if let Some(v) = patch.backup_dir {
            self.backup_dir = Some(v);
        }
        if let Some(v) = patch.backup_interval_days {
            self.backup_interval_days = v.clamp(1, 365);
        }
        if let Some(v) = patch.backup_keep {
            self.backup_keep = v;
        }
        if let Some(v) = patch.currency {
            let v = v.trim().to_ascii_uppercase();
            if v.len() == 3 && v.bytes().all(|b| b.is_ascii_alphabetic()) {
                self.currency = v;
            }
        }
        if let Some(v) = patch.filament_price_per_kg.filter(|v| valid_price(*v)) {
            self.filament_price_per_kg = v;
        }
        if let Some(v) = patch.filament_prices {
            self.filament_prices = v
                .into_iter()
                .map(|(k, p)| (k.trim().to_string(), p))
                .filter(|(k, p)| !k.is_empty() && valid_price(*p))
                .collect();
        }
        if let Some(v) = patch.default_slicers {
            self.default_slicers = v
                .into_iter()
                .filter(|(k, _)| crate::formats::FileKind::parse(k).is_some())
                .collect();
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("Einstellungen konnten nicht gespeichert werden: {0}")]
    Store(#[from] tauri_plugin_store::Error),
    #[error("Einstellungen konnten nicht umgewandelt werden: {0}")]
    Json(#[from] serde_json::Error),
}

/// Lädt die Einstellungen. Fehlende oder kaputte Werte ergeben die Standardwerte.
pub fn load<R: Runtime>(app: &AppHandle<R>) -> Settings {
    let store = match app.store(STORE_FILE) {
        Ok(s) => s,
        Err(e) => {
            tracing::warn!(error = %e, "Einstellungen nicht lesbar, verwende Standardwerte");
            return Settings::default();
        }
    };
    let mut settings: Settings = store
        .get(STORE_KEY)
        .and_then(|v| match serde_json::from_value(v) {
            Ok(s) => Some(s),
            Err(e) => {
                tracing::warn!(error = %e, "Einstellungen ungültig, verwende Standardwerte");
                None
            }
        })
        .unwrap_or_default();
    // Bis 0.5.x gab es nur eine Bibliothek.
    if let Some(path) = settings.library_path.clone() {
        settings.remember_library(&path);
    }
    settings
}

pub fn save<R: Runtime>(app: &AppHandle<R>, settings: &Settings) -> Result<(), ConfigError> {
    let store = app.store(STORE_FILE)?;
    store.set(STORE_KEY, serde_json::to_value(settings)?);
    store.save()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patch_changes_only_given_fields() {
        let mut s = Settings::default();
        s.apply(SettingsPatch {
            theme: Some(Theme::Dark),
            max_versions_per_file: Some(20),
            ..Default::default()
        });
        assert_eq!(s.theme, Theme::Dark);
        assert_eq!(s.max_versions_per_file, 20);
        assert_eq!(s.rescan_interval_minutes, 5);
        assert!(s.import_subfolders_as_projects);
    }

    #[test]
    fn prices_backup_and_libraries_are_validated() {
        let mut s = Settings::default();
        s.apply(SettingsPatch {
            currency: Some(" chf ".into()),
            filament_price_per_kg: Some(f64::NAN),
            filament_prices: Some([("PLA ".into(), 19.5), ("X".into(), -1.0)].into()),
            backup_interval_days: Some(0),
            ..Default::default()
        });
        assert_eq!(s.currency, "CHF");
        assert_eq!(s.filament_price_per_kg, 0.0);
        assert_eq!(s.filament_prices, [("PLA".to_string(), 19.5)].into());
        assert_eq!(s.backup_interval_days, 1);

        s.remember_library(Path::new("/daten/Firma"));
        s.remember_library(Path::new("/daten/Firma"));
        assert_eq!(s.libraries.len(), 1);
        assert_eq!(s.libraries[0].name, "Firma");
    }

    #[test]
    fn missing_fields_fall_back_to_defaults() {
        let s: Settings = serde_json::from_str(r#"{"theme":"light"}"#).unwrap();
        assert_eq!(s.theme, Theme::Light);
        assert_eq!(s.rescan_interval_minutes, 5);
        assert_eq!(s.library_path, None);
        assert!(s.close_to_tray);
        assert_eq!(s.backup_dir, None);
    }

    #[test]
    fn serializes_camel_case() {
        let json = serde_json::to_value(Settings::default()).unwrap();
        assert!(json.get("libraryPath").is_some());
        assert!(json.get("maxVersionsPerFile").is_some());
        assert_eq!(json["theme"], "system");
    }
}
