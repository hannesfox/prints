//! Alle `#[tauri::command]`-Funktionen. Bewusst dünn: Parameter annehmen,
//! Service aufrufen, DTO zurückgeben.

use std::path::PathBuf;

use tauri::{AppHandle, Manager, State};

use crate::config::{self, Settings, SettingsPatch};
use crate::error::AppError;
use crate::state::{AppState, ImportPreview, LibraryStatus};

#[tauri::command]
pub async fn get_settings(state: State<'_, AppState>) -> Result<Settings, AppError> {
    state.settings()
}

#[tauri::command]
pub async fn update_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    patch: SettingsPatch,
) -> Result<Settings, AppError> {
    let settings = state.update_settings(patch)?;
    config::save(&app, &settings)?;
    Ok(settings)
}

#[tauri::command]
pub async fn set_library_path(
    app: AppHandle,
    path: PathBuf,
    create_if_missing: Option<bool>,
) -> Result<ImportPreview, AppError> {
    // Ordner öffnen und Dateien zählen ist blockierende Arbeit.
    let handle = app.clone();
    let (preview, settings) = tauri::async_runtime::spawn_blocking(move || {
        handle
            .state::<AppState>()
            .set_library_path(&path, create_if_missing.unwrap_or(false))
    })
    .await
    .map_err(|e| AppError::Internal(e.to_string()))??;
    config::save(&app, &settings)?;
    Ok(preview)
}

#[tauri::command]
pub async fn get_library_status(state: State<'_, AppState>) -> Result<LibraryStatus, AppError> {
    state.status()
}
