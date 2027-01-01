//! Dateiüberwachung & automatisches Einsortieren (CLAUDE.md, Abschnitt 8).
//!
//! `notify` (rekursiv, Debounce) → ein einziger Worker-Thread → `Processor`.
//! Der Processor ist ohne Tauri testbar und liefert `WatchOutcome`s; die
//! Tauri-Schicht (`tasks.rs`) macht daraus Events/Toasts.

pub mod stability;
pub mod suppress;

use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use chrono::Local;
use notify_debouncer_full::notify::{
    self, EventKindMask, PollWatcher, RecommendedWatcher, RecursiveMode,
};
use notify_debouncer_full::{
    new_debouncer_opt, Config, DebounceEventResult, Debouncer, NoCache, RecommendedCache,
};
use walkdir::WalkDir;

use self::stability::{wait_until_stable, StabilityConfig, Unstable};
use crate::formats;
use crate::library::importer::Known;
use crate::library::{LibraryError, LibraryService, INTERNAL_DIR};
use crate::vcs::{VcsError, VersionSource};

pub const MSG_ADDED: &str = "Hinzugefügt";
pub const MSG_SAVED: &str = "Gespeichert aus Slicer";

/// Ergebnis der Verarbeitung eines Pfads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WatchOutcome {
    /// Fall A (neu) / Fall D (neuer Unterordner)
    NewProject {
        project_id: String,
        name: String,
    },
    /// Fall A (bekannter Name) / Fall B
    NewVersion {
        project_id: String,
        file_name: String,
        number: u32,
        /// Fall A: Versions-ID, wenn nur der Dateiname zugeordnet hat
        matched_version_id: Option<String>,
    },
    /// Fall C
    NewFile {
        project_id: String,
        file_name: String,
    },
    /// Fall D: Projektordner umbenannt
    ProjectMoved {
        project_id: String,
        folder_name: String,
    },
    /// Etwas am Projekt hat sich geändert (z. B. Datei gelöscht)
    Changed {
        project_id: String,
    },
    Failed {
        path: String,
        message: String,
    },
}

#[derive(Debug, Clone)]
pub struct WatchConfig {
    pub debounce: Duration,
    pub stability: StabilityConfig,
    /// Wartezeiten zwischen erneuten Versuchen bei gesperrten Dateien (Windows).
    pub retry_delays: Vec<Duration>,
    /// Abfrageintervall des Polling-Watchers (Fallback).
    pub poll_interval: Duration,
}

impl Default for WatchConfig {
    fn default() -> Self {
        Self {
            debounce: Duration::from_millis(1500),
            stability: StabilityConfig::default(),
            // Summe ≈ 30 s
            retry_delays: [1, 2, 4, 8, 15].map(Duration::from_secs).to_vec(),
            poll_interval: Duration::from_secs(5),
        }
    }
}

/// Wo liegt ein Pfad innerhalb der Bibliothek?
#[derive(Debug, Clone, PartialEq, Eq)]
struct Target {
    /// Oberster Unterordner (None = direkt im Hauptordner)
    top: Option<String>,
    /// Pfad unterhalb von `top` bzw. Dateiname, mit `/`
    rel: String,
}

/// Teile des Pfads relativ zur Bibliothek. None für interne/versteckte Pfade
/// oder Pfade außerhalb.
fn relative_parts(root: &Path, path: &Path) -> Option<Vec<String>> {
    let rel = path.strip_prefix(root).ok()?;
    let mut parts = Vec::new();
    for c in rel.components() {
        let Component::Normal(os) = c else {
            return None;
        };
        let s = os.to_str()?;
        if s == INTERNAL_DIR || formats::is_ignored_name(s) {
            return None;
        }
        parts.push(s.to_string());
    }
    (!parts.is_empty()).then_some(parts)
}

fn target_of(parts: &[String]) -> Target {
    match parts {
        [name] => Target {
            top: None,
            rel: name.clone(),
        },
        [top, rest @ ..] => Target {
            top: Some(top.clone()),
            rel: rest.join("/"),
        },
        [] => Target {
            top: None,
            rel: String::new(),
        },
    }
}

/// Schneller Filter im notify-Callback (Datenbank-Schreibvorgänge in `.printvault`!).
pub fn is_relevant(root: &Path, path: &Path) -> bool {
    relative_parts(root, path).is_some()
}

fn is_io(e: &LibraryError) -> bool {
    matches!(
        e,
        LibraryError::Io { .. } | LibraryError::Vcs(VcsError::Io { .. })
    )
}

/// Verarbeitet Pfad-Stapel. Ohne Tauri testbar.
pub struct Processor {
    lib: Arc<LibraryService>,
    cfg: WatchConfig,
}

impl Processor {
    pub fn new(lib: Arc<LibraryService>, cfg: WatchConfig) -> Self {
        Self { lib, cfg }
    }

    pub fn process(&self, paths: Vec<PathBuf>) -> Vec<WatchOutcome> {
        let mut out = Vec::new();
        let _op = match self.lib.begin_operation() {
            Ok(g) => g,
            Err(e) => {
                out.push(WatchOutcome::Failed {
                    path: String::new(),
                    message: e.to_string(),
                });
                return out;
            }
        };
        let root = self.lib.root().to_path_buf();

        // 1. Ausweiten (Ordner → enthaltene Dateien), filtern, eigene Schreibvorgänge verwerfen.
        let mut files = BTreeSet::new();
        let mut gone = BTreeSet::new();
        for path in paths {
            if relative_parts(&root, &path).is_none() || self.lib.suppress().is_suppressed(&path) {
                continue;
            }
            if path.is_dir() {
                for e in WalkDir::new(&path).into_iter().filter_entry(|e| {
                    e.depth() == 0 || !formats::is_ignored_name(&e.file_name().to_string_lossy())
                }) {
                    let Ok(e) = e else { continue };
                    if e.file_type().is_file() && formats::is_candidate(e.path()) {
                        files.insert(e.path().to_path_buf());
                    }
                }
            } else if path.is_file() {
                if formats::is_candidate(&path) {
                    files.insert(path);
                }
            } else {
                gone.insert(path);
            }
        }

        let known = match Known::load(&self.lib) {
            Ok(k) => k,
            Err(e) => {
                out.push(WatchOutcome::Failed {
                    path: String::new(),
                    message: e.to_string(),
                });
                return out;
            }
        };

        // 2. Verschwundene Pfade: betroffenes Projekt neu anzeigen (Fall D, „fehlt“).
        for path in gone {
            if let Some(parts) = relative_parts(&root, &path) {
                if let Some((id, _)) = known.projects.get(&parts[0].to_lowercase()) {
                    out.push(WatchOutcome::Changed {
                        project_id: id.clone(),
                    });
                }
            }
        }

        // 3. Stabilitätsprüfung für alle Dateien gemeinsam.
        let checked = wait_until_stable(files.into_iter().collect(), self.cfg.stability);
        for (path, why) in checked.unstable {
            if let Unstable::TimedOut(reason) = why {
                out.push(WatchOutcome::Failed {
                    path: display(&root, &path),
                    message: reason,
                });
            }
        }

        // 4. Einzeln verarbeiten. `known` wird nach jedem Schritt neu geladen,
        //    damit z. B. ein gerade übernommener Ordner bekannt ist.
        let mut known = known;
        for path in checked.stable {
            if !path.exists() || self.lib.suppress().is_suppressed(&path) {
                continue;
            }
            let Some(parts) = relative_parts(&root, &path) else {
                continue;
            };
            match self.handle_file(&known, &path, &target_of(&parts)) {
                Ok(mut results) => out.append(&mut results),
                Err(e) => out.push(WatchOutcome::Failed {
                    path: display(&root, &path),
                    message: e.to_string(),
                }),
            }
            if let Ok(k) = Known::load(&self.lib) {
                known = k;
            }
        }
        out
    }

    fn handle_file(
        &self,
        known: &Known,
        path: &Path,
        t: &Target,
    ) -> Result<Vec<WatchOutcome>, LibraryError> {
        let lib = &self.lib;
        let mut out = Vec::new();

        if t.top
            .as_ref()
            .is_some_and(|top| known.ignored.contains(&top.to_lowercase()))
        {
            return Ok(out);
        }
        let project = match &t.top {
            None => None,
            Some(top) => match known.projects.get(&top.to_lowercase()) {
                Some(p) => Some(p.clone()),
                None => {
                    // Fall D: umbenannter Projektordner?
                    if let Some(id) = lib.reconcile_moved_folder(top, &t.rel, path)? {
                        out.push(WatchOutcome::ProjectMoved {
                            project_id: id.clone(),
                            folder_name: top.clone(),
                        });
                        Some((id, top.clone()))
                    } else if lib.subfolders_as_projects() {
                        // Fall D: neuer Unterordner von außen → wie Import.
                        let id = lib.adopt_project_folder(top, &crate::vcs::now_iso())?;
                        out.push(WatchOutcome::NewProject {
                            project_id: id.clone(),
                            name: top.clone(),
                        });
                        Some((id, top.clone()))
                    } else {
                        None
                    }
                }
            },
        };

        if let Some((project_id, folder)) = project {
            let key = (project_id.clone(), t.rel.to_lowercase());
            if let Some(file) = known.files.get(&key) {
                // Fall B
                let res = lib.sync_working_copy(&file.file_id, VersionSource::Watch, MSG_SAVED)?;
                if res.is_created() {
                    out.push(WatchOutcome::NewVersion {
                        project_id,
                        file_name: file.file_name.clone(),
                        number: res.version().number,
                        matched_version_id: None,
                    });
                }
            } else {
                // Fall C
                lib.add_file_to_project(
                    &project_id,
                    &folder,
                    &t.rel,
                    VersionSource::Watch,
                    MSG_ADDED,
                )?;
                let new_project = out
                    .iter()
                    .any(|o| matches!(o, WatchOutcome::NewProject { .. }));
                if !new_project {
                    out.push(WatchOutcome::NewFile {
                        project_id,
                        file_name: t.rel.clone(),
                    });
                }
            }
            return Ok(out);
        }

        // Fall A: lose Datei im Hauptordner (oder Unterordner bei ausgeschalteter Option).
        let file_name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        if t.top.is_none() {
            if let Some(file) = known.match_loose(&file_name) {
                let res = self.retry(|| {
                    lib.adopt_loose_into_file(path, &file.file_id, VersionSource::Watch, MSG_SAVED)
                })?;
                out.push(if res.is_created() {
                    WatchOutcome::NewVersion {
                        project_id: file.project_id.clone(),
                        file_name: file.file_name.clone(),
                        number: res.version().number,
                        matched_version_id: Some(res.version().id.clone()),
                    }
                } else {
                    WatchOutcome::Changed {
                        project_id: file.project_id.clone(),
                    }
                });
                return Ok(out);
            }
        }
        let today = Local::now().date_naive();
        let created = self.retry(|| {
            lib.create_project_from_loose(
                path,
                today,
                &crate::vcs::now_iso(),
                VersionSource::Watch,
                MSG_ADDED,
            )
        })?;
        out.push(WatchOutcome::NewProject {
            project_id: created.project_id,
            name: created.name,
        });
        Ok(out)
    }

    /// Gesperrte Dateien (Slicer hält sie offen): mit Backoff erneut versuchen.
    fn retry<T>(&self, mut f: impl FnMut() -> Result<T, LibraryError>) -> Result<T, LibraryError> {
        let mut delays = self.cfg.retry_delays.iter();
        loop {
            match f() {
                Err(e) if is_io(&e) => match delays.next() {
                    Some(d) => {
                        tracing::info!(error = %e, wait = ?d, "Datei gesperrt, neuer Versuch");
                        std::thread::sleep(*d);
                    }
                    None => return Err(e),
                },
                other => return other,
            }
        }
    }
}

fn display(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .components()
        .map(|c| c.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

// ── Laufzeit ─────────────────────────────────────────────────────────────

/// Meldungen des Watchers an die Anwendung.
#[derive(Debug, Clone)]
pub enum WatchSignal {
    Batch(Vec<WatchOutcome>),
    Error(String),
    /// Natives Watching nicht möglich, Polling aktiv.
    PollingFallback(String),
}

enum Msg {
    Paths(Vec<PathBuf>),
    Error(String),
}

enum ActiveDebouncer {
    Native(#[allow(dead_code)] Debouncer<RecommendedWatcher, RecommendedCache>),
    Poll(#[allow(dead_code)] Debouncer<PollWatcher, NoCache>),
}

/// Laufender Watcher. Verwerfen (oder `stop`) beendet die Überwachung.
pub struct WatcherHandle {
    _debouncer: ActiveDebouncer,
    stopped: Arc<AtomicBool>,
    polling: bool,
}

impl WatcherHandle {
    pub fn is_polling(&self) -> bool {
        self.polling
    }

    /// Flag, das andere Hintergrundaufgaben (z. B. periodischer Re-Scan) beendet.
    pub fn stop_flag(&self) -> Arc<AtomicBool> {
        self.stopped.clone()
    }
}

impl Drop for WatcherHandle {
    fn drop(&mut self) {
        self.stopped.store(true, Ordering::SeqCst);
    }
}

/// Startet die Überwachung der Bibliothek. `sink` wird aus dem Worker-Thread aufgerufen.
pub fn start(
    lib: Arc<LibraryService>,
    cfg: WatchConfig,
    sink: impl Fn(WatchSignal) + Send + Sync + 'static,
) -> Result<WatcherHandle, notify::Error> {
    let root = lib.root().to_path_buf();
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<Msg>();
    let stopped = Arc::new(AtomicBool::new(false));
    let sink = Arc::new(sink);

    let handler = {
        let root = root.clone();
        move |res: DebounceEventResult| match res {
            Ok(events) => {
                let paths: Vec<PathBuf> = events
                    .into_iter()
                    .flat_map(|e| e.event.paths)
                    .filter(|p| is_relevant(&root, p))
                    .collect();
                if !paths.is_empty() {
                    let _ = tx.send(Msg::Paths(paths));
                }
            }
            Err(errors) => {
                for e in errors {
                    let _ = tx.send(Msg::Error(e.to_string()));
                }
            }
        }
    };

    let debounce_cfg = Config::default().with_timeout(cfg.debounce);
    let (debouncer, polling) = match new_debouncer_opt::<_, RecommendedWatcher, RecommendedCache>(
        debounce_cfg.clone(),
        handler.clone(),
        RecommendedCache::new(),
    )
    .and_then(|mut d| d.watch(&root, RecursiveMode::Recursive).map(|_| d))
    {
        Ok(d) => (ActiveDebouncer::Native(d), false),
        Err(e) => {
            // z. B. Linux: inotify-Limit (max_user_watches) erreicht.
            tracing::warn!(error = %e, "Natives Watching nicht möglich, wechsle auf Polling");
            let notify_cfg = notify::Config::default()
                .with_poll_interval(cfg.poll_interval)
                .with_event_kinds(EventKindMask::CORE);
            let mut d = new_debouncer_opt::<_, PollWatcher, NoCache>(
                debounce_cfg.with_notify_config(notify_cfg),
                handler,
                NoCache::new(),
            )?;
            d.watch(&root, RecursiveMode::Recursive)?;
            sink(WatchSignal::PollingFallback(e.to_string()));
            (ActiveDebouncer::Poll(d), true)
        }
    };

    let processor = Processor::new(lib, cfg);
    let stop_c = stopped.clone();
    let sink_c = sink.clone();
    std::thread::Builder::new()
        .name("prints-watcher".into())
        .spawn(move || {
            while let Some(msg) = rx.blocking_recv() {
                if stop_c.load(Ordering::SeqCst) {
                    break;
                }
                // Alles Wartende zu einem Stapel zusammenfassen.
                let mut paths = Vec::new();
                let mut push = |m: Msg| match m {
                    Msg::Paths(p) => paths.extend(p),
                    Msg::Error(e) => sink_c(WatchSignal::Error(e)),
                };
                push(msg);
                while let Ok(m) = rx.try_recv() {
                    push(m);
                }
                if paths.is_empty() {
                    continue;
                }
                let outcomes = processor.process(paths);
                if !outcomes.is_empty() && !stop_c.load(Ordering::SeqCst) {
                    sink_c(WatchSignal::Batch(outcomes));
                }
            }
            tracing::info!("Watcher beendet");
        })
        .map_err(|e| notify::Error::generic(&e.to_string()))?;

    tracing::info!(root = %root.display(), polling, "Watcher gestartet");
    Ok(WatcherHandle {
        _debouncer: debouncer,
        stopped,
        polling,
    })
}

#[cfg(test)]
mod tests;
