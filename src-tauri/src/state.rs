//! Globaler App-Zustand: Einstellungen + aktuell geöffnete Bibliothek.
//! Ohne Tauri testbar; das Speichern der Einstellungen übernimmt die Command-Schicht.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant};

use serde::Serialize;

use crate::config::{Settings, SettingsPatch};
use crate::error::AppError;
use crate::library::{importer, LibraryError, LibraryLayout, LibraryService};
use crate::slicer::{self, CustomSlicer, Fs, SlicerInfo};
use crate::watcher::WatcherHandle;

/// Vorschau vor dem Import (Ersteinrichtung / Ordnerwechsel).
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ImportPreview {
    pub library_path: String,
    /// Anzahl unterstützter Dateien im Ordner.
    pub file_count: u64,
    /// Gab es schon eine `.printvault`-Bibliothek in diesem Ordner?
    pub existing_library: bool,
    pub project_count: u64,
}

/// Zustand der Bibliothek für die UI.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LibraryStatus {
    pub library_path: Option<String>,
    pub library_id: Option<String>,
    pub project_count: u64,
    /// Fehlermeldung, falls die konfigurierte Bibliothek nicht geöffnet werden konnte.
    pub error: Option<String>,
}

pub struct AppState {
    settings: Mutex<Settings>,
    library: RwLock<Option<Arc<LibraryService>>>,
    open_error: Mutex<Option<String>>,
    importing: Arc<AtomicBool>,
    watcher: Mutex<Option<WatcherHandle>>,
    last_focus_rescan: Mutex<Option<Instant>>,
    analysis_running: AtomicBool,
    analysis_again: AtomicBool,
    /// Zwischengespeicherte Slicer-Erkennung
    detected_slicers: Mutex<Option<Vec<SlicerInfo>>>,
    /// Vom Frontend aufgelöste Oberflächensprache (`de` / `en`) für das Tray-Menü
    ui_language: Mutex<String>,
    /// Tray-Menü muss neu aufgebaut werden (gebündelt, siehe `tray::refresh_soon`)
    pub(crate) tray_dirty: AtomicBool,
}

/// Markiert einen laufenden Import; gibt die Sperre beim Verwerfen frei.
pub struct ImportGuard(Arc<AtomicBool>);

impl Drop for ImportGuard {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

fn poisoned() -> AppError {
    AppError::Internal("Zustand nach einem früheren Fehler blockiert".into())
}

impl AppState {
    pub fn new(settings: Settings) -> Self {
        Self {
            settings: Mutex::new(settings),
            library: RwLock::new(None),
            open_error: Mutex::new(None),
            importing: Arc::new(AtomicBool::new(false)),
            watcher: Mutex::new(None),
            last_focus_rescan: Mutex::new(None),
            analysis_running: AtomicBool::new(false),
            analysis_again: AtomicBool::new(false),
            detected_slicers: Mutex::new(None),
            ui_language: Mutex::new("de".into()),
            tray_dirty: AtomicBool::new(false),
        }
    }

    pub fn ui_language(&self) -> String {
        self.ui_language
            .lock()
            .map(|l| l.clone())
            .unwrap_or_else(|_| "de".into())
    }

    /// Nur Sprachen aus `tray::LANGUAGES` – alles andere fällt auf Deutsch zurück.
    pub fn set_ui_language(&self, lang: &str) -> Result<(), AppError> {
        let lang = if crate::tray::LANGUAGES.contains(&lang) {
            lang
        } else {
            "de"
        };
        *self.ui_language.lock().map_err(|_| poisoned())? = lang.into();
        Ok(())
    }

    /// Merkt Ordner und Zeitpunkt der letzten erfolgreichen Sicherung.
    pub fn record_backup(&self, dir: &Path) -> Result<Settings, AppError> {
        let mut s = self.settings.lock().map_err(|_| poisoned())?;
        s.backup_dir = Some(dir.to_path_buf());
        s.last_backup_at = Some(crate::vcs::now_iso());
        Ok(s.clone())
    }

    /// Öffnet beim Start die zuletzt verwendete Bibliothek. Fehler werden gemerkt
    /// und über `status()` an die UI gemeldet, brechen den Start aber nicht ab.
    pub fn open_configured_library(&self) {
        let path = match self.settings() {
            Ok(s) => s.library_path,
            Err(_) => None,
        };
        let Some(path) = path else { return };
        let max_versions = self
            .settings()
            .map(|s| s.max_versions_per_file)
            .unwrap_or(0);
        let result = LibraryService::open(&path);
        let subfolders = self
            .settings()
            .map(|s| s.import_subfolders_as_projects)
            .unwrap_or(true);
        if let Ok(lib) = &result {
            lib.set_max_versions_per_file(max_versions);
            lib.set_subfolders_as_projects(subfolders);
        }
        let (lib, err) = match result {
            Ok(lib) => (Some(Arc::new(lib)), None),
            Err(e) => {
                tracing::error!(path = %path.display(), error = %e, "Bibliothek konnte nicht geöffnet werden");
                (None, Some(e.to_string()))
            }
        };
        if let Ok(mut slot) = self.library.write() {
            *slot = lib;
        }
        if let Ok(mut slot) = self.open_error.lock() {
            *slot = err;
        }
    }

    /// Setzt (oder beendet mit `None`) den laufenden Watcher.
    pub fn set_watcher(&self, handle: Option<WatcherHandle>) {
        if let Ok(mut slot) = self.watcher.lock() {
            *slot = handle; // altes Handle wird verworfen → Überwachung endet
        }
    }

    pub fn watcher_running(&self) -> bool {
        self.watcher.lock().map(|w| w.is_some()).unwrap_or(false)
    }

    /// Re-Scan beim Fokussieren höchstens alle `min` (true = jetzt fällig).
    pub fn focus_rescan_due(&self, min: Duration) -> bool {
        let Ok(mut last) = self.last_focus_rescan.lock() else {
            return false;
        };
        let due = last.is_none_or(|t| t.elapsed() >= min);
        if due {
            *last = Some(Instant::now());
        }
        due
    }

    // ── Slicer ───────────────────────────────────────────────────────────

    /// Erkannte + eigene Slicer. `refresh` erzwingt eine neue Erkennung.
    pub fn slicers(&self, fs: &dyn Fs, refresh: bool) -> Result<Vec<SlicerInfo>, AppError> {
        let detected = {
            let mut cache = self.detected_slicers.lock().map_err(|_| poisoned())?;
            if refresh || cache.is_none() {
                *cache = Some(slicer::detect(fs));
            }
            cache.clone().unwrap_or_default()
        };
        Ok(slicer::all_slicers(
            detected,
            &self.settings()?.custom_slicers,
        ))
    }

    /// Fügt einen eigenen Slicer hinzu (Pfad wird geprüft).
    pub fn add_custom_slicer(
        &self,
        path: &Path,
        name: &str,
    ) -> Result<(SlicerInfo, Settings), AppError> {
        slicer::validate_custom_path(path)?;
        let name = match name.trim() {
            "" => path
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| path_string(path)),
            n => n.to_string(),
        };
        let custom = CustomSlicer {
            id: format!("custom-{}", uuid::Uuid::new_v4()),
            name,
            path: path.to_path_buf(),
        };
        let settings = {
            let mut s = self.settings.lock().map_err(|_| poisoned())?;
            s.custom_slicers.push(custom.clone());
            s.clone()
        };
        let info = slicer::all_slicers(Vec::new(), &[custom]).remove(0);
        Ok((info, settings))
    }

    /// Entfernt einen eigenen Slicer (erkannte lassen sich nicht entfernen).
    pub fn remove_slicer(&self, id: &str) -> Result<Settings, AppError> {
        let mut s = self.settings.lock().map_err(|_| poisoned())?;
        s.custom_slicers.retain(|c| c.id != id);
        s.default_slicers.retain(|_, v| v != id);
        Ok(s.clone())
    }

    /// Öffnet `file` im passenden Slicer.
    pub fn launch_slicer(
        &self,
        fs: &dyn Fs,
        file: &Path,
        kind: &str,
        slicer_id: Option<&str>,
    ) -> Result<(), AppError> {
        let list = self.slicers(fs, false)?;
        let defaults = self.settings()?.default_slicers;
        let chosen = slicer::resolve(&list, &defaults, kind, slicer_id)?;
        slicer::launch(chosen, file)?;
        Ok(())
    }

    /// Fordert einen Analyse-Durchlauf an. `true` = der Aufrufer soll den
    /// Worker starten (es läuft noch keiner).
    pub fn request_analysis(&self) -> bool {
        self.analysis_again.store(true, Ordering::SeqCst);
        !self.analysis_running.swap(true, Ordering::SeqCst)
    }

    /// Vom Worker vor jeder Runde: gibt es (noch) Anforderungen?
    pub fn take_analysis_request(&self) -> bool {
        self.analysis_again.swap(false, Ordering::SeqCst)
    }

    /// Worker beendet. `true` = inzwischen kam eine Anforderung, neu starten.
    pub fn finish_analysis(&self) -> bool {
        self.analysis_running.store(false, Ordering::SeqCst);
        self.analysis_again.load(Ordering::SeqCst)
            && !self.analysis_running.swap(true, Ordering::SeqCst)
    }

    /// Vorschau für einen Ordnerwechsel – ändert nichts.
    pub fn preview_library(&self, path: &Path) -> Result<ImportPreview, AppError> {
        if !path.is_dir() {
            return Err(LibraryError::NotADirectory(path.to_path_buf()).into());
        }
        let layout = LibraryLayout::new(path);
        Ok(ImportPreview {
            library_path: path_string(path),
            file_count: importer::count_candidates(path),
            existing_library: layout.exists(),
            project_count: 0,
        })
    }

    /// Nur ein Import gleichzeitig.
    pub fn begin_import(&self) -> Result<ImportGuard, AppError> {
        if self.importing.swap(true, Ordering::SeqCst) {
            return Err(AppError::ImportRunning);
        }
        Ok(ImportGuard(self.importing.clone()))
    }

    pub fn settings(&self) -> Result<Settings, AppError> {
        Ok(self.settings.lock().map_err(|_| poisoned())?.clone())
    }

    pub fn update_settings(&self, patch: SettingsPatch) -> Result<Settings, AppError> {
        let settings = {
            let mut s = self.settings.lock().map_err(|_| poisoned())?;
            s.apply(patch);
            s.clone()
        };
        if let Ok(lib) = self.library() {
            lib.set_max_versions_per_file(settings.max_versions_per_file);
            lib.set_subfolders_as_projects(settings.import_subfolders_as_projects);
        }
        Ok(settings)
    }

    pub fn library(&self) -> Result<Arc<LibraryService>, AppError> {
        self.library
            .read()
            .map_err(|_| poisoned())?
            .clone()
            .ok_or(AppError::NoLibrary)
    }

    /// Öffnet den Ordner als Bibliothek, ersetzt die bisherige und merkt den Pfad
    /// in den Einstellungen. Der Import selbst startet hier noch nicht.
    pub fn set_library_path(
        &self,
        path: &Path,
        create_if_missing: bool,
    ) -> Result<(ImportPreview, Settings), AppError> {
        // Alte Bibliothek nicht mehr überwachen.
        self.set_watcher(None);
        if create_if_missing && !path.exists() {
            std::fs::create_dir_all(path).map_err(|source| LibraryError::Io {
                path: path.to_path_buf(),
                source,
            })?;
        }
        let existing_library = LibraryLayout::new(path).exists();
        let lib = LibraryService::open(path)?;
        let current = self.settings()?;
        lib.set_max_versions_per_file(current.max_versions_per_file);
        lib.set_subfolders_as_projects(current.import_subfolders_as_projects);
        let preview = ImportPreview {
            library_path: path_string(lib.root()),
            file_count: importer::count_candidates(lib.root()),
            existing_library,
            project_count: lib.project_count()?,
        };

        *self.library.write().map_err(|_| poisoned())? = Some(Arc::new(lib));
        *self.open_error.lock().map_err(|_| poisoned())? = None;
        let settings = {
            let mut s = self.settings.lock().map_err(|_| poisoned())?;
            s.library_path = Some(PathBuf::from(path));
            s.clone()
        };
        Ok((preview, settings))
    }

    pub fn status(&self) -> Result<LibraryStatus, AppError> {
        let error = self.open_error.lock().map_err(|_| poisoned())?.clone();
        match self.library() {
            Ok(lib) => Ok(LibraryStatus {
                library_path: Some(path_string(lib.root())),
                library_id: Some(lib.info().library_id.clone()),
                project_count: lib.project_count()?,
                error,
            }),
            Err(AppError::NoLibrary) => Ok(LibraryStatus {
                library_path: self.settings()?.library_path.as_deref().map(path_string),
                library_id: None,
                project_count: 0,
                error,
            }),
            Err(e) => Err(e),
        }
    }
}

fn path_string(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn set_library_path_opens_and_counts() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("Benchy.3mf"), b"x").unwrap();
        let state = AppState::new(Settings::default());
        assert!(matches!(state.library(), Err(AppError::NoLibrary)));

        let (preview, settings) = state.set_library_path(dir.path(), false).unwrap();
        assert_eq!(preview.file_count, 1);
        assert!(!preview.existing_library);
        assert_eq!(settings.library_path.as_deref(), Some(dir.path()));
        assert!(state.library().is_ok());

        let (again, _) = state.set_library_path(dir.path(), false).unwrap();
        assert!(again.existing_library);
    }

    #[test]
    fn set_library_path_creates_folder_only_when_asked() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("3D-Druck");
        let state = AppState::new(Settings::default());
        assert!(state.set_library_path(&target, false).is_err());
        assert!(!target.exists());
        state.set_library_path(&target, true).unwrap();
        assert!(target.join(".printvault/library.db").is_file());
    }

    #[test]
    fn preview_has_no_side_effects() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("a.stl"), b"x").unwrap();
        let state = AppState::new(Settings::default());
        let p = state.preview_library(dir.path()).unwrap();
        assert_eq!(p.file_count, 1);
        assert!(!dir.path().join(".printvault").exists());
        assert!(state.preview_library(&dir.path().join("weg")).is_err());
    }

    #[test]
    fn custom_slicers_are_added_and_removed_with_their_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let bin = dir.path().join("superslicer");
        fs::write(&bin, b"x").unwrap();
        let state = AppState::new(Settings::default());
        let (info, settings) = state.add_custom_slicer(&bin, "  ").unwrap();
        assert_eq!(info.name, "superslicer");
        assert!(!info.detected);
        assert_eq!(settings.custom_slicers.len(), 1);
        state
            .update_settings(crate::config::SettingsPatch {
                default_slicers: Some(
                    [
                        ("stl".to_string(), info.id.clone()),
                        ("gcode".to_string(), "x".into()),
                    ]
                    .into(),
                ),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(
            state.settings().unwrap().default_slicers.len(),
            1,
            "unbekannte Typen verworfen"
        );
        let fs = crate::slicer::tests::MockFs::default();
        assert_eq!(state.slicers(&fs, true).unwrap().len(), 1);
        let s = state.remove_slicer(&info.id).unwrap();
        assert!(s.custom_slicers.is_empty() && s.default_slicers.is_empty());
        assert!(state
            .add_custom_slicer(&dir.path().join("fehlt"), "x")
            .is_err());
    }

    #[test]
    fn analysis_requests_are_coalesced() {
        let state = AppState::new(Settings::default());
        assert!(state.request_analysis(), "erster startet den Worker");
        assert!(!state.request_analysis(), "zweiter wird nur vorgemerkt");
        assert!(state.take_analysis_request());
        assert!(!state.take_analysis_request());
        assert!(!state.finish_analysis());
        assert!(state.request_analysis());
        assert!(state.take_analysis_request());
        state.request_analysis(); // kommt während der Arbeit
        assert!(state.finish_analysis(), "neu starten");
    }

    #[test]
    fn focus_rescan_is_throttled() {
        let state = AppState::new(Settings::default());
        assert!(state.focus_rescan_due(Duration::from_secs(60)));
        assert!(!state.focus_rescan_due(Duration::from_secs(60)));
        assert!(state.focus_rescan_due(Duration::ZERO));
    }

    #[test]
    fn only_one_import_at_a_time() {
        let state = AppState::new(Settings::default());
        let guard = state.begin_import().unwrap();
        assert!(matches!(state.begin_import(), Err(AppError::ImportRunning)));
        drop(guard);
        assert!(state.begin_import().is_ok());
    }

    #[test]
    fn configured_library_that_vanished_reports_error() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings {
            library_path: Some(dir.path().join("weg")),
            ..Settings::default()
        };
        let state = AppState::new(settings);
        state.open_configured_library();
        let status = state.status().unwrap();
        assert!(status.error.is_some());
        assert!(status.library_id.is_none());
    }
}
