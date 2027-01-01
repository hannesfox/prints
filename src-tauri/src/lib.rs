//! Prints – Bibliothek für 3D-Druckdateien.

pub mod commands;
pub mod config;
pub mod db;
pub mod error;
pub mod formats;
pub mod library;
pub mod search;
pub mod slicer;
pub mod state;
pub mod tasks;
pub mod thumbnails;
pub mod tray;
pub mod vcs;
pub mod watcher;

use tauri::{Manager, WindowEvent};
use tauri_plugin_log::{Target, TargetKind};

use crate::state::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // Muss das erste Plugin sein: Ein zweiter Start (z. B. Klick aufs Symbol,
        // während Prints im Tray läuft) holt nur das vorhandene Fenster nach vorn.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            tray::show_main_window(app);
        }))
        .plugin(
            tauri_plugin_log::Builder::new()
                .targets([
                    Target::new(TargetKind::Stdout),
                    Target::new(TargetKind::LogDir {
                        file_name: Some("prints".into()),
                    }),
                    Target::new(TargetKind::Webview),
                ])
                .level(log::LevelFilter::Info)
                .build(),
        )
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .setup(|app| {
            let settings = config::load(app.handle());
            let state = AppState::new(settings);
            state.open_configured_library();
            app.manage(state);
            tasks::on_library_opened(app.handle());
            tasks::ensure_watcher(app.handle());
            tasks::spawn_maintenance(app.handle());
            // Ohne Tray-Symbol läuft die App normal weiter (z. B. Linux ohne AppIndicator).
            if let Err(e) = tray::setup(app.handle()) {
                tracing::warn!(error = %e, "Tray-Symbol nicht verfügbar");
            }
            Ok(())
        })
        .on_window_event(|window, event| match event {
            WindowEvent::Focused(true) => tasks::on_focus(window.app_handle()),
            WindowEvent::CloseRequested { api, .. } => {
                let app = window.app_handle();
                let keep = app
                    .state::<AppState>()
                    .settings()
                    .map(|s| s.close_to_tray)
                    .unwrap_or(false);
                // Nur verstecken, wenn es ein Tray-Symbol gibt, über das man zurückkommt.
                if keep && app.tray_by_id(tray::TRAY_ID).is_some() {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_settings,
            commands::update_settings,
            commands::set_library_path,
            commands::get_library_status,
            commands::preview_library,
            commands::list_projects,
            commands::get_thumbnail_path,
            commands::get_project,
            commands::get_version_meta,
            commands::read_model_bytes,
            commands::read_model_mesh,
            commands::read_toolpath,
            commands::get_statistics,
            commands::forget_missing_file,
            commands::list_thumbnail_jobs,
            commands::save_rendered_thumbnail,
            commands::report_thumbnail_failed,
            commands::list_slicers,
            commands::add_custom_slicer,
            commands::remove_slicer,
            commands::open_in_slicer,
            commands::open_version_in_slicer,
            commands::reveal_in_file_manager,
            commands::search,
            commands::list_tags,
            commands::list_facets,
            commands::set_favorite,
            commands::set_notes,
            commands::set_tags,
            commands::start_import,
            commands::rescan_library,
            commands::list_versions,
            commands::restore_version,
            commands::export_version,
            commands::set_version_label,
            commands::compare_versions,
            commands::history_storage_stats,
            commands::run_gc,
            commands::verify_library,
            commands::rename_project,
            commands::delete_project,
            commands::list_ignored_folders,
            commands::unignore_folder,
            commands::adopt_working_copy,
            commands::open_logs,
            commands::list_smart_albums,
            commands::create_smart_album,
            commands::update_smart_album,
            commands::delete_smart_album,
            commands::find_duplicates,
            commands::import_dropped,
            commands::create_backup,
            commands::rename_library,
            commands::forget_library,
            commands::list_trash,
            commands::restore_project,
            commands::purge_project,
            commands::empty_trash,
            commands::split_version,
            commands::set_cover_file,
            commands::set_cover_image,
            commands::set_ui_language,
        ])
        .build(tauri::generate_context!())
        // Ohne laufende Tauri-Runtime kann die App nicht sinnvoll weiterarbeiten.
        .expect("Fehler beim Starten von Prints")
        .run(|_app, _event| {
            // macOS: Klick aufs Dock-Symbol holt das versteckte Fenster zurück.
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Reopen { .. } = _event {
                tray::show_main_window(_app);
            }
        });
}
