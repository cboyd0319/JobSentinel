//! Adapts user posting-risk verdicts and reviewed detection settings to Tauri.

use crate::application::config::Config;
use crate::bootstrap::operation::State;
use crate::bootstrap::AppState;
use crate::desktop::{Database, GhostConfig};
use crate::ipc::config::save_config_to_runtime_and_path;
use crate::ipc::errors::user_friendly_error;
use serde_json::Value;
use std::path::Path;
use tokio::sync::RwLock;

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

    save_ghost_config_to_runtime_and_path(
        ghost_config,
        state.config.as_ref(),
        &Config::default_path(),
        state.database.as_ref(),
    )
    .await
}

/// Reset ghost detection configuration to defaults
#[tauri::command]
pub(crate) async fn reset_ghost_config(state: State<'_, AppState>) -> Result<(), String> {
    tracing::info!("Command: reset_ghost_config");
    save_ghost_config_to_runtime_and_path(
        GhostConfig::default(),
        state.config.as_ref(),
        &Config::default_path(),
        state.database.as_ref(),
    )
    .await
}

/// Saves ghost settings through the shared configuration save path.
async fn save_ghost_config_to_runtime_and_path(
    ghost_config: GhostConfig,
    runtime_config: &RwLock<Config>,
    config_path: &Path,
    database: &Database,
) -> Result<(), String> {
    if !config_path.exists() {
        return Err("Configuration not initialized".to_string());
    }
    let mut config = runtime_config.read().await.clone();
    config.ghost_config = Some(ghost_config);
    let config = serde_json::to_value(&config)
        .map_err(|e| user_friendly_error("Failed to serialize config", e))?;
    save_config_to_runtime_and_path(config, runtime_config, config_path, database).await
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

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn ghost_config_save_uses_the_shared_config_save_path() {
        let mut previous = Config::first_run();
        previous.restricted_source_acknowledgements.dice = true;
        let runtime_config = RwLock::new(previous);
        let database = Database::connect_migrated_memory_fixture().await.unwrap();
        let temp_dir = tempfile::tempdir().unwrap();
        let config_path = temp_dir.path().join("config.json");
        Config::first_run().save(&config_path).unwrap();
        let ghost_config = GhostConfig {
            stale_threshold_days: 30,
            ..GhostConfig::default()
        };

        save_ghost_config_to_runtime_and_path(
            ghost_config,
            &runtime_config,
            &config_path,
            &database,
        )
        .await
        .unwrap();

        let runtime = runtime_config.read().await;
        assert_eq!(
            runtime.ghost_config.as_ref().unwrap().stale_threshold_days,
            30
        );
        assert!(!runtime.restricted_source_acknowledgements.dice);
        drop(runtime);
        let saved = Config::load(&config_path).unwrap();
        assert_eq!(saved.ghost_config.unwrap().stale_threshold_days, 30);
    }

    #[tokio::test]
    async fn ghost_config_save_requires_completed_setup() {
        let runtime_config = RwLock::new(Config::first_run());
        let database = Database::connect_migrated_memory_fixture().await.unwrap();
        let temp_dir = tempfile::tempdir().unwrap();
        let config_path = temp_dir.path().join("config.json");

        let result = save_ghost_config_to_runtime_and_path(
            GhostConfig::default(),
            &runtime_config,
            &config_path,
            &database,
        )
        .await;

        assert!(result.is_err());
        assert!(!config_path.exists());
    }
}
