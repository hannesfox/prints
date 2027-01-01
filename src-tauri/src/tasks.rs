//! Hintergrundaufgaben mit Events ans Frontend: Import, Watcher, Re-Scans.

use std::collections::BTreeSet;
use std::path::Path;
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::error::AppError;
use crate::library::backup::BackupReport;
use crate::library::importer::{self, ImportIssue, ImportOptions, ImportReport};
use crate::library::{LibraryError, LibraryService};
use crate::state::AppState;
use crate::watcher::{self, WatchConfig, WatchOutcome, WatchSignal};

pub const EVT_IMPORT_PROGRESS: &str = "import://progress";
pub const EVT_IMPORT_FINISHED: &str = "import://finished";
pub const EVT_LIBRARY_CHANGED: &str = "library://changed";
pub const EVT_NEW_VERSION: &str = "library://new-version";
pub const EVT_NEW_PROJECT: &str = "library://new-project";
pub const EVT_WATCHER_ERROR: &str = "watcher://error";
pub const EVT_THUMBNAIL_READY: &str = "thumbnails://ready";
pub const EVT_THUMBNAIL_NEEDED: &str = "thumbnails://needed";
pub const EVT_BACKUP_PROGRESS: &str = "backup://progress";
pub const EVT_BACKUP_FINISHED: &str = "backup://finished";
pub const EVT_BACKUP_FAILED: &str = "backup://failed";

/// Versionen pro Analyse-Runde.
const ANALYSIS_BATCH: usize = 16;

/// Höchstens so oft Fortschritt senden.
const PROGRESS_INTERVAL: Duration = Duration::from_millis(100);
/// Wie oft geprüft wird, ob ein periodischer Re-Scan fällig ist.
const RESCAN_TICK: Duration = Duration::from_secs(30);
/// Re-Scan beim Fokussieren höchstens so oft.
const FOCUS_RESCAN_MIN: Duration = Duration::from_secs(60);

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryChanged {
    pub project_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct NewVersion<'a> {
    project_id: &'a str,
    file_name: &'a str,
    number: u32,
    /// Gesetzt, wenn eine lose Datei nur über den Namen zugeordnet wurde.
    /// Die Oberfläche bietet dann „Als eigenes Projekt ablegen“ an.
    matched_version_id: Option<&'a str>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct NewProject<'a> {
    project_id: &'a str,
    name: &'a str,
}

#[derive(Debug, Clone, Serialize)]
struct WatcherError {
    message: String,
}

pub fn emit_library_changed(app: &AppHandle, project_ids: Vec<String>) {
    emit_changed(app, project_ids);
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ThumbnailReady<'a> {
    version_id: &'a str,
}

pub fn emit_thumbnail_ready(app: &AppHandle, version_id: &str) {
    let _ = app.emit(EVT_THUMBNAIL_READY, ThumbnailReady { version_id });
}

fn emit_changed(app: &AppHandle, project_ids: Vec<String>) {
    let _ = app.emit(EVT_LIBRARY_CHANGED, LibraryChanged { project_ids });
    crate::tray::refresh_soon(app);
}

// ── Import ───────────────────────────────────────────────────────────────

/// Startet Import/Re-Scan im Hintergrund und kehrt sofort zurück.
pub fn spawn_import(
    app: &AppHandle,
    state: &AppState,
    options: ImportOptions,
) -> Result<(), AppError> {
    let guard = state.begin_import()?;
    let lib = state.library()?;
    let handle = app.clone();

    tauri::async_runtime::spawn(async move {
        let emitter = handle.clone();
        let result = tauri::async_runtime::spawn_blocking(move || {
            let _guard = guard;
            let mut last: Option<Instant> = None;
            importer::run_import(&lib, options, &mut |p| {
                let due = last.is_none_or(|t| t.elapsed() >= PROGRESS_INTERVAL);
                if due || p.done == p.total {
                    let _ = emitter.emit(EVT_IMPORT_PROGRESS, p);
                    last = Some(Instant::now());
                }
            })
        })
        .await;

        let report = match result {
            Ok(Ok(report)) => report,
            Ok(Err(e)) => failed(e.to_string()),
            Err(e) => failed(e.to_string()),
        };
        emit_changed(&handle, report.project_ids.clone());
        let _ = handle.emit(EVT_IMPORT_FINISHED, report);
        kick_analysis(&handle);
        // Nach dem (ersten) Import mit der Überwachung beginnen.
        ensure_watcher(&handle);
    });
    Ok(())
}

fn failed(message: String) -> ImportReport {
    tracing::error!(%message, "Import abgebrochen");
    ImportReport {
        errors: vec![ImportIssue {
            path: String::new(),
            message,
        }],
        ..Default::default()
    }
}

/// Stiller Re-Scan (periodisch / beim Fokussieren): keine Fortschritts-Events,
/// frisch geänderte Dateien bleiben dem Watcher überlassen.
pub fn quiet_rescan(app: &AppHandle) {
    let state = app.state::<AppState>();
    let Ok(guard) = state.begin_import() else {
        return; // läuft schon etwas
    };
    let (Ok(lib), Ok(settings)) = (state.library(), state.settings()) else {
        return;
    };
    let options = ImportOptions {
        subfolders_as_projects: settings.import_subfolders_as_projects,
        skip_recent: true,
    };
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let _guard = guard;
        match importer::run_import(&lib, options, &mut |_| {}) {
            Ok(r) => {
                if r.imported + r.updated > 0 {
                    emit_changed(&handle, r.project_ids);
                    kick_analysis(&handle);
                }
                for e in r.errors {
                    tracing::warn!(path = %e.path, message = %e.message, "Re-Scan: Datei nicht übernommen");
                }
            }
            Err(e) => tracing::warn!(error = %e, "Re-Scan fehlgeschlagen"),
        }
    });
}

/// Fenster hat den Fokus bekommen.
pub fn on_focus(app: &AppHandle) {
    let state = app.state::<AppState>();
    if state.watcher_running() && state.focus_rescan_due(FOCUS_RESCAN_MIN) {
        quiet_rescan(app);
    }
}

// ── Watcher ──────────────────────────────────────────────────────────────

/// Startet den Watcher, falls die Ersteinrichtung abgeschlossen ist, eine
/// Bibliothek offen ist und noch keiner läuft.
pub fn ensure_watcher(app: &AppHandle) {
    let state = app.state::<AppState>();
    let ready = state
        .settings()
        .map(|s| s.onboarding_completed)
        .unwrap_or(false);
    if !ready || state.watcher_running() {
        return;
    }
    let Ok(lib) = state.library() else { return };
    let handle = app.clone();
    match watcher::start(lib, WatchConfig::default(), move |sig| {
        emit_signal(&handle, sig)
    }) {
        Ok(h) => {
            let stop = h.stop_flag();
            state.set_watcher(Some(h));
            spawn_periodic_rescan(app.clone(), stop);
        }
        Err(e) => {
            tracing::error!(error = %e, "Watcher konnte nicht gestartet werden");
            let _ = app.emit(
                EVT_WATCHER_ERROR,
                WatcherError {
                    message: format!("Dateiüberwachung nicht möglich: {e}"),
                },
            );
        }
    }
}

fn spawn_periodic_rescan(app: AppHandle, stop: std::sync::Arc<std::sync::atomic::AtomicBool>) {
    use std::sync::atomic::Ordering;
    tauri::async_runtime::spawn(async move {
        let mut last = Instant::now();
        loop {
            tokio::time::sleep(RESCAN_TICK).await;
            if stop.load(Ordering::SeqCst) {
                break;
            }
            let minutes = app
                .state::<AppState>()
                .settings()
                .map(|s| s.rescan_interval_minutes)
                .unwrap_or(0);
            if minutes > 0 && last.elapsed() >= Duration::from_secs(u64::from(minutes) * 60) {
                quiet_rescan(&app);
                last = Instant::now();
            }
        }
    });
}

// ── Wartung: automatische Sicherung, abgelaufene Projekte ────────────────

/// Abstand der Prüfungen; die erste kommt kurz nach dem Start.
const MAINTENANCE_TICK: Duration = Duration::from_secs(60);
/// Nach einer fehlgeschlagenen Sicherung (z. B. Laufwerk fehlt) so lange warten.
const BACKUP_RETRY: Duration = Duration::from_secs(60 * 60);
const PURGE_INTERVAL: Duration = Duration::from_secs(60 * 60);

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct BackupFailed {
    code: &'static str,
    message: String,
}

/// Sichert die Bibliothek und merkt Zeitpunkt und Datei. Überzählige
/// automatische Sicherungen werden danach gelöscht.
pub fn run_backup(
    app: &AppHandle,
    lib: &LibraryService,
    dir: &Path,
    auto: bool,
) -> Result<BackupReport, AppError> {
    let mut last: Option<Instant> = None;
    let report = lib.create_backup(dir, |p| {
        // Automatische Sicherungen laufen still im Hintergrund.
        if !auto
            && (p.done == p.total || last.is_none_or(|t| t.elapsed() >= Duration::from_millis(150)))
        {
            last = Some(Instant::now());
            let _ = app.emit(EVT_BACKUP_PROGRESS, p);
        }
    })?;
    let file = Path::new(&report.path);
    let (settings, surplus) =
        app.state::<AppState>()
            .record_backup(&lib.info().library_id, dir, auto.then_some(file))?;
    crate::config::save(app, &settings)?;
    for old in surplus {
        match std::fs::remove_file(&old) {
            Ok(()) => tracing::info!(path = %old.display(), "Alte automatische Sicherung gelöscht"),
            Err(e) => {
                tracing::warn!(path = %old.display(), error = %e, "Alte Sicherung nicht gelöscht")
            }
        }
    }
    Ok(report)
}

/// Läuft, solange die App läuft (einmal beim Start aufrufen).
pub fn spawn_maintenance(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        // (Bibliotheks-ID, Zeitpunkt) des letzten Fehlschlags
        let mut failed: Option<(String, Instant)> = None;
        let mut purged: Option<(String, Instant)> = None;
        loop {
            tokio::time::sleep(MAINTENANCE_TICK).await;
            let state = app.state::<AppState>();
            let Ok(lib) = state.library() else { continue };
            let id = lib.info().library_id.clone();
            let recent = |last: &Option<(String, Instant)>, wait: Duration| {
                last.as_ref()
                    .is_some_and(|(l, t)| *l == id && t.elapsed() < wait)
            };

            if !recent(&purged, PURGE_INTERVAL) {
                purged = Some((id.clone(), Instant::now()));
                let lib = lib.clone();
                let n = tauri::async_runtime::spawn_blocking(move || {
                    lib.purge_expired(chrono::Utc::now())
                })
                .await;
                match n {
                    Ok(Ok(n)) if n > 0 => emit_changed(&app, Vec::new()),
                    Ok(Err(e)) => tracing::warn!(error = %e, "Papierkorb nicht geprüft"),
                    _ => {}
                }
            }

            if recent(&failed, BACKUP_RETRY) {
                continue;
            }
            let Some((lib, dir)) = state.auto_backup_due(chrono::Utc::now()) else {
                continue;
            };
            let handle = app.clone();
            let result =
                tauri::async_runtime::spawn_blocking(move || run_backup(&handle, &lib, &dir, true))
                    .await
                    .unwrap_or_else(|e| Err(AppError::Internal(e.to_string())));
            match result {
                Ok(report) => {
                    failed = None;
                    let _ = app.emit(EVT_BACKUP_FINISHED, report);
                }
                // Gerade läuft eine Sicherung von Hand: nächstes Mal wieder prüfen.
                Err(AppError::Library(LibraryError::BackupRunning)) => {}
                Err(e) => {
                    tracing::warn!(error = %e, "Automatische Sicherung fehlgeschlagen");
                    // Nur beim ersten Mal melden, sonst käme stündlich ein Hinweis.
                    if failed.as_ref().is_none_or(|(l, _)| *l != id) {
                        let _ = app.emit(
                            EVT_BACKUP_FAILED,
                            BackupFailed {
                                code: e.code(),
                                message: e.to_string(),
                            },
                        );
                    }
                    failed = Some((id, Instant::now()));
                }
            }
        }
    });
}

fn emit_signal(app: &AppHandle, signal: WatchSignal) {
    match signal {
        WatchSignal::Batch(outcomes) => {
            let mut changed = BTreeSet::new();
            for o in &outcomes {
                match o {
                    WatchOutcome::NewProject { project_id, name } => {
                        changed.insert(project_id.clone());
                        let _ = app.emit(EVT_NEW_PROJECT, NewProject { project_id, name });
                    }
                    WatchOutcome::NewVersion {
                        project_id,
                        file_name,
                        number,
                        matched_version_id,
                    } => {
                        changed.insert(project_id.clone());
                        let _ = app.emit(
                            EVT_NEW_VERSION,
                            NewVersion {
                                project_id,
                                file_name,
                                number: *number,
                                matched_version_id: matched_version_id.as_deref(),
                            },
                        );
                    }
                    WatchOutcome::NewFile { project_id, .. }
                    | WatchOutcome::ProjectMoved { project_id, .. }
                    | WatchOutcome::Changed { project_id } => {
                        changed.insert(project_id.clone());
                    }
                    WatchOutcome::Failed { path, message } => {
                        tracing::warn!(%path, %message, "Watcher: Datei nicht übernommen");
                        let message = if path.is_empty() {
                            message.clone()
                        } else {
                            format!("{path}: {message}")
                        };
                        let _ = app.emit(EVT_WATCHER_ERROR, WatcherError { message });
                    }
                }
            }
            if !changed.is_empty() {
                emit_changed(app, changed.into_iter().collect());
                kick_analysis(app);
            }
        }
        WatchSignal::Error(message) => {
            tracing::warn!(%message, "Watcher-Fehler");
            let _ = app.emit(EVT_WATCHER_ERROR, WatcherError { message });
        }
        WatchSignal::PollingFallback(reason) => {
            let _ = app.emit(
                EVT_WATCHER_ERROR,
                WatcherError {
                    message: format!(
                        "Die Dateiüberwachung läuft im langsameren Abfragemodus ({reason}). \
                         Unter Linux hilft es, fs.inotify.max_user_watches zu erhöhen."
                    ),
                },
            );
        }
    }
}

// ── Bibliothek geöffnet / Analyse ───────────────────────────────────────

/// Nach dem Öffnen einer Bibliothek: Vorschaubild-Ordner fürs Asset-Protokoll
/// freigeben (nur dieser Ordner) und ausstehende Analysen anstoßen.
pub fn on_library_opened(app: &AppHandle) {
    let state = app.state::<AppState>();
    let Ok(lib) = state.library() else { return };
    for dir in [lib.layout().thumbnails_dir(), lib.layout().covers_dir()] {
        if let Err(e) = app.asset_protocol_scope().allow_directory(&dir, false) {
            tracing::warn!(error = %e, "Vorschaubild-Ordner nicht freigegeben");
        }
    }
    crate::tray::refresh_soon(app);
    if let Err(e) = lib.reset_thumbnail_failures() {
        tracing::warn!(error = %e, "Fehlversuche beim Rendern nicht zurückgesetzt");
    }
    kick_analysis(app);
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ThumbnailEvent<'a> {
    version_id: &'a str,
    project_id: &'a str,
    kind: crate::formats::FileKind,
}

/// Startet den Analyse-Worker (Metadaten + eingebettete Vorschaubilder),
/// falls nicht schon einer läuft; sonst wird nur eine weitere Runde vorgemerkt.
pub fn kick_analysis(app: &AppHandle) {
    if !app.state::<AppState>().request_analysis() {
        return;
    }
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || loop {
        let state = handle.state::<AppState>();
        while state.take_analysis_request() {
            loop {
                // Bibliothek je Runde neu holen (Ordnerwechsel möglich).
                let Ok(lib) = state.library() else { break };
                let batch = match lib.analyze_pending(ANALYSIS_BATCH) {
                    Ok(b) => b,
                    Err(e) => {
                        tracing::warn!(error = %e, "Analyse-Runde fehlgeschlagen");
                        break;
                    }
                };
                if batch.is_empty() {
                    break;
                }
                let mut changed = BTreeSet::new();
                for a in &batch {
                    let ev = ThumbnailEvent {
                        version_id: &a.version_id,
                        project_id: &a.project_id,
                        kind: a.kind,
                    };
                    let name = if a.has_thumbnail {
                        EVT_THUMBNAIL_READY
                    } else {
                        EVT_THUMBNAIL_NEEDED
                    };
                    let _ = handle.emit(name, ev);
                    changed.insert(a.project_id.clone());
                }
                emit_changed(&handle, changed.into_iter().collect());
            }
        }
        if !state.finish_analysis() {
            break;
        }
    });
}
