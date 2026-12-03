//! Boots the Tauri shell, managed application state, recovery mode, and background scheduler.

pub(crate) mod operation;
mod shutdown;
mod state;

use crate::desktop;
use crate::desktop::DesktopServices;
use crate::ipc;
use crate::policy;

use std::sync::Arc;
use tauri::{Emitter, Manager};

pub(crate) use state::{AppState, StartupRecoveryState};

/// Spawns the background search loop once per process; later calls do nothing.
pub(crate) fn start_background_scheduler(app: &tauri::AppHandle) {
    let state = app.state::<AppState>();
    let Some(scheduler) = state.scheduler.clone() else {
        return;
    };
    let status = Arc::clone(&state.scheduler_status);
    let emitter = app.clone();
    app.state::<shutdown::ShutdownState>()
        .start_scheduler_task(|| {
            tracing::info!("Starting background scheduler");
            tauri::async_runtime::spawn(async move {
                let emit = |result: &crate::application::scheduler::ScrapingResult| {
                    let payload = serde_json::json!({
                        "jobs_found": result.jobs_found,
                        "jobs_new": result.jobs_new
                    });
                    let _ = emitter.emit("jobs-updated", payload);
                };
                if scheduler.start(&status, emit).await.is_err() {
                    tracing::error!(
                        "Background scheduler could not recover interrupted source checks"
                    );
                }
            })
        });
}

const fn primary_initialization_allowed(platform_recovery_required: bool) -> bool {
    !platform_recovery_required
}

fn startup_recovery_command_allowed(command: &str) -> bool {
    matches!(
        command,
        "is_first_run"
            | "get_startup_recovery_status"
            | "repair_invalid_startup_config"
            | "repair_local_permissions"
            | "stage_portable_restore"
            | "get_staged_restore_status"
            | "cancel_staged_restore"
            | "generate_feedback_report"
            | "sanitize_feedback_text"
            | "get_feedback_filename"
            | "save_feedback_file"
    )
}

fn command_handler() -> impl Fn(tauri::ipc::Invoke<tauri::Wry>) -> bool + Send + Sync + 'static {
    crate::ipc::jobsentinel_command_handlers!()
}

fn configure_package_smoke_windows(
    windows: &mut [tauri::utils::config::WindowConfig],
    package_smoke: bool,
) {
    if package_smoke {
        for window in windows {
            window.incognito = true;
        }
    }
}

pub(crate) fn run() {
    // Initialize logging with environment filter support
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .with_target(false)
        .with_thread_ids(true)
        .with_file(true)
        .with_line_number(true)
        .init();

    let platform_recovery_required = desktop::initialize().is_err();
    if platform_recovery_required {
        tracing::error!("Platform initialization failed; entering local recovery mode");
    }

    let command_handler = command_handler();
    let mut context = tauri::generate_context!();
    #[cfg(target_os = "macos")]
    let package_smoke = desktop::package_smoke_root().is_some();
    #[cfg(not(target_os = "macos"))]
    let package_smoke = false;
    configure_package_smoke_windows(&mut context.config_mut().app.windows, package_smoke);

    desktop::preserve_main_window_on_close(policy::builder())
        .manage(shutdown::ShutdownState::default())
        .invoke_handler(move |invoke: tauri::ipc::Invoke<tauri::Wry>| {
            if invoke
                .message
                .state_ref()
                .get::<shutdown::ShutdownState>()
                .started()
            {
                invoke.resolver.reject("The application is shutting down.");
                return true;
            }
            if invoke
                .message
                .state_ref()
                .try_get::<Arc<operation::OperationAdmission>>()
                .is_some_and(|gate| gate.closed())
                && !matches!(
                    invoke.message.command(),
                    "get_local_update_status" | "cancel_resume_review" | "cancel_ml_model_download"
                )
            {
                invoke
                    .resolver
                    .reject("Local update preparation is active. Restart JobSentinel to continue.");
                return true;
            }
            let recovery_active = invoke
                .message
                .state_ref()
                .try_get::<StartupRecoveryState>()
                .is_some_and(|state| state.required());
            if recovery_active && !startup_recovery_command_allowed(invoke.message.command()) {
                invoke
                    .resolver
                    .reject("This command is unavailable during local startup recovery.");
                true
            } else {
                command_handler(invoke)
            }
        })
        .setup(move |app| {
            let initialize_recovery = || {
                tauri::async_runtime::block_on(DesktopServices::initialize_recovery()).map_err(
                    |recovery_error| {
                        let message = ipc::errors::user_friendly_error(
                            recovery_error.context(),
                            &recovery_error,
                        );
                        tracing::error!(
                            error = %message,
                            "Failed to initialize local recovery services"
                        );
                        message
                    },
                )
            };
            let (services, startup_failure) = if primary_initialization_allowed(
                platform_recovery_required,
            ) {
                match tauri::async_runtime::block_on(DesktopServices::initialize()) {
                    Ok(services) => (services, None),
                    Err(error) => {
                        let failure = error.kind();
                        let message = ipc::errors::user_friendly_error(error.context(), &error);
                        tracing::error!(error = %message, "Failed to initialize desktop services");
                        (initialize_recovery()?, Some(failure))
                    }
                }
            } else {
                (initialize_recovery()?, None)
            };
            let recovery_required = platform_recovery_required || startup_failure.is_some();
            let is_first_run = services.is_first_run;
            let app_state = AppState::from(services);
            tracing::debug!(
                artifact_root = %desktop::path_label_for_logging(
                    app_state.pack_runtime.artifact_root()
                ),
                "Pack runtime environment bound"
            );
            app.manage(app_state);
            app.manage(Arc::new(operation::OperationAdmission::default()));
            app.manage(ipc::local_update::LocalUpdateState::default());
            app.manage(ipc::native_file_drop::NativeFileDropState::default());
            app.manage(StartupRecoveryState::new(
                platform_recovery_required,
                startup_failure,
            ));

            if !is_first_run && !recovery_required {
                start_background_scheduler(app.handle());
            } else if is_first_run {
                tracing::info!("First run detected, background scheduler will start after setup");
            } else {
                tracing::info!("Local recovery mode active; background scheduler will not start");
            }

            if let Err(error) = desktop::initialize_tray(app) {
                tauri::async_runtime::block_on(
                    app.state::<shutdown::ShutdownState>()
                        .drain(&app.state::<AppState>()),
                );
                return Err(error.into());
            }
            desktop::show_main_window(app.handle());

            tracing::info!("JobSentinel initialized successfully");

            Ok(())
        })
        .build(context)
        .map(|app| app.run(shutdown::handle_event))
        .map_err(|e| {
            eprintln!("Fatal error running Tauri application: {}", e);
            std::process::exit(1);
        })
        .ok();
}

#[cfg(test)]
mod tests {
    use super::{
        configure_package_smoke_windows, primary_initialization_allowed,
        startup_recovery_command_allowed,
    };

    #[test]
    fn startup_recovery_rejects_normal_and_network_commands() {
        assert!(startup_recovery_command_allowed(
            "get_startup_recovery_status"
        ));
        assert!(startup_recovery_command_allowed("stage_portable_restore"));
        assert!(!startup_recovery_command_allowed(
            "stage_dropped_portable_restore"
        ));
        assert!(startup_recovery_command_allowed("generate_feedback_report"));
        assert!(!startup_recovery_command_allowed("run_scraping_cycle"));
        assert!(!startup_recovery_command_allowed("save_config"));
        assert!(!startup_recovery_command_allowed("store_credential"));
    }

    #[test]
    fn platform_failure_skips_primary_storage_initialization() {
        assert!(!primary_initialization_allowed(true));
        assert!(primary_initialization_allowed(false));
    }

    #[test]
    fn package_smoke_marks_every_configured_window_incognito() {
        let mut windows = vec![
            tauri::utils::config::WindowConfig::default(),
            tauri::utils::config::WindowConfig::default(),
        ];

        configure_package_smoke_windows(&mut windows, true);

        assert!(windows.iter().all(|window| window.incognito));
    }

    #[test]
    fn normal_launch_keeps_configured_window_settings() {
        let additional_window = tauri::utils::config::WindowConfig {
            incognito: true,
            ..Default::default()
        };
        let mut windows = vec![
            tauri::utils::config::WindowConfig::default(),
            additional_window,
        ];
        let expected_windows = serde_json::to_value(&windows).unwrap();

        configure_package_smoke_windows(&mut windows, false);

        assert_eq!(serde_json::to_value(&windows).unwrap(), expected_windows);
    }
}
