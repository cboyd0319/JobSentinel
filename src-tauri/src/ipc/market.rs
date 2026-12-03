//! Adapts local skill trends, employer activity, location analysis, and market alerts to Tauri.

use crate::application::market_intelligence::{
    CompanyActivity, LocationHeat, MarketAlert, MarketSnapshot, SkillTrend,
};
use crate::bootstrap::operation::State;
use crate::bootstrap::AppState;
use crate::ipc::errors::user_friendly_error;
use crate::ipc::limits::validate_command_limit_usize;
use serde_json::Value;

/// Get trending skills
#[tauri::command]
pub(crate) async fn get_trending_skills(
    limit: usize,
    state: State<'_, AppState>,
) -> Result<Vec<SkillTrend>, String> {
    tracing::info!("Command: get_trending_skills (limit: {})", limit);

    let limit = validate_command_limit_usize(limit)?;
    let intel = state.database.market_intelligence();
    intel
        .get_trending_skills(limit)
        .await
        .map_err(|e| user_friendly_error("Failed to get trending skills", e))
}

/// Get most active hiring companies
#[tauri::command]
pub(crate) async fn get_active_companies(
    limit: usize,
    state: State<'_, AppState>,
) -> Result<Vec<CompanyActivity>, String> {
    tracing::info!("Command: get_active_companies (limit: {})", limit);

    let limit = validate_command_limit_usize(limit)?;
    let intel = state.database.market_intelligence();
    intel
        .get_most_active_companies(limit)
        .await
        .map_err(|e| user_friendly_error("Failed to get active companies", e))
}

/// Get hottest job market locations
#[tauri::command]
pub(crate) async fn get_hottest_locations(
    limit: usize,
    state: State<'_, AppState>,
) -> Result<Vec<LocationHeat>, String> {
    tracing::info!("Command: get_hottest_locations (limit: {})", limit);

    let limit = validate_command_limit_usize(limit)?;
    let intel = state.database.market_intelligence();
    intel
        .get_hottest_locations(limit)
        .await
        .map_err(|e| user_friendly_error("Failed to get hottest locations", e))
}

/// Get unread market alerts
#[tauri::command]
pub(crate) async fn get_market_alerts(
    state: State<'_, AppState>,
) -> Result<Vec<MarketAlert>, String> {
    tracing::info!("Command: get_market_alerts");

    let intel = state.database.market_intelligence();
    intel
        .get_unread_alerts()
        .await
        .map_err(|e| user_friendly_error("Failed to get market alerts", e))
}

/// Run market analysis (manual trigger)
#[tauri::command]
pub(crate) async fn run_market_analysis(state: State<'_, AppState>) -> Result<Value, String> {
    tracing::info!("Command: run_market_analysis");

    let intel = state.database.market_intelligence();
    match intel.run_daily_analysis().await {
        Ok(snapshot) => serde_json::to_value(&snapshot)
            .map_err(|e| user_friendly_error("Failed to serialize snapshot", e)),
        Err(e) => Err(user_friendly_error("Failed to run market analysis", e)),
    }
}

/// Get current market snapshot
#[tauri::command]
pub(crate) async fn get_market_snapshot(
    state: State<'_, AppState>,
) -> Result<Option<MarketSnapshot>, String> {
    tracing::info!("Command: get_market_snapshot");

    let intel = state.database.market_intelligence();
    intel
        .get_market_snapshot()
        .await
        .map_err(|e| user_friendly_error("Failed to get market snapshot", e))
}

/// Mark a single alert as read
#[tauri::command]
pub(crate) async fn mark_alert_read(id: i64, state: State<'_, AppState>) -> Result<bool, String> {
    tracing::info!("Command: mark_alert_read (id: {})", id);

    let intel = state.database.market_intelligence();
    intel
        .mark_alert_read(id)
        .await
        .map_err(|e| user_friendly_error("Failed to mark alert as read", e))
}

/// Mark all alerts as read
#[tauri::command]
pub(crate) async fn mark_all_alerts_read(state: State<'_, AppState>) -> Result<u64, String> {
    tracing::info!("Command: mark_all_alerts_read");

    let intel = state.database.market_intelligence();
    intel
        .mark_all_alerts_read()
        .await
        .map_err(|e| user_friendly_error("Failed to mark all alerts as read", e))
}
