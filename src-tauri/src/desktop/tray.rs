//! Owns desktop tray menus, foreground activation, and admitted manual source searches.

use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    App, AppHandle, Emitter, Manager,
};

use crate::bootstrap::{AppState, StartupRecoveryState};
use crate::ipc;

fn tray_search_allowed(recovery: &StartupRecoveryState) -> bool {
    !recovery.required()
}

/// Builds the `jobs-updated` payload the dashboard listens for, matching the background scheduler.
fn jobs_updated_payload(result: &serde_json::Value) -> serde_json::Value {
    serde_json::json!({ "jobs_found": result["jobs_found"], "jobs_new": result["jobs_new"] })
}

pub(crate) fn initialize_tray(app: &App) -> tauri::Result<()> {
    let search_item = MenuItem::with_id(
        app,
        "search",
        "Search Now",
        tray_search_allowed(&app.state::<StartupRecoveryState>()),
        None::<&str>,
    )?;
    let dashboard_item = MenuItem::with_id(app, "dashboard", "Open Dashboard", true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&search_item, &dashboard_item, &quit_item])?;

    let _tray = TrayIconBuilder::new()
        .menu(&menu)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "search" => {
                if !tray_search_allowed(&app.state::<StartupRecoveryState>()) {
                    tracing::info!("Manual tray search unavailable during startup recovery");
                    show_main_window(app);
                    return;
                }
                tracing::info!("Manual job search triggered from tray");
                let app_handle = app.clone();
                tauri::async_runtime::spawn(async move {
                    let admission = app_handle
                        .state::<std::sync::Arc<crate::bootstrap::operation::OperationAdmission>>();
                    let Ok(state) = crate::bootstrap::operation::State::admit(
                        app_handle.state::<AppState>(),
                        &admission,
                    ) else {
                        return;
                    };
                    match ipc::jobs::search_jobs(state).await {
                        Ok(result) => {
                            tracing::info!("Manual search completed successfully");
                            let _ = app_handle.emit("jobs-updated", jobs_updated_payload(&result));
                        }
                        Err(error) => tracing::error!("Manual search failed: {}", error),
                    }
                });
            }
            "dashboard" => {
                tracing::info!("Opening dashboard from tray");
                show_main_window(app);
            }
            "quit" => {
                tracing::info!("Application quit requested from tray");
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main_window(tray.app_handle());
            }
        })
        .build(app)?;

    tracing::info!("System tray initialized successfully");
    Ok(())
}

pub(crate) fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        if let Err(error) = window.show() {
            tracing::warn!("Failed to show window: {}", error);
        }
        if let Err(error) = window.set_focus() {
            tracing::warn!("Failed to focus window: {}", error);
        }
        if let Err(error) = window.unminimize() {
            tracing::warn!("Failed to unminimize window: {}", error);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{application::desktop::DesktopStartupFailureKind, bootstrap::StartupRecoveryState};

    #[test]
    fn tray_search_is_disabled_during_any_startup_recovery() {
        assert!(tray_search_allowed(&StartupRecoveryState::new(false, None)));
        assert!(!tray_search_allowed(&StartupRecoveryState::new(true, None)));
        assert!(!tray_search_allowed(&StartupRecoveryState::new(
            false,
            Some(DesktopStartupFailureKind::Database),
        )));
    }

    #[test]
    fn tray_search_result_maps_to_dashboard_refresh_payload() {
        let result = serde_json::json!({ "success": true, "jobs_found": 12, "jobs_new": 3 });
        assert_eq!(
            jobs_updated_payload(&result),
            serde_json::json!({ "jobs_found": 12, "jobs_new": 3 })
        );
    }
}
