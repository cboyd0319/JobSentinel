//! Runs governed USAJOBS source checks with local credential and shutdown boundaries.

use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};

use crate::{
    config::Config,
    credentials::{CredentialKey, CredentialService},
};
use chrono::Utc;
use jobsentinel_domain::{source_manifest::SourceOperation, Job};
use jobsentinel_sources::UsaJobsScraper;
use jobsentinel_storage::Database;

use super::{authorized_request_limit, record_source_credential_failure, run_scraper};

const USAJOBS_API_KEY_MISSING_MESSAGE: &str =
    "USAJobs source check skipped because its API key is not saved. Add it in Settings.";

pub(super) async fn run_usajobs(
    config: &Arc<Config>,
    db: &Arc<Database>,
    credentials: &CredentialService,
    shutdown_requested: &AtomicBool,
    shutdown_signal: &tokio::sync::broadcast::Sender<()>,
    all_jobs: &mut Vec<Job>,
    errors: &mut Vec<String>,
) {
    // USAJobs needs the registered email plus the API key from local credential storage.
    if !config.usajobs.enabled
        || config.usajobs.email.is_empty()
        || shutdown_requested.load(Ordering::Acquire)
    {
        return;
    }
    let Some(request_limit_per_hour) = authorized_request_limit(
        crate::source_governance::authorize_usajobs(
            db,
            SourceOperation::ScheduledCheck,
            Utc::now().date_naive(),
        )
        .await,
        "USAJobs",
        errors,
    ) else {
        return;
    };
    let retrieved = credentials.retrieve(CredentialKey::UsaJobsApiKey).await;
    let Some(api_key) = saved_api_key(retrieved, errors) else {
        return;
    };
    tracing::info!("Running USAJobs scraper");
    let usajobs = &config.usajobs;
    let mut scraper = UsaJobsScraper::new(api_key, usajobs.email.clone());
    if let Some(ref kw) = usajobs.keywords {
        scraper = scraper.with_keywords(kw.clone());
    }
    if let Some(ref loc) = usajobs.location {
        scraper = scraper.with_location(loc.clone(), usajobs.radius);
    }
    if usajobs.remote_only {
        scraper = scraper.remote_only();
    }
    if usajobs.pay_grade_min.is_some() || usajobs.pay_grade_max.is_some() {
        scraper = scraper.with_pay_grade(usajobs.pay_grade_min, usajobs.pay_grade_max);
    }
    let scraper = scraper
        .posted_within_days(usajobs.date_posted_days)
        .with_limit(usajobs.limit)
        .with_request_limit_per_hour(request_limit_per_hour);
    run_scraper(
        db,
        &scraper,
        "usajobs",
        "USAJobs",
        shutdown_requested,
        shutdown_signal,
        all_jobs,
        errors,
    )
    .await;
}

/// Return the saved USAJobs key, or record why the source check was skipped.
fn saved_api_key(
    retrieved: Result<Option<String>, String>,
    errors: &mut Vec<String>,
) -> Option<String> {
    match retrieved {
        Ok(Some(api_key)) => Some(api_key),
        Ok(None) => {
            errors.push(USAJOBS_API_KEY_MISSING_MESSAGE.to_string());
            None
        }
        Err(_) => {
            record_source_credential_failure(errors, "USAJobs");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::minimal_test_config;
    use jobsentinel_domain::source_authorization::{SourceActionDecision, SourceGrantState};

    #[test]
    fn missing_usajobs_key_is_reported_to_the_user() {
        let mut errors = Vec::new();

        assert_eq!(saved_api_key(Ok(None), &mut errors), None);
        assert_eq!(saved_api_key(Err("locked".into()), &mut errors), None);
        assert_eq!(
            saved_api_key(Ok(Some("key".into())), &mut errors),
            Some("key".into())
        );
        assert_eq!(
            errors,
            [
                USAJOBS_API_KEY_MISSING_MESSAGE,
                "USAJobs source check failed (credential_unavailable)"
            ]
        );
    }

    #[tokio::test]
    async fn shutdown_skips_usajobs_before_credential_access() {
        let database = Arc::new(Database::connect_migrated_memory_fixture().await.unwrap());
        let credentials = CredentialService::with_fixed_master_key(database.credentials(), [7; 32]);
        database.close().await;
        let mut config = minimal_test_config();
        config.usajobs.enabled = true;
        config.usajobs.email = "test@example.com".to_string();
        let shutdown_requested = AtomicBool::new(true);
        let mut jobs = Vec::new();
        let mut errors = Vec::new();

        run_usajobs(
            &Arc::new(config),
            &database,
            &credentials,
            &shutdown_requested,
            &tokio::sync::broadcast::channel(1).0,
            &mut jobs,
            &mut errors,
        )
        .await;

        assert!(jobs.is_empty());
        assert!(errors.is_empty());
    }

    #[tokio::test]
    async fn installed_usajobs_governance_requires_approved_use_review() {
        let database = Arc::new(Database::connect_migrated_memory_fixture().await.unwrap());
        let today = chrono::NaiveDate::from_ymd_opt(2026, 12, 3).unwrap();

        crate::source_governance::install_usajobs(&database)
            .await
            .unwrap();

        assert_eq!(
            crate::source_governance::authorize_usajobs(
                &database,
                SourceOperation::ScheduledCheck,
                today,
            )
            .await
            .unwrap(),
            SourceActionDecision::ReviewRequired
        );
    }

    #[test]
    fn usajobs_source_simulator_binds_reviewed_parser_and_policy_fixtures() {
        let policy = crate::source_governance::usajobs_policy().unwrap();
        let manifest = jobsentinel_domain::source_manifest::parse_source_manifest(
            jobsentinel_domain::source_manifest::USAJOBS_SOURCE_MANIFEST_V1,
            &policy,
        )
        .unwrap();
        let fixtures = [
            (
                "crates/jobsentinel-sources/src/fixtures/usajobs_list_v1.json",
                include_bytes!(
                    "../../../../../jobsentinel-sources/src/fixtures/usajobs_list_v1.json"
                )
                .as_slice(),
            ),
            (
                "crates/jobsentinel-sources/src/fixtures/usajobs_detail_v1.json",
                include_bytes!(
                    "../../../../../jobsentinel-sources/src/fixtures/usajobs_detail_v1.json"
                )
                .as_slice(),
            ),
            (
                "crates/jobsentinel-domain/src/fixtures/source_reviews/usajobs_v1.json",
                include_bytes!(
                    "../../../../../jobsentinel-domain/src/fixtures/source_reviews/usajobs_v1.json"
                )
                .as_slice(),
            ),
        ];

        assert_eq!(
            manifest
                .simulate(
                    &policy,
                    SourceOperation::ScheduledCheck,
                    chrono::NaiveDate::from_ymd_opt(2026, 12, 3).unwrap(),
                    SourceGrantState::NotRequired,
                    &fixtures,
                )
                .unwrap()
                .decision,
            SourceActionDecision::ReviewRequired
        );
    }

    #[tokio::test]
    async fn missing_governance_stops_before_credential_repository_access() {
        let database = Arc::new(Database::connect_migrated_memory_fixture().await.unwrap());
        let credentials = CredentialService::with_fixed_master_key(database.credentials(), [7; 32]);
        database.close().await;
        let mut config = minimal_test_config();
        config.usajobs.enabled = true;
        config.usajobs.email = "test@example.com".to_string();
        let mut jobs = Vec::new();
        let mut errors = Vec::new();

        run_usajobs(
            &Arc::new(config),
            &database,
            &credentials,
            &AtomicBool::new(false),
            &tokio::sync::broadcast::channel(1).0,
            &mut jobs,
            &mut errors,
        )
        .await;

        assert!(jobs.is_empty());
        assert_eq!(
            errors,
            vec![
                "USAJobs source check skipped because its reviewed source policy is unavailable or stale"
            ]
        );
    }

    async fn unavailable_credentials() -> CredentialService {
        let database = Database::connect_migrated_memory_fixture().await.unwrap();
        let credentials = CredentialService::with_fixed_master_key(database.credentials(), [7; 32]);
        database.close().await;
        credentials
    }

    async fn run_enabled_usajobs(
        database: Arc<Database>,
        credentials: &CredentialService,
    ) -> Vec<String> {
        let mut config = minimal_test_config();
        config.usajobs.enabled = true;
        config.usajobs.email = "test@example.com".to_string();
        let mut jobs = Vec::new();
        let mut errors = Vec::new();
        run_usajobs(
            &Arc::new(config),
            &database,
            credentials,
            &AtomicBool::new(false),
            &tokio::sync::broadcast::channel(1).0,
            &mut jobs,
            &mut errors,
        )
        .await;
        assert!(jobs.is_empty());
        errors
    }

    #[tokio::test]
    async fn same_revision_policy_drift_stops_before_credential_access() {
        let database = Arc::new(Database::connect_migrated_memory_fixture().await.unwrap());
        let mut policy = crate::source_governance::usajobs_policy().unwrap();
        policy.request_limit_per_hour = 24;
        database.upsert_source_policy(&policy).await.unwrap();
        let manifest = jobsentinel_domain::source_manifest::parse_source_manifest(
            jobsentinel_domain::source_manifest::USAJOBS_SOURCE_MANIFEST_V1,
            &policy,
        )
        .unwrap();
        database.store_source_manifest(&manifest).await.unwrap();

        assert_eq!(
            run_enabled_usajobs(database, &unavailable_credentials().await).await,
            vec![
                "USAJobs source check skipped because its reviewed source policy is unavailable or stale"
            ]
        );
    }

    #[tokio::test]
    async fn same_revision_manifest_drift_stops_before_credential_access() {
        let database = Arc::new(Database::connect_migrated_memory_fixture().await.unwrap());
        let policy = crate::source_governance::usajobs_policy().unwrap();
        database.upsert_source_policy(&policy).await.unwrap();
        let mut manifest = jobsentinel_domain::source_manifest::parse_source_manifest(
            jobsentinel_domain::source_manifest::USAJOBS_SOURCE_MANIFEST_V1,
            &policy,
        )
        .unwrap();
        manifest.confidence_percent -= 1;
        database.store_source_manifest(&manifest).await.unwrap();

        assert_eq!(
            run_enabled_usajobs(database, &unavailable_credentials().await).await,
            vec![
                "USAJobs source check skipped because its reviewed source policy is unavailable or stale"
            ]
        );
    }
}
