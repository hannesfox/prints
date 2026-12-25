//! Menüleisten-/Tray-Symbol mit „Zuletzt hinzugefügt“.
//!
//! Klick auf ein Projekt holt das Fenster nach vorn und sendet
//! `tray://open-project { projectId }`; das Frontend öffnet die Detailansicht.
//! Mit der Einstellung „Im Hintergrund weiterlaufen“ versteckt das Schließen
//! des Fensters die App nur – die Dateiüberwachung läuft weiter.

use std::sync::atomic::Ordering;
use std::time::Duration;

use serde::Serialize;
use tauri::menu::{Menu, MenuBuilder, MenuItemBuilder, SubmenuBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, Runtime};

use crate::state::AppState;

pub const TRAY_ID: &str = "main";
pub const EVT_OPEN_PROJECT: &str = "tray://open-project";
const RECENT_LIMIT: usize = 8;
const ID_OPEN: &str = "open";
const ID_QUIT: &str = "quit";
const PROJECT_PREFIX: &str = "project:";

/// Texte des Tray-Menüs (das Menü ist nativ, daher nicht aus dem Frontend).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrayTexts {
    pub open: &'static str,
    pub recent: &'static str,
    pub none: &'static str,
    pub quit: &'static str,
}

/// Sprachen des Tray-Menüs (wie `src/i18n/index.ts`).
pub const LANGUAGES: [&str; 13] = [
    "de", "en", "bs", "cs", "es", "fr", "it", "hu", "pl", "pt", "uk", "zh", "ja",
];

const fn tt(
    open: &'static str,
    recent: &'static str,
    none: &'static str,
    quit: &'static str,
) -> TrayTexts {
    TrayTexts {
        open,
        recent,
        none,
        quit,
    }
}

pub fn texts(lang: &str) -> TrayTexts {
    match lang {
        "en" => tt(
            "Open Prints",
            "Recently Added",
            "No projects yet",
            "Quit Prints",
        ),
        "bs" => tt(
            "Otvori Prints",
            "Nedavno dodano",
            "Još nema projekata",
            "Zatvori Prints",
        ),
        "cs" => tt(
            "Otevřít Prints",
            "Nedávno přidané",
            "Zatím žádné projekty",
            "Ukončit Prints",
        ),
        "es" => tt(
            "Abrir Prints",
            "Añadidos recientemente",
            "Aún no hay proyectos",
            "Salir de Prints",
        ),
        "fr" => tt(
            "Ouvrir Prints",
            "Ajoutés récemment",
            "Pas encore de projets",
            "Quitter Prints",
        ),
        "it" => tt(
            "Apri Prints",
            "Aggiunti di recente",
            "Ancora nessun progetto",
            "Esci da Prints",
        ),
        "hu" => tt(
            "Prints megnyitása",
            "Nemrég hozzáadott",
            "Még nincsenek projektek",
            "Kilépés a Printsből",
        ),
        "pl" => tt(
            "Otwórz Prints",
            "Ostatnio dodane",
            "Brak projektów",
            "Zakończ Prints",
        ),
        "pt" => tt(
            "Abrir o Prints",
            "Adicionados recentemente",
            "Ainda não há projetos",
            "Sair do Prints",
        ),
        "uk" => tt(
            "Відкрити Prints",
            "Нещодавно додані",
            "Проєктів ще немає",
            "Завершити Prints",
        ),
        "zh" => tt("打开 Prints", "最近添加", "还没有项目", "退出 Prints"),
        "ja" => tt(
            "Prints を開く",
            "最近追加した項目",
            "まだプロジェクトがありません",
            "Prints を終了",
        ),
        _ => TrayTexts {
            open: "Prints öffnen",
            recent: "Zuletzt hinzugefügt",
            none: "Noch keine Projekte",
            quit: "Prints beenden",
        },
    }
}

/// Menüpunkt-ID → Aktion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrayAction {
    Open,
    Quit,
    Project(String),
}

pub fn parse_action(id: &str) -> Option<TrayAction> {
    match id {
        ID_OPEN => Some(TrayAction::Open),
        ID_QUIT => Some(TrayAction::Quit),
        _ => id
            .strip_prefix(PROJECT_PREFIX)
            .filter(|p| !p.is_empty())
            .map(|p| TrayAction::Project(p.to_string())),
    }
}

/// Lange Projektnamen kürzen (Menüs werden sonst sehr breit).
pub fn menu_label(name: &str) -> String {
    const MAX: usize = 40;
    if name.chars().count() <= MAX {
        name.to_string()
    } else {
        let cut: String = name.chars().take(MAX - 1).collect();
        format!("{}…", cut.trim_end())
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct OpenProject<'a> {
    project_id: &'a str,
}

fn build_menu<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<Menu<R>> {
    let state = app.state::<AppState>();
    let t = texts(&state.ui_language());
    let recent = state
        .library()
        .ok()
        .and_then(|lib| lib.recent_projects(RECENT_LIMIT).ok())
        .unwrap_or_default();

    let mut sub = SubmenuBuilder::new(app, t.recent);
    if recent.is_empty() {
        sub = sub.item(&MenuItemBuilder::new(t.none).enabled(false).build(app)?);
    }
    for p in &recent {
        sub = sub.item(
            &MenuItemBuilder::with_id(format!("{PROJECT_PREFIX}{}", p.id), menu_label(&p.name))
                .build(app)?,
        );
    }
    MenuBuilder::new(app)
        .item(&MenuItemBuilder::with_id(ID_OPEN, t.open).build(app)?)
        .separator()
        .item(&sub.build()?)
        .separator()
        .item(&MenuItemBuilder::with_id(ID_QUIT, t.quit).build(app)?)
        .build()
}

pub fn setup(app: &AppHandle) -> tauri::Result<()> {
    let menu = build_menu(app)?;
    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .menu(&menu)
        .tooltip("Prints")
        // macOS: Menü wie bei allen Menüleisten-Symbolen; sonst Klick = Fenster
        .show_menu_on_left_click(cfg!(target_os = "macos"))
        .on_menu_event(|app, event| handle_action(app, event.id().as_ref()))
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                if !cfg!(target_os = "macos") {
                    show_main_window(tray.app_handle());
                }
            }
        });
    if cfg!(target_os = "macos") {
        builder = builder.icon_templated(tauri::image::Image::from_bytes(include_bytes!(
            "../icons/tray-template.png"
        ))?);
    } else if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(())
}

fn handle_action(app: &AppHandle, id: &str) {
    match parse_action(id) {
        Some(TrayAction::Open) => show_main_window(app),
        Some(TrayAction::Quit) => app.exit(0),
        Some(TrayAction::Project(project_id)) => {
            show_main_window(app);
            let _ = app.emit(
                EVT_OPEN_PROJECT,
                OpenProject {
                    project_id: &project_id,
                },
            );
        }
        None => {}
    }
}

/// Fenster zeigen (auch wenn es versteckt oder minimiert ist) und fokussieren.
pub fn show_main_window(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

/// Menü sofort neu aufbauen (z. B. nach Sprach- oder Bibliothekswechsel).
pub fn refresh(app: &AppHandle) {
    let Some(tray) = app.tray_by_id(TRAY_ID) else {
        return;
    };
    match build_menu(app) {
        Ok(menu) => {
            let _ = tray.set_menu(Some(menu));
        }
        Err(e) => tracing::warn!(error = %e, "Tray-Menü nicht aktualisiert"),
    }
}

/// Viele Änderungen kurz hintereinander (Import) → einmal nach 1 s neu aufbauen.
pub fn refresh_soon(app: &AppHandle) {
    let state = app.state::<AppState>();
    if state.tray_dirty.swap(true, Ordering::SeqCst) {
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_secs(1)).await;
        app.state::<AppState>()
            .tray_dirty
            .store(false, Ordering::SeqCst);
        refresh(&app);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_ids_round_trip() {
        assert_eq!(parse_action("open"), Some(TrayAction::Open));
        assert_eq!(parse_action("quit"), Some(TrayAction::Quit));
        assert_eq!(
            parse_action("project:abc-123"),
            Some(TrayAction::Project("abc-123".into()))
        );
        assert_eq!(parse_action("project:"), None);
        assert_eq!(parse_action("anything"), None);
    }

    #[test]
    fn texts_per_language_with_german_fallback() {
        assert_eq!(texts("en").recent, "Recently Added");
        assert_eq!(texts("de").recent, "Zuletzt hinzugefügt");
        assert_eq!(texts("fr").quit, "Quitter Prints");
        assert_eq!(texts("xx"), texts("de"));
        for lang in LANGUAGES {
            let t = texts(lang);
            assert!(
                !t.open.is_empty()
                    && !t.recent.is_empty()
                    && !t.none.is_empty()
                    && !t.quit.is_empty()
            );
            assert!(lang == "de" || t != texts("de"), "{lang} fehlt");
        }
    }

    #[test]
    fn long_names_are_shortened() {
        assert_eq!(menu_label("Benchy"), "Benchy");
        let long = "Ä".repeat(60);
        let l = menu_label(&long);
        assert_eq!(l.chars().count(), 40);
        assert!(l.ends_with('…'));
    }
}
