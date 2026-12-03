//! Adapts reviewed application profiles, screening answers, and user-controlled assistance to Tauri.

#[cfg(test)]
use crate::application::automation::AtsPlatform;
use crate::application::automation::{
    ApplicationProfileInput, AtsDetector, AutomationStats, ProfileManager,
};
use crate::bootstrap::operation::State;
use crate::bootstrap::AppState;
use crate::desktop::sanitize_url_for_logging;
use crate::ipc::errors::user_friendly_error;
use std::path::Path;

mod responses;

use responses::application_screening_answer_previews;
pub(crate) use responses::{
    ApplicationProfilePreviewResponse, ApplicationProfileResponse,
    ApplicationScreeningAnswerPreviewResponse, AtsDetectionResponse, ScreeningAnswerResponse,
};

#[path = "automation_browser_commands.rs"]
pub(crate) mod automation_browser_commands;
mod profile_resume;

#[cfg(test)]
use automation_browser_commands::{
    application_page_matches_platform, prepare_fill_attempt, prepare_form_target,
};
#[cfg(test)]
use profile_resume::trusted_application_resume_path;
use profile_resume::{
    application_resume_dir, delete_managed_application_resume_file,
    prepare_application_profile_resume_input, resume_file_display_name,
    select_application_resume_file as select_application_resume_file_impl,
    ApplicationResumeFileSelection,
};

// ============================================================================
// Profile Management Commands
// ============================================================================

/// Select a resume with the native file picker and copy it into app-owned storage.
#[tauri::command]
pub(crate) async fn select_application_resume_file(
    app: tauri::AppHandle,
    _operation: crate::bootstrap::operation::AdmissionState<'_>,
) -> Result<Option<ApplicationResumeFileSelection>, String> {
    select_application_resume_file_impl(app).await
}

/// Upsert (create or update) the application profile
#[tauri::command]
pub(crate) async fn upsert_application_profile(
    input: ApplicationProfileInput,
    state: State<'_, AppState>,
) -> Result<i64, String> {
    tracing::info!("Command: upsert_application_profile");

    let manager = state.database.profile_manager();
    let managed_resume_dir = application_resume_dir();
    upsert_application_profile_with_resume_cleanup(input, &manager, &managed_resume_dir).await
}

async fn upsert_application_profile_with_resume_cleanup(
    input: ApplicationProfileInput,
    manager: &ProfileManager,
    managed_resume_dir: &Path,
) -> Result<i64, String> {
    let previous_resume_path = manager
        .get_profile()
        .await
        .map_err(|e| user_friendly_error("Failed to save profile", e))?
        .and_then(|profile| profile.resume_file_path);

    let input = prepare_application_profile_resume_input(input, managed_resume_dir)?;
    let requested_resume_change =
        input.clear_resume_file.unwrap_or(false) || input.resume_file_path.is_some();
    let next_resume_path = input.resume_file_path.clone();

    match manager.upsert_profile(&input).await {
        Ok(profile_id) => {
            if requested_resume_change
                && previous_resume_path.as_deref().map(str::trim)
                    != next_resume_path.as_deref().map(str::trim)
            {
                delete_managed_application_resume_file(
                    previous_resume_path.as_deref(),
                    managed_resume_dir,
                )?;
            }
            Ok(profile_id)
        }
        Err(error) => {
            delete_managed_application_resume_file(next_resume_path.as_deref(), managed_resume_dir)
                .ok();
            Err(user_friendly_error("Failed to save profile", error))
        }
    }
}

/// Get the current application profile
#[tauri::command]
pub(crate) async fn get_application_profile(
    state: State<'_, AppState>,
) -> Result<Option<ApplicationProfileResponse>, String> {
    tracing::info!("Command: get_application_profile");

    let manager = state.database.profile_manager();
    match manager.get_profile().await {
        Ok(Some(profile)) => Ok(Some(ApplicationProfileResponse::from(profile))),
        Ok(None) => Ok(None),
        Err(e) => Err(user_friendly_error("Failed to get profile", e)),
    }
}

/// Check whether an application profile exists without returning profile data
#[tauri::command]
pub(crate) async fn has_application_profile(state: State<'_, AppState>) -> Result<bool, String> {
    tracing::info!("Command: has_application_profile");

    let manager = state.database.profile_manager();
    manager
        .has_profile()
        .await
        .map_err(|e| user_friendly_error("Failed to check profile", e))
}

/// Get only the profile fields needed for a user-facing application preview
#[tauri::command]
pub(crate) async fn get_application_profile_preview(
    state: State<'_, AppState>,
) -> Result<Option<ApplicationProfilePreviewResponse>, String> {
    tracing::info!("Command: get_application_profile_preview");

    let manager = state.database.profile_manager();
    match manager.get_profile().await {
        Ok(Some(profile)) => Ok(Some(ApplicationProfilePreviewResponse::from(profile))),
        Ok(None) => Ok(None),
        Err(e) => Err(user_friendly_error("Failed to get profile preview", e)),
    }
}

// ============================================================================
// Screening Answer Commands
// ============================================================================

/// Add or update a screening answer pattern
#[tauri::command]
pub(crate) async fn upsert_screening_answer(
    question_pattern: String,
    answer: String,
    answer_type: String,
    notes: Option<String>,
    state: State<'_, AppState>,
) -> Result<(), String> {
    tracing::info!(
        question_pattern_chars = question_pattern.chars().count(),
        answer_type,
        has_notes = notes.is_some(),
        "Command: upsert_screening_answer"
    );
    check_screening_answer_lengths(&question_pattern, &answer, &answer_type, notes.as_deref())?;

    let manager = state.database.profile_manager();
    manager
        .upsert_screening_answer(&question_pattern, &answer, &answer_type, notes.as_deref())
        .await
        .map_err(|e| user_friendly_error("Failed to save screening answer", e))
}

/// Edit a saved screening answer in place, including its question wording
#[tauri::command]
pub(crate) async fn update_screening_answer(
    id: i64,
    question_pattern: String,
    answer: String,
    answer_type: String,
    notes: Option<String>,
    state: State<'_, AppState>,
) -> Result<(), String> {
    tracing::info!(
        question_pattern_chars = question_pattern.chars().count(),
        answer_type,
        has_notes = notes.is_some(),
        "Command: update_screening_answer"
    );
    check_screening_answer_lengths(&question_pattern, &answer, &answer_type, notes.as_deref())?;

    let manager = state.database.profile_manager();
    let result = manager
        .update_screening_answer(
            id,
            &question_pattern,
            &answer,
            &answer_type,
            notes.as_deref(),
        )
        .await;
    screening_answer_change_result("Failed to save screening answer", result)
}

/// Delete a saved screening answer
#[tauri::command]
pub(crate) async fn delete_screening_answer(
    id: i64,
    state: State<'_, AppState>,
) -> Result<(), String> {
    tracing::info!("Command: delete_screening_answer");

    let result = state
        .database
        .profile_manager()
        .delete_screening_answer(id)
        .await;
    screening_answer_change_result("Failed to delete screening answer", result)
}

// Mirrors the maxLength values in src/features/application-assist/ScreeningAnswersForm.tsx.
fn check_screening_answer_lengths(
    question_pattern: &str,
    answer: &str,
    answer_type: &str,
    notes: Option<&str>,
) -> Result<(), String> {
    let answer_limit = if answer_type.trim().eq_ignore_ascii_case("textarea") {
        2000
    } else {
        500
    };
    for (field, text, limit) in [
        ("Question wording", question_pattern, 200),
        ("Answer", answer, answer_limit),
        ("Notes", notes.unwrap_or_default(), 500),
    ] {
        if text.chars().count() > limit {
            return Err(format!(
                "{field} can be up to {limit} characters. Shorten it and save again."
            ));
        }
    }
    Ok(())
}

fn screening_answer_change_result(
    context: &str,
    result: anyhow::Result<bool>,
) -> Result<(), String> {
    match result {
        Ok(true) => Ok(()),
        Ok(false) => {
            Err("That saved answer no longer exists. Reload the list and try again.".to_string())
        }
        Err(e) if e.to_string().contains("UNIQUE constraint failed") => {
            Err("An answer for that wording already exists.".to_string())
        }
        Err(e) => Err(user_friendly_error(context, e)),
    }
}

/// Get all screening answers
#[tauri::command]
pub(crate) async fn get_screening_answers(
    state: State<'_, AppState>,
) -> Result<Vec<ScreeningAnswerResponse>, String> {
    tracing::info!("Command: get_screening_answers");

    let manager = state.database.profile_manager();
    match manager.get_screening_answers().await {
        Ok(answers) => Ok(answers
            .into_iter()
            .map(ScreeningAnswerResponse::from)
            .collect()),
        Err(e) => Err(user_friendly_error("Failed to get screening answers", e)),
    }
}

/// Get only non-user-controlled saved answers needed for application preview.
#[tauri::command]
pub(crate) async fn get_application_screening_answer_previews(
    state: State<'_, AppState>,
) -> Result<Vec<ApplicationScreeningAnswerPreviewResponse>, String> {
    tracing::info!("Command: get_application_screening_answer_previews");

    state
        .database
        .profile_manager()
        .get_screening_answers()
        .await
        .map(application_screening_answer_previews)
        .map_err(|e| user_friendly_error("Failed to get application screening previews", e))
}

// ============================================================================
// Automation Attempt Commands
// ============================================================================

/// Get automation statistics
#[tauri::command]
pub(crate) async fn get_automation_stats(
    state: State<'_, AppState>,
) -> Result<AutomationStats, String> {
    tracing::info!("Command: get_automation_stats");

    let manager = state.database.automation_manager();
    manager
        .get_stats()
        .await
        .map_err(|e| user_friendly_error("Failed to get automation stats", e))
}

// ============================================================================
// ATS Detection Commands
// ============================================================================

/// Detect ATS platform from a URL
#[tauri::command]
pub(crate) async fn detect_ats_platform(url: String) -> Result<AtsDetectionResponse, String> {
    tracing::info!(
        "Command: detect_ats_platform (url: {})",
        sanitize_url_for_logging(&url)
    );

    let platform = AtsDetector::detect_from_url(&url);
    let common_fields = AtsDetector::get_common_fields(&platform)
        .into_iter()
        .map(String::from)
        .collect();
    let notes = AtsDetector::get_automation_notes(&platform);

    Ok(AtsDetectionResponse {
        platform: platform.as_str().to_string(),
        common_fields,
        automation_notes: Some(notes.to_string()),
    })
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod response_tests;
