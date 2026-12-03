//! Adapts user posting-risk verdicts and reviewed detection settings to Tauri.

use crate::bootstrap::operation::State;
use crate::bootstrap::AppState;
use crate::desktop::path_label_for_logging;
use crate::desktop::GhostConfig;
use crate::ipc::errors::user_friendly_error;
use serde_json::Value;

/// Get current ghost detection configuration
#[tauri::command]
pub(crate) async fn get_ghost_config(state: State<'_, AppState>) -> Result<Value, String> {
    tracing::info!("Command: get_ghost_config");

    // Get from main config, or use default if not present
    let config = state.config.read().await;
    let ghost_config = config
        .ghost_config
        .clone()
        .unwrap_or_else(GhostConfig::default);

    serde_json::to_value(&ghost_config)
        .map_err(|e| user_friendly_error("Failed to serialize ghost config", e))
}

/// Update ghost detection configuration
#[tauri::command]
pub(crate) async fn set_ghost_config(
    config: Value,
    state: State<'_, AppState>,
) -> Result<(), String> {
    tracing::info!("Command: set_ghost_config");

    // Parse GhostConfig from JSON
    let ghost_config: GhostConfig = serde_json::from_value(config)
        .map_err(|e| user_friendly_error("Invalid ghost config", e))?;

    // Validate ranges
    if ghost_config.stale_threshold_days < 1 {
        return Err("stale_threshold_days must be >= 1".to_string());
    }
    if ghost_config.repost_threshold < 1 {
        return Err("repost_threshold must be >= 1".to_string());
    }
    if ghost_config.min_description_length < 50 {
        return Err("min_description_length must be >= 50".to_string());
    }
    if !(0.0..=1.0).contains(&ghost_config.warning_threshold) {
        return Err("warning_threshold must be between 0.0 and 1.0".to_string());
    }
    if !(0.0..=1.0).contains(&ghost_config.hide_threshold) {
        return Err("hide_threshold must be between 0.0 and 1.0".to_string());
    }
    if ghost_config.warning_threshold >= ghost_config.hide_threshold {
        return Err("warning_threshold must be less than hide_threshold".to_string());
    }

    // Load current config
    let config_path = crate::application::config::Config::default_path();
    let mut current_config = if config_path.exists() {
        crate::application::config::Config::load(&config_path).map_err(|e| {
            let message = user_friendly_error("Failed to load configuration", &e);
            tracing::error!(
                config_path = %path_label_for_logging(&config_path),
                error = %message,
                "Failed to load ghost configuration"
            );
            message
        })?
    } else {
        return Err("Configuration not initialized".to_string());
    };

    // Update ghost config
    current_config.ghost_config = Some(ghost_config);

    // Save to file
    current_config.save(&config_path).map_err(|e| {
        let message = user_friendly_error("Failed to save configuration", &e);
        tracing::error!(
            config_path = %path_label_for_logging(&config_path),
            error = %message,
            "Failed to save ghost configuration"
        );
        message
    })?;

    {
        let mut runtime_config = state.config.write().await;
        *runtime_config = current_config;
    }

    tracing::info!("Ghost detection config updated successfully");
    Ok(())
}

/// Reset ghost detection configuration to defaults
#[tauri::command]
pub(crate) async fn reset_ghost_config(state: State<'_, AppState>) -> Result<(), String> {
    tracing::info!("Command: reset_ghost_config");

    // Load current config
    let config_path = crate::application::config::Config::default_path();
    let mut current_config = if config_path.exists() {
        crate::application::config::Config::load(&config_path).map_err(|e| {
            let message = user_friendly_error("Failed to load configuration", &e);
            tracing::error!(
                config_path = %path_label_for_logging(&config_path),
                error = %message,
                "Failed to load ghost configuration"
            );
            message
        })?
    } else {
        return Err("Configuration not initialized".to_string());
    };

    // Reset to default
    current_config.ghost_config = Some(GhostConfig::default());

    // Save to file
    current_config.save(&config_path).map_err(|e| {
        let message = user_friendly_error("Failed to save configuration", &e);
        tracing::error!(
            config_path = %path_label_for_logging(&config_path),
            error = %message,
            "Failed to save ghost configuration"
        );
        message
    })?;

    {
        let mut runtime_config = state.config.write().await;
        *runtime_config = current_config;
    }

    tracing::info!("Ghost detection config reset to defaults");
    Ok(())
}

// ============================================================================
// User Feedback Commands
// ============================================================================

/// Mark a job as real (user confirms it's not a ghost job)
#[tauri::command]
pub(crate) async fn mark_job_as_real(
    job_id: i64,
    state: State<'_, AppState>,
) -> Result<(), String> {
    tracing::info!("Command: mark_job_as_real (job_id: {})", job_id);

    state.database.mark_job_as_real(job_id).await.map_err(|e| {
        let message = user_friendly_error("Failed to update posting feedback", &e);
        tracing::error!(error = %message, "Failed to mark job as real");
        user_friendly_error("Database operation failed", e)
    })
}

/// Mark a job as ghost (user confirms it's a fake/ghost job)
#[tauri::command]
pub(crate) async fn mark_job_as_ghost(
    job_id: i64,
    state: State<'_, AppState>,
) -> Result<(), String> {
    tracing::info!("Command: mark_job_as_ghost (job_id: {})", job_id);

    state.database.mark_job_as_ghost(job_id).await.map_err(|e| {
        let message = user_friendly_error("Failed to update posting feedback", &e);
        tracing::error!(error = %message, "Failed to mark job as ghost");
        user_friendly_error("Database operation failed", e)
    })
}
