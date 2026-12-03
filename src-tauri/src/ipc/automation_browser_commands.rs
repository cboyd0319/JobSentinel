//! Adapts visible browser setup, form inspection, and reviewed application filling to Tauri.

use crate::application::automation::{
    AtsDetector, AtsPlatform, AutomationStatus, BrowserManager, FillResult, FormFiller,
};
use crate::bootstrap::operation::State;
use crate::bootstrap::AppState;
use crate::desktop::{
    sanitize_url_for_logging, validate_external_https_url, validate_external_https_url_for_fetch,
    Database,
};
use crate::ipc::errors::user_friendly_error;
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::{Arc, LazyLock};
use tokio::sync::Mutex;

use super::profile_resume::{application_resume_dir, trusted_application_resume_path};

const UNSUPPORTED_PREPARE_FORM_TARGET: &str =
    "Prepare Form only works on recognized application sites. Open this page yourself, or apply manually.";

/// Global browser manager instance
static BROWSER_MANAGER: LazyLock<Arc<Mutex<BrowserManager>>> =
    LazyLock::new(|| Arc::new(Mutex::new(BrowserManager::new())));

/// Close the application review browser
#[tauri::command]
pub(crate) async fn close_automation_browser(
    _operation: crate::bootstrap::operation::AdmissionState<'_>,
) -> Result<(), String> {
    stop_automation_browser().await
}

pub(crate) async fn stop_automation_browser() -> Result<(), String> {
    tracing::info!("Command: close_automation_browser");

    let manager = BROWSER_MANAGER.lock().await;
    manager
        .close()
        .await
        .map_err(|e| user_friendly_error("Failed to close browser", e))
}

/// Check if browser is running
#[tauri::command]
pub(crate) async fn is_browser_running() -> Result<bool, String> {
    let manager = BROWSER_MANAGER.lock().await;
    Ok(manager.is_running().await)
}

pub(super) fn prepare_form_target(job_url: &str) -> Result<(String, AtsPlatform), String> {
    let job_url = validate_external_https_url(job_url)
        .map(|url| url.to_string())
        .map_err(|reason| format!("Cannot open that job link. {reason}"))?;

    let platform = AtsDetector::detect_from_url(&job_url);
    if platform == AtsPlatform::Unknown {
        return Err(UNSUPPORTED_PREPARE_FORM_TARGET.to_string());
    }

    Ok((job_url, platform))
}

pub(super) fn application_page_matches_platform(
    page_url: &str,
    expected_platform: &AtsPlatform,
) -> bool {
    let detected = AtsDetector::detect_from_url(page_url);
    detected != AtsPlatform::Unknown && detected == *expected_platform
}

async fn verify_application_form_page_url(
    page_url: Option<String>,
    expected_platform: &AtsPlatform,
) -> Result<(), String> {
    let page_url = page_url.ok_or_else(|| {
        "Could not confirm the application page stayed on a supported site.".to_string()
    })?;

    let page_url = validate_external_https_url_for_fetch(&page_url)
        .await
        .map(|url| url.to_string())
        .map_err(|reason| format!("Stopped before filling the form. {reason}"))?;

    if !application_page_matches_platform(&page_url, expected_platform) {
        return Err(
            "Stopped before filling the form because the page moved to a different site."
                .to_string(),
        );
    }

    Ok(())
}

/// Fill a job application form
///
/// 1. Navigates to the job URL
/// 2. Detects ATS platform
/// 3. Checks the profile, resume and daily review pace, then creates the tracking attempt
/// 4. Fills form fields from profile and screening answers
/// 5. Returns what was filled
/// 6. User reviews and clicks submit manually
#[tauri::command]
pub(crate) async fn fill_application_form(
    job_url: String,
    job_hash: Option<String>,
    state: State<'_, AppState>,
) -> Result<FillResultWithAttempt, String> {
    tracing::info!(
        "Command: fill_application_form (url: {})",
        sanitize_url_for_logging(&job_url)
    );
    let start_time = std::time::Instant::now();
    let (job_url, platform) = prepare_form_target(&job_url)?;
    validate_external_https_url_for_fetch(&job_url)
        .await
        .map_err(|reason| format!("Cannot open that job link. {reason}"))?;
    tracing::info!("Detected application platform: {}", platform.as_str());

    let manager = BROWSER_MANAGER.lock().await;
    if !manager.is_running().await {
        manager
            .launch()
            .await
            .map_err(|e| user_friendly_error("Failed to launch browser", e))?;
    }

    let page = manager
        .new_page(&job_url)
        .await
        .map_err(|e| user_friendly_error("Failed to open job page", e))?;

    verify_application_form_page_url(
        page.current_url()
            .await
            .map_err(|e| user_friendly_error("Failed to confirm job page", e))?,
        &platform,
    )
    .await?;

    let (filler, attempt_id) = prepare_fill_attempt(
        &state.database,
        job_hash.as_deref(),
        &platform,
        &application_resume_dir(),
    )
    .await?;

    let result = filler
        .fill_page(&page, &platform)
        .await
        .map_err(|e| user_friendly_error("Failed to fill application form", e))?;

    verify_application_form_page_url(
        page.current_url()
            .await
            .map_err(|e| user_friendly_error("Failed to confirm job page", e))?,
        &platform,
    )
    .await?;

    let duration_ms = start_time.elapsed().as_millis() as i64;

    tracing::info!(
        "Form fill complete in {}ms: {} fields filled, {} unfilled, captcha: {}",
        duration_ms,
        result.filled_fields.len(),
        result.unfilled_fields.len(),
        result.captcha_detected
    );

    if let Some(id) = attempt_id {
        let automation_manager = state.database.automation_manager();
        let status = if result.captcha_detected || result.ready_for_review {
            AutomationStatus::AwaitingApproval
        } else {
            AutomationStatus::Failed
        };

        let _ = automation_manager
            .update_status(id, status, result.error_message.as_deref())
            .await;
    }

    Ok(FillResultWithAttempt {
        fill_result: result,
        attempt_id,
        duration_ms,
        ats_platform: platform.as_str().to_string(),
    })
}

/// Checks the profile, resume and daily review pace, and only then records an attempt.
pub(super) async fn prepare_fill_attempt(
    database: &Database,
    job_hash: Option<&str>,
    platform: &AtsPlatform,
    managed_resume_dir: &Path,
) -> Result<(FormFiller, Option<i64>), String> {
    let profile_manager = database.profile_manager();
    let profile = profile_manager
        .get_profile()
        .await
        .map_err(|e| user_friendly_error("Failed to load profile", e))?
        .ok_or("No application profile configured. Open Application Assist from the sidebar and save your profile details first.")?;

    let screening_answers = profile_manager
        .get_screening_answers()
        .await
        .map_err(|e| user_friendly_error("Failed to load screening answers", e))?;

    tracing::info!(
        "Loaded {} screening answer patterns",
        screening_answers.len()
    );

    trusted_application_resume_path(profile.resume_file_path.as_deref(), managed_resume_dir)?;

    let automation_manager = database.automation_manager();
    let prepared_today = automation_manager
        .count_attempts_created_today()
        .await
        .map_err(|e| user_friendly_error("Failed to check today's review pace", e))?;
    if profile.max_applications_per_day > 0
        && prepared_today >= i64::from(profile.max_applications_per_day)
    {
        return Err(format!(
            "You prepared {prepared_today} application forms today, your daily review pace. Apply manually, or raise the pace in Application Assist."
        ));
    }

    let attempt_id = match job_hash {
        Some(hash) => match automation_manager
            .create_attempt(hash, platform.clone())
            .await
        {
            Ok(id) => {
                tracing::info!("Created automation attempt #{}", id);
                Some(id)
            }
            Err(e) => {
                tracing::warn!(
                    error = %user_friendly_error("Failed to create automation attempt", e),
                    "Skipped automation-attempt tracking"
                );
                None
            }
        },
        None => None,
    };

    let filler = FormFiller::new(profile, None).with_screening_answers(screening_answers);
    Ok((filler, attempt_id))
}

/// Extended fill result with tracking info
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FillResultWithAttempt {
    #[serde(flatten)]
    pub fill_result: FillResult,
    /// Automation attempt ID for tracking (if job_hash was provided)
    pub attempt_id: Option<i64>,
    /// Time taken in milliseconds
    pub duration_ms: i64,
    /// Detected ATS platform
    pub ats_platform: String,
}

/// Mark an automation attempt as submitted by the user
///
/// Called when user confirms they clicked the submit button on the form.
#[tauri::command]
pub(crate) async fn mark_attempt_submitted(
    attempt_id: i64,
    state: State<'_, AppState>,
) -> Result<(), String> {
    tracing::info!("Command: mark_attempt_submitted (id: {})", attempt_id);

    let manager = state.database.automation_manager();
    manager
        .mark_submitted(attempt_id)
        .await
        .map_err(|e| user_friendly_error("Failed to mark attempt as submitted", e))
}
