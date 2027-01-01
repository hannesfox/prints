//! Alle `#[tauri::command]`-Funktionen. Bewusst dünn: Parameter annehmen,
//! Service aufrufen, DTO zurückgeben.

use std::path::PathBuf;

use tauri::{AppHandle, Manager, State};

use crate::config::{self, Settings, SettingsPatch};
use crate::error::AppError;
use crate::library::albums::SmartAlbum;
use crate::library::backup::BackupReport;
use crate::library::detail::ProjectDetail;
use crate::library::dropin::{DropReport, DroppedProject};
use crate::library::duplicates::DuplicateGroup;
use crate::library::importer::ImportOptions;
use crate::library::manage::{DeleteMode, IgnoredFolder};
use crate::library::projects::{Page, ProjectQuery, ProjectSummary};
use crate::library::rendered::ThumbnailJob;
use crate::library::stats::Statistics;
use crate::library::trash::TrashedProject;
use crate::slicer::{RealFs, SlicerInfo};
use crate::state::{AppState, ImportPreview, LibraryStatus};
use crate::tasks;
use crate::vcs::gc::{GcReport, StorageStats};
use crate::vcs::history::MetaDiff;
use crate::vcs::verify::VerifyReport;
use crate::vcs::VersionInfo;

/// Führt blockierende Bibliotheksarbeit im Thread-Pool aus.
async fn blocking<T, F>(app: &AppHandle, f: F) -> Result<T, AppError>
where
    T: Send + 'static,
    F: FnOnce(&AppState) -> Result<T, AppError> + Send + 'static,
{
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || f(&handle.state::<AppState>()))
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?
}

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
    // z. B. Ersteinrichtung gerade abgeschlossen → Überwachung starten.
    tasks::ensure_watcher(&app);
    Ok(settings)
}

#[tauri::command]
pub async fn set_library_path(
    app: AppHandle,
    path: PathBuf,
    create_if_missing: Option<bool>,
) -> Result<ImportPreview, AppError> {
    // Ordner öffnen und Dateien zählen ist blockierende Arbeit.
    let create = create_if_missing.unwrap_or(false);
    let (preview, settings) = blocking(&app, move |s| s.set_library_path(&path, create)).await?;
    config::save(&app, &settings)?;
    tasks::on_library_opened(&app);
    Ok(preview)
}

/// Vorschau für einen Ordnerwechsel – öffnet nichts und ändert nichts.
#[tauri::command]
pub async fn preview_library(app: AppHandle, path: PathBuf) -> Result<ImportPreview, AppError> {
    blocking(&app, move |s| s.preview_library(&path)).await
}

#[tauri::command]
pub async fn get_library_status(state: State<'_, AppState>) -> Result<LibraryStatus, AppError> {
    state.status()
}

// ── Import ───────────────────────────────────────────────────────────────

/// Startet den Import im Hintergrund (Fortschritt per `import://progress`).
#[tauri::command]
pub async fn start_import(
    app: AppHandle,
    state: State<'_, AppState>,
    options: ImportOptions,
) -> Result<(), AppError> {
    tasks::spawn_import(&app, &state, options)
}

/// „Ordner neu einlesen“ mit den Import-Optionen aus den Einstellungen.
#[tauri::command]
pub async fn rescan_library(app: AppHandle, state: State<'_, AppState>) -> Result<(), AppError> {
    let options = ImportOptions {
        subfolders_as_projects: state.settings()?.import_subfolders_as_projects,
        skip_recent: false,
    };
    tasks::spawn_import(&app, &state, options)
}

// ── Versionen ────────────────────────────────────────────────────────────

#[tauri::command]
pub async fn list_versions(app: AppHandle, file_id: String) -> Result<Vec<VersionInfo>, AppError> {
    blocking(&app, move |s| Ok(s.library()?.list_versions(&file_id)?)).await
}

#[tauri::command]
pub async fn restore_version(app: AppHandle, version_id: String) -> Result<VersionInfo, AppError> {
    let v = blocking(&app, move |s| {
        Ok(s.library()?.restore_version(&version_id)?.version)
    })
    .await?;
    tasks::kick_analysis(&app);
    Ok(v)
}

#[tauri::command]
pub async fn export_version(
    app: AppHandle,
    version_id: String,
    target_path: PathBuf,
) -> Result<(), AppError> {
    blocking(&app, move |s| {
        Ok(s.library()?.export_version(&version_id, &target_path)?)
    })
    .await
}

#[tauri::command]
pub async fn set_version_label(
    app: AppHandle,
    version_id: String,
    label: Option<String>,
) -> Result<(), AppError> {
    blocking(&app, move |s| {
        Ok(s.library()?
            .set_version_label(&version_id, label.as_deref())?)
    })
    .await
}

#[tauri::command]
pub async fn compare_versions(app: AppHandle, a: String, b: String) -> Result<MetaDiff, AppError> {
    blocking(&app, move |s| Ok(s.library()?.compare_versions(&a, &b)?)).await
}

#[tauri::command]
pub async fn history_storage_stats(app: AppHandle) -> Result<StorageStats, AppError> {
    blocking(&app, |s| Ok(s.library()?.storage_stats()?)).await
}

#[tauri::command]
pub async fn run_gc(app: AppHandle) -> Result<GcReport, AppError> {
    blocking(&app, |s| Ok(s.library()?.run_gc()?)).await
}

#[tauri::command]
pub async fn verify_library(app: AppHandle) -> Result<VerifyReport, AppError> {
    blocking(&app, |s| Ok(s.library()?.verify()?)).await
}

// ── Bibliothek ───────────────────────────────────────────────────────────

#[tauri::command]
pub async fn list_projects(
    app: AppHandle,
    query: ProjectQuery,
) -> Result<Page<ProjectSummary>, AppError> {
    blocking(&app, move |s| Ok(s.library()?.list_projects(&query)?)).await
}

#[tauri::command]
pub async fn get_thumbnail_path(
    app: AppHandle,
    version_id: String,
) -> Result<Option<String>, AppError> {
    blocking(&app, move |s| {
        Ok(s.library()?
            .thumbnail_path(&version_id)?
            .map(|p| p.to_string_lossy().into_owned()))
    })
    .await
}

#[tauri::command]
pub async fn get_project(app: AppHandle, id: String) -> Result<ProjectDetail, AppError> {
    blocking(&app, move |s| Ok(s.library()?.get_project(&id)?)).await
}

#[tauri::command]
pub async fn get_version_meta(
    app: AppHandle,
    version_id: String,
) -> Result<std::collections::BTreeMap<String, String>, AppError> {
    blocking(&app, move |s| Ok(s.library()?.version_meta(&version_id)?)).await
}

/// Modelldaten einer Version als Binärantwort (kein JSON-Array).
#[tauri::command]
pub async fn read_model_bytes(
    app: AppHandle,
    version_id: String,
) -> Result<tauri::ipc::Response, AppError> {
    let bytes = blocking(&app, move |s| {
        let path = s.library()?.version_blob_path(&version_id)?;
        std::fs::read(&path).map_err(|e| AppError::Internal(format!("{}: {e}", path.display())))
    })
    .await?;
    Ok(tauri::ipc::Response::new(bytes))
}

/// Versionen, deren Vorschaubild das Frontend rendern soll.
#[tauri::command]
pub async fn list_thumbnail_jobs(
    app: AppHandle,
    limit: Option<u32>,
) -> Result<Vec<ThumbnailJob>, AppError> {
    let limit = limit.unwrap_or(50).clamp(1, 500) as usize;
    blocking(&app, move |s| Ok(s.library()?.thumbnail_jobs(limit)?)).await
}

/// Gerendertes PNG speichern. Binärer Request-Body (kein JSON-Array),
/// die Versions-ID steht im Header `x-version-id`.
#[tauri::command]
pub async fn save_rendered_thumbnail(
    app: AppHandle,
    request: tauri::ipc::Request<'_>,
) -> Result<(), AppError> {
    let tauri::ipc::InvokeBody::Raw(png) = request.body() else {
        return Err(AppError::Internal("Binärdaten erwartet".into()));
    };
    let png = png.clone();
    let version_id = request
        .headers()
        .get("x-version-id")
        .and_then(|v| v.to_str().ok())
        .map(str::to_string)
        .ok_or_else(|| AppError::Internal("Header x-version-id fehlt".into()))?;
    let vid = version_id.clone();
    let projects = blocking(&app, move |s| {
        Ok(s.library()?.save_rendered_thumbnail(&vid, &png)?)
    })
    .await?;
    if !projects.is_empty() {
        tasks::emit_thumbnail_ready(&app, &version_id);
        tasks::emit_library_changed(&app, projects);
    }
    Ok(())
}

/// Rendern ist im Frontend fehlgeschlagen → nicht endlos wiederholen.
#[tauri::command]
pub async fn report_thumbnail_failed(app: AppHandle, version_id: String) -> Result<(), AppError> {
    let projects = blocking(&app, move |s| {
        Ok(s.library()?.mark_thumbnail_failed(&version_id)?)
    })
    .await?;
    tasks::emit_library_changed(&app, projects);
    Ok(())
}

/// 3MF- oder OBJ-Geometrie einer Version, im Backend gelesen (Binärformat, siehe
/// `formats::threemf_mesh::encode`). Viel schneller als im Browser.
#[tauri::command]
pub async fn read_model_mesh(
    app: AppHandle,
    version_id: String,
) -> Result<tauri::ipc::Response, AppError> {
    let bytes = blocking(&app, move |s| {
        let lib = s.library()?;
        let path = lib.version_blob_path(&version_id)?;
        let started = std::time::Instant::now();
        let meshes = match lib.version_kind(&version_id)?.as_str() {
            "obj" => crate::formats::obj::extract(&path),
            _ => crate::formats::threemf_mesh::extract(&path),
        };
        let mut meshes =
            meshes.map_err(|e| AppError::Internal(format!("Modell nicht lesbar: {e}")))?;
        for m in &mut meshes {
            crate::formats::threemf_mesh::crease_normals(
                m,
                crate::formats::threemf_mesh::CREASE_DEG,
            );
        }
        let out = crate::formats::threemf_mesh::encode(&meshes);
        tracing::debug!(
            ms = started.elapsed().as_millis() as u64,
            bytes = out.len(),
            "Geometrie gelesen"
        );
        Ok(out)
    })
    .await?;
    Ok(tauri::ipc::Response::new(bytes))
}

/// Druckbahnen einer G-Code-Version: je Bahnstück sechs f32 (Little Endian),
/// x, y, z für Anfang und Ende.
#[tauri::command]
pub async fn read_toolpath(
    app: AppHandle,
    version_id: String,
) -> Result<tauri::ipc::Response, AppError> {
    let bytes = blocking(&app, move |s| {
        let path = s.library()?.version_blob_path(&version_id)?;
        let lines = crate::formats::gcode::toolpath(&path)
            .map_err(|e| AppError::Internal(format!("G-Code nicht lesbar: {e}")))?;
        Ok(lines
            .iter()
            .flat_map(|v| v.to_le_bytes())
            .collect::<Vec<u8>>())
    })
    .await?;
    Ok(tauri::ipc::Response::new(bytes))
}

#[tauri::command]
pub async fn get_statistics(app: AppHandle) -> Result<Statistics, AppError> {
    blocking(&app, |s| Ok(s.library()?.statistics()?)).await
}

/// Fehlende Datei aus der Bibliothek entfernen (Verlauf bleibt erhalten).
#[tauri::command]
pub async fn forget_missing_file(app: AppHandle, file_id: String) -> Result<(), AppError> {
    let project_id = blocking(&app, move |s| {
        Ok(s.library()?.forget_missing_file(&file_id)?)
    })
    .await?;
    tasks::emit_library_changed(&app, vec![project_id]);
    Ok(())
}

// ── Slicer ───────────────────────────────────────────────────────────────

#[tauri::command]
pub async fn list_slicers(
    app: AppHandle,
    refresh: Option<bool>,
) -> Result<Vec<SlicerInfo>, AppError> {
    blocking(&app, move |s| s.slicers(&RealFs, refresh.unwrap_or(false))).await
}

#[tauri::command]
pub async fn add_custom_slicer(
    app: AppHandle,
    path: PathBuf,
    name: String,
) -> Result<SlicerInfo, AppError> {
    let (info, settings) = blocking(&app, move |s| s.add_custom_slicer(&path, &name)).await?;
    config::save(&app, &settings)?;
    Ok(info)
}

#[tauri::command]
pub async fn remove_slicer(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<(), AppError> {
    let settings = state.remove_slicer(&id)?;
    config::save(&app, &settings)?;
    Ok(())
}

/// Öffnet die Arbeitskopie im Slicer; dort Gespeichertes wird über den Watcher versioniert.
#[tauri::command]
pub async fn open_in_slicer(
    app: AppHandle,
    file_id: String,
    slicer_id: Option<String>,
) -> Result<(), AppError> {
    blocking(&app, move |s| {
        let (path, kind) = s.library()?.file_target(&file_id)?;
        if !path.is_file() {
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            return Err(AppError::WorkingCopyMissing(name));
        }
        s.launch_slicer(&RealFs, &path, &kind, slicer_id.as_deref())
    })
    .await
}

/// Öffnet eine Kopie einer (älteren) Version – Änderungen daran werden nicht versioniert.
#[tauri::command]
pub async fn open_version_in_slicer(
    app: AppHandle,
    version_id: String,
    slicer_id: Option<String>,
) -> Result<(), AppError> {
    blocking(&app, move |s| {
        let lib = s.library()?;
        let kind = lib.version_kind(&version_id)?;
        let copy = lib.preview_copy(&version_id)?;
        s.launch_slicer(&RealFs, &copy, &kind, slicer_id.as_deref())
    })
    .await
}

/// Projektordner bzw. Datei im Explorer/Finder/Dateimanager zeigen.
#[tauri::command]
pub async fn reveal_in_file_manager(
    app: AppHandle,
    project_id: Option<String>,
    file_id: Option<String>,
) -> Result<(), AppError> {
    let path = blocking(&app, move |s| {
        let lib = s.library()?;
        if let Some(file_id) = file_id {
            let (path, _) = lib.file_target(&file_id)?;
            if path.exists() {
                return Ok(path);
            }
            // Fehlt die Datei, wenigstens den Ordner zeigen.
            if let Some(dir) = path.parent().filter(|d| d.is_dir()) {
                return Ok(dir.to_path_buf());
            }
        }
        match project_id {
            Some(id) => Ok(lib.project_folder(&id)?),
            None => Err(AppError::Reveal("Kein Ziel angegeben".into())),
        }
    })
    .await?;
    use tauri_plugin_opener::OpenerExt;
    app.opener()
        .reveal_item_in_dir(&path)
        .map_err(|e| AppError::Reveal(e.to_string()))
}

// ── Suche, Tags, Favoriten, Notizen ─────────────────────────────────────

/// Wie `list_projects` (Freitext + Filter), eigener Name laut Backend-API.
#[tauri::command]
pub async fn search(app: AppHandle, query: ProjectQuery) -> Result<Page<ProjectSummary>, AppError> {
    blocking(&app, move |s| Ok(s.library()?.list_projects(&query)?)).await
}

#[tauri::command]
pub async fn list_tags(app: AppHandle) -> Result<Vec<crate::search::FacetValue>, AppError> {
    blocking(&app, move |s| Ok(s.library()?.list_tags()?)).await
}

#[tauri::command]
pub async fn list_facets(app: AppHandle) -> Result<crate::search::Facets, AppError> {
    blocking(&app, move |s| Ok(s.library()?.facets()?)).await
}

#[tauri::command]
pub async fn set_favorite(app: AppHandle, id: String, favorite: bool) -> Result<(), AppError> {
    let pid = id.clone();
    blocking(&app, move |s| {
        Ok(s.library()?.set_favorite(&id, favorite)?)
    })
    .await?;
    tasks::emit_library_changed(&app, vec![pid]);
    Ok(())
}

#[tauri::command]
pub async fn set_notes(app: AppHandle, id: String, text: String) -> Result<(), AppError> {
    let pid = id.clone();
    blocking(&app, move |s| Ok(s.library()?.set_notes(&id, &text)?)).await?;
    tasks::emit_library_changed(&app, vec![pid]);
    Ok(())
}

#[tauri::command]
pub async fn set_tags(
    app: AppHandle,
    id: String,
    tags: Vec<String>,
) -> Result<Vec<String>, AppError> {
    let pid = id.clone();
    let stored = blocking(&app, move |s| Ok(s.library()?.set_tags(&id, &tags)?)).await?;
    tasks::emit_library_changed(&app, vec![pid]);
    Ok(stored)
}

// ── Projekte verwalten ──────────────────────────────────────────────────

/// Ändert Anzeigename und Ordnername (Datumsteil bleibt). Liefert den neuen Ordnernamen.
#[tauri::command]
pub async fn rename_project(app: AppHandle, id: String, name: String) -> Result<String, AppError> {
    let pid = id.clone();
    let folder = blocking(&app, move |s| {
        Ok(s.library()?.rename_project(&id, &name)?)
    })
    .await?;
    tasks::emit_library_changed(&app, vec![pid]);
    Ok(folder)
}

/// `mode`: `library_only` (Ordner bleibt, wird ignoriert) oder `move_to_trash`.
#[tauri::command]
pub async fn delete_project(app: AppHandle, id: String, mode: DeleteMode) -> Result<(), AppError> {
    let pid = id.clone();
    blocking(&app, move |s| Ok(s.library()?.delete_project(&id, mode)?)).await?;
    tasks::emit_library_changed(&app, vec![pid]);
    Ok(())
}

#[tauri::command]
pub async fn list_ignored_folders(app: AppHandle) -> Result<Vec<IgnoredFolder>, AppError> {
    blocking(&app, |s| Ok(s.library()?.list_ignored_folders()?)).await
}

/// Ordner wieder aufnehmen und gleich einlesen.
#[tauri::command]
pub async fn unignore_folder(app: AppHandle, folder: String) -> Result<(), AppError> {
    blocking(&app, move |s| Ok(s.library()?.unignore_folder(&folder)?)).await?;
    tasks::quiet_rescan(&app);
    Ok(())
}

/// „Bibliothek prüfen“: abweichende Arbeitskopie als neue Version übernehmen.
#[tauri::command]
pub async fn adopt_working_copy(app: AppHandle, file_id: String) -> Result<(), AppError> {
    let pid = blocking(&app, move |s| {
        let lib = s.library()?;
        let outcome = lib.adopt_working_copy(&file_id)?;
        Ok(lib.project_of_file(&outcome.version().file_id)?)
    })
    .await?;
    tasks::emit_library_changed(&app, vec![pid]);
    tasks::kick_analysis(&app);
    Ok(())
}

/// Log-Ordner im Dateimanager öffnen.
#[tauri::command]
pub async fn open_logs(app: AppHandle) -> Result<(), AppError> {
    use tauri_plugin_opener::OpenerExt;
    let dir = app.path().app_log_dir()?;
    std::fs::create_dir_all(&dir).map_err(|e| AppError::Internal(e.to_string()))?;
    app.opener()
        .open_path(dir.to_string_lossy(), None::<&str>)
        .map_err(|e| AppError::Reveal(e.to_string()))
}

// ── Intelligente Alben ──────────────────────────────────────────────────

#[tauri::command]
pub async fn list_smart_albums(app: AppHandle) -> Result<Vec<SmartAlbum>, AppError> {
    blocking(&app, |s| Ok(s.library()?.list_smart_albums()?)).await
}

#[tauri::command]
pub async fn create_smart_album(
    app: AppHandle,
    name: String,
    query: serde_json::Value,
) -> Result<SmartAlbum, AppError> {
    blocking(&app, move |s| {
        Ok(s.library()?.create_smart_album(&name, &query)?)
    })
    .await
}

#[tauri::command]
pub async fn update_smart_album(
    app: AppHandle,
    id: String,
    name: Option<String>,
    query: Option<serde_json::Value>,
) -> Result<(), AppError> {
    blocking(&app, move |s| {
        Ok(s.library()?
            .update_smart_album(&id, name.as_deref(), query.as_ref())?)
    })
    .await
}

#[tauri::command]
pub async fn delete_smart_album(app: AppHandle, id: String) -> Result<(), AppError> {
    blocking(&app, move |s| Ok(s.library()?.delete_smart_album(&id)?)).await
}

// ── Duplikate, Drag & Drop, Sicherung ───────────────────────────────────

#[tauri::command]
pub async fn find_duplicates(app: AppHandle) -> Result<Vec<DuplicateGroup>, AppError> {
    blocking(&app, |s| Ok(s.library()?.find_duplicates()?)).await
}

/// Gezogene Dateien/Ordner übernehmen (kopieren). Mit `project_id` in dieses
/// Projekt, sonst je Datei/Ordner ein neues Projekt.
#[tauri::command]
pub async fn import_dropped(
    app: AppHandle,
    paths: Vec<PathBuf>,
    project_id: Option<String>,
) -> Result<DropReport, AppError> {
    let report = blocking(&app, move |s| {
        Ok(s.library()?.import_dropped(&paths, project_id.as_deref())?)
    })
    .await?;
    if !report.project_ids.is_empty() {
        tasks::emit_library_changed(&app, report.project_ids.clone());
        tasks::kick_analysis(&app);
    }
    Ok(report)
}

/// Sichert die ganze Bibliothek als ZIP nach `target_dir`.
/// Fortschritt per `backup://progress { done, total }` (Bytes).
#[tauri::command]
pub async fn create_backup(app: AppHandle, target_dir: PathBuf) -> Result<BackupReport, AppError> {
    let handle = app.clone();
    blocking(&app, move |s| {
        tasks::run_backup(&handle, &*s.library()?, &target_dir, false)
    })
    .await
}

// ── Mehrere Bibliotheken ────────────────────────────────────────────────

/// Anzeigename einer eingerichteten Bibliothek ändern.
#[tauri::command]
pub async fn rename_library(
    app: AppHandle,
    state: State<'_, AppState>,
    path: PathBuf,
    name: String,
) -> Result<Settings, AppError> {
    let settings = state.rename_library(&path, &name)?;
    config::save(&app, &settings)?;
    Ok(settings)
}

/// Bibliothek aus der Liste nehmen (Ordner und Dateien bleiben unberührt).
#[tauri::command]
pub async fn forget_library(
    app: AppHandle,
    state: State<'_, AppState>,
    path: PathBuf,
) -> Result<Settings, AppError> {
    let settings = state.forget_library(&path)?;
    config::save(&app, &settings)?;
    Ok(settings)
}

// ── Zuletzt gelöscht ────────────────────────────────────────────────────

#[tauri::command]
pub async fn list_trash(app: AppHandle) -> Result<Vec<TrashedProject>, AppError> {
    blocking(&app, |s| Ok(s.library()?.list_trash()?)).await
}

#[tauri::command]
pub async fn restore_project(app: AppHandle, id: String) -> Result<(), AppError> {
    let pid = id.clone();
    blocking(&app, move |s| Ok(s.library()?.restore_project(&id)?)).await?;
    tasks::emit_library_changed(&app, vec![pid]);
    Ok(())
}

/// Endgültig löschen (nur Projekte aus „Zuletzt gelöscht“).
#[tauri::command]
pub async fn purge_project(app: AppHandle, id: String) -> Result<(), AppError> {
    let pid = id.clone();
    blocking(&app, move |s| Ok(s.library()?.purge_project(&id)?)).await?;
    tasks::emit_library_changed(&app, vec![pid]);
    Ok(())
}

#[tauri::command]
pub async fn empty_trash(app: AppHandle) -> Result<u32, AppError> {
    let result = blocking(&app, |s| Ok(s.library()?.empty_trash()?)).await;
    // Auch nach einem Fehler mittendrin ist die Liste eine andere.
    tasks::emit_library_changed(&app, Vec::new());
    result
}

// ── Falsche Zuordnung, Titelbild ────────────────────────────────────────

/// Neueste Version einer Datei herauslösen und als eigenes Projekt ablegen.
#[tauri::command]
pub async fn split_version(app: AppHandle, version_id: String) -> Result<DroppedProject, AppError> {
    let project = blocking(&app, move |s| {
        Ok(s.library()?.split_version(&version_id)?)
    })
    .await?;
    tasks::emit_library_changed(&app, Vec::new());
    tasks::kick_analysis(&app);
    Ok(project)
}

/// Titelbild: Vorschau einer Datei, `None` = automatisch.
#[tauri::command]
pub async fn set_cover_file(
    app: AppHandle,
    project_id: String,
    file_id: Option<String>,
) -> Result<(), AppError> {
    let pid = project_id.clone();
    blocking(&app, move |s| {
        Ok(s.library()?
            .set_cover_file(&project_id, file_id.as_deref())?)
    })
    .await?;
    tasks::emit_library_changed(&app, vec![pid]);
    Ok(())
}

/// Eigenes Foto als Titelbild. Binärer Request-Body, Projekt-ID im Header
/// `x-project-id`.
#[tauri::command]
pub async fn set_cover_image(
    app: AppHandle,
    request: tauri::ipc::Request<'_>,
) -> Result<(), AppError> {
    let tauri::ipc::InvokeBody::Raw(image) = request.body() else {
        return Err(AppError::Internal("Binärdaten erwartet".into()));
    };
    let image = image.clone();
    let project_id = request
        .headers()
        .get("x-project-id")
        .and_then(|v| v.to_str().ok())
        .map(str::to_string)
        .ok_or_else(|| AppError::Internal("Header x-project-id fehlt".into()))?;
    let pid = project_id.clone();
    blocking(&app, move |s| {
        Ok(s.library()?.set_cover_image(&project_id, &image)?)
    })
    .await?;
    tasks::emit_library_changed(&app, vec![pid]);
    Ok(())
}

/// Vom Frontend aufgelöste Oberflächensprache (`de`/`en`) – für das Tray-Menü.
#[tauri::command]
pub async fn set_ui_language(
    app: AppHandle,
    state: State<'_, AppState>,
    language: String,
) -> Result<(), AppError> {
    state.set_ui_language(&language)?;
    crate::tray::refresh(&app);
    Ok(())
}
