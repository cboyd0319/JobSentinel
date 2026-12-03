//! Tests application form targeting, URL logging, reviewed fill preparation and saved answer changes.

use super::*;

fn valid_application_profile_input() -> ApplicationProfileInput {
    ApplicationProfileInput {
        full_name: "Jordan Lee".to_string(),
        email: "jordan@example.com".to_string(),
        phone: None,
        linkedin_url: None,
        github_url: None,
        portfolio_url: None,
        website_url: None,
        default_resume_id: None,
        resume_file_path: None,
        resume_file_token: None,
        clear_resume_file: None,
        default_cover_letter_template: None,
        us_work_authorized: true,
        requires_sponsorship: false,
        max_applications_per_day: 10,
        require_manual_approval: true,
    }
}

#[test]
fn test_sanitize_automation_log_url_removes_sensitive_parts() {
    let sanitized = sanitize_url_for_logging(
        "https://user:pass@example.com/jobs/123?token=secret&session=abc#private",
    );

    assert_eq!(sanitized, "https://example.com/jobs/123");
}

#[test]
fn test_sanitize_automation_log_url_truncates_long_path() {
    let sanitized =
        sanitize_url_for_logging(&format!("https://example.com/jobs/{}", "a".repeat(120)));

    assert!(sanitized.starts_with("https://example.com/jobs/"));
    assert!(sanitized.ends_with("..."));
    assert!(sanitized.len() <= 83);
}

#[test]
fn test_sanitize_automation_log_url_handles_invalid_url() {
    let sanitized = sanitize_url_for_logging("not a url with token=secret");

    assert_eq!(sanitized, "<invalid-url>");
}

#[test]
fn prepare_form_target_accepts_recognized_application_site() {
    let (url, platform) =
        prepare_form_target("https://jobs.lever.co/example/123").expect("recognized target");

    assert!(url.starts_with("https://jobs.lever.co/example/123"));
    assert_eq!(platform, AtsPlatform::Lever);
}

#[test]
fn prepare_form_target_accepts_expanded_recognized_application_site() {
    let (url, platform) = prepare_form_target(
        "https://jobs.smartrecruiters.com/ExampleCompany/123-security-engineer",
    )
    .expect("recognized target");

    assert!(url.starts_with("https://jobs.smartrecruiters.com/ExampleCompany/123"));
    assert_eq!(platform, AtsPlatform::SmartRecruiters);
}

#[test]
fn prepare_form_target_rejects_unknown_application_site() {
    let err = prepare_form_target("https://example.com/apply").unwrap_err();

    assert!(err.contains("recognized application sites"));
}

#[test]
fn prepare_form_target_rejects_unsafe_application_site() {
    let err = prepare_form_target("http://localhost:3000/apply").unwrap_err();

    assert!(err.contains("Cannot open that job link"));
}

#[test]
fn prepare_form_target_rejects_plain_http_application_site() {
    let err = prepare_form_target("http://jobs.lever.co/example/123").unwrap_err();

    assert!(err.contains("https required"));
}

#[test]
fn application_page_match_accepts_same_platform_url() {
    assert!(application_page_matches_platform(
        "https://jobs.lever.co/example/123",
        &AtsPlatform::Lever
    ));
}

#[test]
fn application_page_match_rejects_cross_platform_redirect() {
    assert!(!application_page_matches_platform(
        "https://boards.greenhouse.io/example/jobs/123",
        &AtsPlatform::Lever
    ));
}

#[test]
fn application_page_match_rejects_unknown_or_lookalike_url() {
    assert!(!application_page_matches_platform(
        "https://example.com/apply",
        &AtsPlatform::Lever
    ));
    assert!(!application_page_matches_platform(
        "https://jobs.lever.co.evil.example/apply",
        &AtsPlatform::Lever
    ));
}

async fn fill_test_database(
    max_applications_per_day: i32,
    resume_file_path: Option<&str>,
) -> (crate::desktop::Database, String) {
    let database = crate::desktop::Database::connect_memory()
        .await
        .expect("test database");
    database.migrate().await.expect("migrations");
    let job = crate::application::Job::newly_discovered(
        "Role",
        "Co",
        "https://jobs.lever.co/co/1",
        None,
        "manual",
        chrono::Utc::now(),
    );
    database.upsert_job(&job).await.unwrap();
    database
        .profile_manager()
        .upsert_profile(&ApplicationProfileInput {
            max_applications_per_day,
            resume_file_path: resume_file_path.map(str::to_string),
            ..valid_application_profile_input()
        })
        .await
        .unwrap();
    (database, job.hash)
}

async fn fill_attempt_count(database: &crate::desktop::Database, job_hash: &str) -> usize {
    database
        .automation_manager()
        .get_attempts_for_job(job_hash, 100)
        .await
        .unwrap()
        .len()
}

#[tokio::test]
async fn prepare_fill_attempt_records_no_attempt_when_checks_fail() {
    let managed_dir = tempfile::tempdir().unwrap();
    let empty = crate::desktop::Database::connect_memory().await.unwrap();
    empty.migrate().await.unwrap();
    let no_profile =
        prepare_fill_attempt(&empty, Some("job"), &AtsPlatform::Lever, managed_dir.path()).await;
    assert!(no_profile.is_err());

    let (database, hash) = fill_test_database(10, Some("/outside/managed/resume.pdf")).await;
    let untrusted_resume = prepare_fill_attempt(
        &database,
        Some(&hash),
        &AtsPlatform::Lever,
        managed_dir.path(),
    )
    .await;

    assert!(untrusted_resume.is_err());
    assert_eq!(fill_attempt_count(&database, &hash).await, 0);
}

#[tokio::test]
async fn prepare_fill_attempt_enforces_daily_review_pace() {
    let managed_dir = tempfile::tempdir().unwrap();
    let (database, hash) = fill_test_database(1, None).await;

    let first = prepare_fill_attempt(
        &database,
        Some(&hash),
        &AtsPlatform::Lever,
        managed_dir.path(),
    )
    .await
    .expect("first form is within the pace");
    assert!(first.1.is_some());

    let Err(error) = prepare_fill_attempt(
        &database,
        Some(&hash),
        &AtsPlatform::Lever,
        managed_dir.path(),
    )
    .await
    else {
        panic!("second form should exceed the daily pace");
    };
    assert!(error.contains("daily review pace"));
    assert_eq!(fill_attempt_count(&database, &hash).await, 1);
}

#[tokio::test]
async fn upsert_application_profile_cleans_replaced_and_cleared_managed_resume_files() {
    let database = crate::desktop::Database::connect_memory()
        .await
        .expect("test database");
    database.migrate().await.expect("migrations");
    let manager = database.profile_manager();
    let managed_dir = tempfile::tempdir().unwrap();

    let old_token = "7d9d16a1-2e5d-4b32-9eb2-bfbffb4ee871--old-resume.pdf";
    let new_token = "9f65f13d-6f6e-4bf7-a6ee-6982edfb93c5--new-resume.pdf";
    let old_resume = managed_dir.path().join(old_token);
    let new_resume = managed_dir.path().join(new_token);
    std::fs::write(&old_resume, b"old").unwrap();
    std::fs::write(&new_resume, b"new").unwrap();

    manager
        .upsert_profile(&ApplicationProfileInput {
            resume_file_path: Some(old_resume.to_string_lossy().to_string()),
            ..valid_application_profile_input()
        })
        .await
        .unwrap();

    upsert_application_profile_with_resume_cleanup(
        ApplicationProfileInput {
            resume_file_token: Some(new_token.to_string()),
            ..valid_application_profile_input()
        },
        &manager,
        managed_dir.path(),
    )
    .await
    .unwrap();

    assert!(!old_resume.exists());
    assert!(new_resume.exists());
    assert_eq!(
        manager
            .get_profile()
            .await
            .unwrap()
            .unwrap()
            .resume_file_path,
        Some(new_resume.to_string_lossy().to_string())
    );

    upsert_application_profile_with_resume_cleanup(
        ApplicationProfileInput {
            clear_resume_file: Some(true),
            ..valid_application_profile_input()
        },
        &manager,
        managed_dir.path(),
    )
    .await
    .unwrap();

    assert!(!new_resume.exists());
    assert_eq!(
        manager
            .get_profile()
            .await
            .unwrap()
            .unwrap()
            .resume_file_path,
        None
    );
}

#[tokio::test]
async fn screening_answer_changes_explain_wording_collisions_and_missing_answers() {
    let database = crate::desktop::Database::connect_memory()
        .await
        .expect("test database");
    database.migrate().await.expect("migrations");
    let manager = database.profile_manager();
    for pattern in ["notice period", "start date"] {
        manager
            .upsert_screening_answer(pattern, "Soon", "text", None)
            .await
            .unwrap();
    }
    let id = manager
        .get_screening_answers()
        .await
        .unwrap()
        .into_iter()
        .find(|answer| answer.question_pattern == "notice period")
        .unwrap()
        .id;

    let collision = manager
        .update_screening_answer(id, "start date", "Now", "text", None)
        .await;
    assert_eq!(
        screening_answer_change_result("Failed to save screening answer", collision),
        Err("An answer for that wording already exists.".to_string())
    );
    let missing = manager.delete_screening_answer(i64::MAX).await;
    assert_eq!(
        screening_answer_change_result("Failed to delete screening answer", missing),
        Err("That saved answer no longer exists. Reload the list and try again.".to_string())
    );
}

#[test]
fn screening_answer_lengths_match_the_form_limits() {
    let long = |count| "a".repeat(count);
    assert_eq!(
        check_screening_answer_lengths(&long(200), &long(500), "text", Some(&long(500))),
        Ok(())
    );
    assert_eq!(
        check_screening_answer_lengths("salary", &long(2000), "textarea", None),
        Ok(())
    );
    for (pattern, answer, answer_type, notes, field) in [
        (
            long(201),
            long(1),
            "text",
            long(0),
            "Question wording can be up to 200",
        ),
        (
            long(1),
            long(501),
            "yes_no",
            long(0),
            "Answer can be up to 500",
        ),
        (
            long(1),
            long(2001),
            "textarea",
            long(0),
            "Answer can be up to 2000",
        ),
        (
            long(1),
            long(1),
            "text",
            long(501),
            "Notes can be up to 500",
        ),
    ] {
        assert!(
            check_screening_answer_lengths(&pattern, &answer, answer_type, Some(&notes))
                .unwrap_err()
                .starts_with(field)
        );
    }
}
