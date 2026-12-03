//! Adapts salary benchmark context and negotiation guidance to Tauri.

use crate::application::salary::SeniorityLevel;
use crate::bootstrap::operation::State;
use crate::bootstrap::AppState;
use crate::ipc::errors::user_friendly_error;
use serde_json::Value;
use std::collections::HashMap;

/// Get salary benchmark for a role
#[tauri::command]
pub(crate) async fn get_salary_benchmark(
    job_title: String,
    location: String,
    seniority: String,
    years_experience: Option<i32>,
    state: State<'_, AppState>,
) -> Result<Option<Value>, String> {
    tracing::info!(
        job_title_len = job_title.len(),
        location_len = location.len(),
        seniority_requested = !seniority.trim().is_empty(),
        years_provided = years_experience.is_some(),
        "Command: get_salary_benchmark"
    );

    let analyzer = state.database.salary_analyzer();
    let seniority_level = years_experience
        .map(SeniorityLevel::from_years_of_experience)
        .unwrap_or_else(|| SeniorityLevel::parse(&seniority));

    match analyzer
        .get_benchmark(&job_title, &location, seniority_level)
        .await
    {
        Ok(Some(benchmark)) => serde_json::to_value(&benchmark)
            .map(Some)
            .map_err(|e| user_friendly_error("Failed to serialize benchmark", e)),
        Ok(None) => Ok(None),
        Err(e) => Err(user_friendly_error("Failed to get benchmark", e)),
    }
}

/// Generate negotiation script
#[tauri::command]
pub(crate) async fn generate_negotiation_script(
    scenario: String,
    params: HashMap<String, String>,
    state: State<'_, AppState>,
) -> Result<String, String> {
    tracing::info!(
        scenario_chars = scenario.chars().count(),
        "Command: generate_negotiation_script"
    );

    let analyzer = state.database.salary_analyzer();
    analyzer
        .generate_negotiation_script(&scenario, params)
        .await
        .map_err(|e| user_friendly_error("Failed to generate script", e))
}
