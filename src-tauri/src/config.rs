//! App-Einstellungen. Liegen nicht in der Bibliothek, sondern im App-Config-Verzeichnis
//! (`tauri-plugin-store`, Datei `settings.json`).

use std::path::PathBuf;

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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// Absoluter Pfad des Bibliotheksordners (nur hier absolut, nie in der DB).
    pub library_path: Option<PathBuf>,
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
    /// Zeitpunkt der letzten erfolgreichen Sicherung (ISO 8601 UTC).
    pub last_backup_at: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            library_path: None,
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
}

impl Settings {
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
        if let Some(v) = patch.default_slicers {
            self.default_slicers = v
                .into_iter()
                .filter(|(k, _)| matches!(k.as_str(), "3mf" | "stl" | "step"))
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
    store
        .get(STORE_KEY)
        .and_then(|v| match serde_json::from_value(v) {
            Ok(s) => Some(s),
            Err(e) => {
                tracing::warn!(error = %e, "Einstellungen ungültig, verwende Standardwerte");
                None
            }
        })
        .unwrap_or_default()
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
