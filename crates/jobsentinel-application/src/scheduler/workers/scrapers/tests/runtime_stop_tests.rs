// Verifies runtime stop conditions pause scheduled contact until a user check succeeds.

use super::*;

struct BlockableScraper {
    calls: std::sync::atomic::AtomicUsize,
    blocked: AtomicBool,
}

#[async_trait::async_trait]
impl JobScraper for BlockableScraper {
    async fn scrape(&self) -> Result<Vec<Job>, ScraperError> {
        self.calls.fetch_add(1, Ordering::AcqRel);
        if self.blocked.load(Ordering::Acquire) {
            Err(ScraperError::http_status(
                403,
                "https://source.example/jobs",
                "Forbidden",
            ))
        } else {
            Ok(vec![test_job()])
        }
    }
}

fn passed_user_check(scraper_name: &str) -> crate::health::SmokeTestResult {
    crate::health::SmokeTestResult {
        scraper_name: scraper_name.to_string(),
        test_type: crate::health::SmokeTestType::Connectivity,
        passed: true,
        duration_ms: 5,
        details: Some(serde_json::json!({ "status": 200, "jobs_found": 1 })),
        error: None,
    }
}

#[tokio::test]
async fn blocked_source_skips_scheduled_contact_until_a_user_check_succeeds() {
    let database = test_database().await;
    let scraper = BlockableScraper {
        calls: std::sync::atomic::AtomicUsize::new(0),
        blocked: AtomicBool::new(true),
    };

    let (first, _, _) = run_closing_scraper(&database, &scraper).await;
    let (second, jobs, errors) = run_closing_scraper(&database, &scraper).await;

    assert_eq!(first, ScraperRunOutcome::Failure);
    assert_eq!(second, ScraperRunOutcome::Failure);
    assert_eq!(scraper.calls.load(Ordering::Acquire), 1);
    assert!(jobs.is_empty());
    assert_eq!(
        errors,
        ["Stub scheduled checks are paused because the source blocked access. Use Check Now in Settings to try again."]
    );

    let skipped_check = crate::health::SmokeTestResult {
        details: Some(serde_json::json!({ "status": "skipped", "reason": "paced" })),
        ..passed_user_check("stub")
    };
    crate::health::record_passed_user_check(&database, &skipped_check)
        .await
        .unwrap();
    run_closing_scraper(&database, &scraper).await;
    assert_eq!(scraper.calls.load(Ordering::Acquire), 1);

    crate::health::record_passed_user_check(&database, &passed_user_check("stub"))
        .await
        .unwrap();
    scraper.blocked.store(false, Ordering::Release);
    let (resumed, jobs, errors) = run_closing_scraper(&database, &scraper).await;

    assert_eq!(resumed, ScraperRunOutcome::Success { jobs_found: 1 });
    assert_eq!(scraper.calls.load(Ordering::Acquire), 2);
    assert_eq!(jobs.len(), 1);
    assert!(errors.is_empty());
}

#[tokio::test]
async fn repeated_source_failures_stop_the_next_scheduled_contact() {
    let database = test_database().await;
    let failing = StubScraper {
        outcome: StubOutcome::Timeout,
    };
    for _ in 0..REPEATED_FAILURE_STOP_THRESHOLD {
        run_closing_scraper(&database, &failing).await;
    }
    let observed = ObservedScraper {
        called: AtomicBool::new(false),
    };

    let (outcome, _, errors) = run_closing_scraper(&database, &observed).await;

    assert_eq!(outcome, ScraperRunOutcome::Failure);
    assert!(!observed.called.load(Ordering::Acquire));
    assert_eq!(
        errors,
        ["Stub scheduled checks are paused after repeated failed checks. Use Check Now in Settings to try again."]
    );
}

fn history_run(
    status: crate::health::RunStatus,
    error_code: Option<&str>,
) -> crate::health::ScraperRun {
    crate::health::ScraperRun {
        id: 0,
        scraper_name: "stub".to_string(),
        started_at: chrono::Utc::now(),
        finished_at: None,
        duration_ms: None,
        status,
        jobs_found: 0,
        jobs_new: 0,
        error_message: None,
        error_code: error_code.map(str::to_string),
        retry_attempt: 0,
    }
}

#[test]
fn runtime_stop_ignores_local_outcomes_and_clears_on_success() {
    use crate::health::RunStatus::{Failure, Success, Timeout};
    use jobsentinel_domain::source_manifest::SourceStopCondition;

    let local = [
        "cancelled",
        "interrupted",
        "rate_limited",
        "invalid_configuration",
    ]
    .map(|kind| history_run(Failure, Some(kind)));
    assert_eq!(runtime_stop_condition(&local), None);

    let blocked_behind_local = [
        history_run(Failure, Some("cancelled")),
        history_run(Failure, Some("access_blocked")),
    ];
    assert_eq!(
        runtime_stop_condition(&blocked_behind_local),
        Some(SourceStopCondition::AccessBlocked)
    );

    let mixed = [
        history_run(Timeout, None),
        history_run(Failure, Some("rate_limited")),
        history_run(Failure, Some("network")),
        history_run(Failure, Some("parse_error")),
        history_run(Failure, Some("http_status")),
    ];
    assert_eq!(
        runtime_stop_condition(&mixed),
        Some(SourceStopCondition::RepeatedFailure)
    );

    let offline =
        [Some("network"); REPEATED_FAILURE_STOP_THRESHOLD].map(|kind| history_run(Failure, kind));
    assert_eq!(runtime_stop_condition(&offline), None);

    let recovered = [
        history_run(Failure, Some("network")),
        history_run(Success, None),
        history_run(Failure, Some("access_blocked")),
    ];
    assert_eq!(runtime_stop_condition(&recovered), None);
}
