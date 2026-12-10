//! Hintergrundaufgaben mit Events ans Frontend.

use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::{AppHandle, Emitter};

use crate::error::AppError;
use crate::library::importer::{self, ImportIssue, ImportOptions, ImportReport};
use crate::state::AppState;

pub const EVT_IMPORT_PROGRESS: &str = "import://progress";
pub const EVT_IMPORT_FINISHED: &str = "import://finished";
pub const EVT_LIBRARY_CHANGED: &str = "library://changed";

/// Höchstens so oft Fortschritt senden.
const PROGRESS_INTERVAL: Duration = Duration::from_millis(100);

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryChanged {
    pub project_ids: Vec<String>,
}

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
        let _ = handle.emit(
            EVT_LIBRARY_CHANGED,
            LibraryChanged {
                project_ids: report.project_ids.clone(),
            },
        );
        let _ = handle.emit(EVT_IMPORT_FINISHED, report);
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
