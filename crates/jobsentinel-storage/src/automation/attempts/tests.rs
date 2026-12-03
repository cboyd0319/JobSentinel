//! Tests creating automation attempts, updating their status, and marking them submitted.

use super::*;

#[tokio::test]
async fn test_create_automation_attempt() {
    let pool = crate::test_support::migrated_pool().await;
    let manager = AutomationManager::new(pool);

    // Create test job first
    sqlx::query(
            "INSERT INTO jobs (hash, title, company, location, description, url, score, source) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind("test_hash")
        .bind("Care Coordinator")
        .bind("Community Care Network")
        .bind("Remote")
        .bind("Test description")
        .bind("https://example.com")
        .bind(0.9)
        .bind("greenhouse")
        .execute(&manager.db)
        .await
        .unwrap();

    let attempt_id = manager
        .create_attempt("test_hash", AtsPlatform::Greenhouse)
        .await
        .unwrap();

    assert!(attempt_id > 0);

    let attempt = manager.get_attempt(attempt_id).await.unwrap();
    assert_eq!(attempt.job_hash, "test_hash");
    assert_eq!(attempt.status, AutomationStatus::Pending);
    assert_eq!(attempt.ats_platform, AtsPlatform::Greenhouse);
}

#[tokio::test]
async fn test_update_attempt_status() {
    let pool = crate::test_support::migrated_pool().await;
    let manager = AutomationManager::new(pool.clone());

    // Create test job
    sqlx::query(
            "INSERT INTO jobs (hash, title, company, location, description, url, score, source) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind("test_hash")
        .bind("Program Coordinator")
        .bind("FreshMart")
        .bind("Remote")
        .bind("Desc")
        .bind("https://test.com")
        .bind(0.8)
        .bind("lever")
        .execute(&pool)
        .await
        .unwrap();

    let attempt_id = manager
        .create_attempt("test_hash", AtsPlatform::Lever)
        .await
        .unwrap();

    manager
        .update_status(attempt_id, AutomationStatus::Failed, Some("Test error"))
        .await
        .unwrap();

    let attempt = manager.get_attempt(attempt_id).await.unwrap();
    assert_eq!(attempt.status, AutomationStatus::Failed);
    assert_eq!(attempt.error_message, Some("Test error".to_string()));
}

#[tokio::test]
async fn test_mark_submitted() {
    let pool = crate::test_support::migrated_pool().await;
    let manager = AutomationManager::new(pool.clone());

    sqlx::query(
            "INSERT INTO jobs (hash, title, company, location, description, url, score, source) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind("test_hash")
        .bind("Program Coordinator")
        .bind("City Health Department")
        .bind("Remote")
        .bind("Desc")
        .bind("https://test.com")
        .bind(0.8)
        .bind("workday")
        .execute(&pool)
        .await
        .unwrap();

    let attempt_id = manager
        .create_attempt("test_hash", AtsPlatform::Workday)
        .await
        .unwrap();

    manager.mark_submitted(attempt_id).await.unwrap();

    let attempt = manager.get_attempt(attempt_id).await.unwrap();
    assert_eq!(attempt.status, AutomationStatus::Submitted);
    assert!(attempt.submitted_at.is_some());
}

#[tokio::test]
async fn every_detected_ats_platform_can_be_recorded() {
    use AtsPlatform::{
        AdpRecruiting, AshbyHq, BambooHr, BreezyHr, Bullhorn, Comeet, Eightfold, Freshteam,
        Greenhouse, Icims, JazzHr, JobScore, Jobvite, Jobylon, Lever, OracleRecruiting, Personio,
        Phenom, Pinpoint, Recruitee, Rippling, SmartRecruiters, SuccessFactors, Taleo, Teamtailor,
        Ukg, Unknown, Workable, Workday, ZohoRecruit,
    };
    let platforms = [
        Greenhouse,
        Lever,
        Workday,
        SmartRecruiters,
        Workable,
        Recruitee,
        Taleo,
        Icims,
        BambooHr,
        AshbyHq,
        BreezyHr,
        JazzHr,
        Bullhorn,
        Jobvite,
        Teamtailor,
        SuccessFactors,
        OracleRecruiting,
        Phenom,
        Personio,
        Comeet,
        Jobylon,
        Eightfold,
        AdpRecruiting,
        Ukg,
        Rippling,
        ZohoRecruit,
        Freshteam,
        Pinpoint,
        JobScore,
        Unknown,
    ];
    // A new platform must be added to the list above, and so to the schema check, to compile.
    for platform in &platforms {
        match platform {
            Greenhouse | Lever | Workday | SmartRecruiters | Workable | Recruitee | Taleo
            | Icims | BambooHr | AshbyHq | BreezyHr | JazzHr | Bullhorn | Jobvite | Teamtailor
            | SuccessFactors | OracleRecruiting | Phenom | Personio | Comeet | Jobylon
            | Eightfold | AdpRecruiting | Ukg | Rippling | ZohoRecruit | Freshteam | Pinpoint
            | JobScore | Unknown => {}
        }
    }
    let manager = AutomationManager::new(crate::test_support::migrated_pool().await);
    sqlx::query("INSERT INTO jobs (hash, title, company, url, score, source) VALUES ('job', 'Role', 'Co', 'https://example.com', 0.5, 'manual')")
        .execute(&manager.db)
        .await
        .unwrap();

    for platform in platforms {
        let id = manager
            .create_attempt("job", platform.clone())
            .await
            .unwrap();
        assert_eq!(
            manager.get_attempt(id).await.unwrap().ats_platform,
            platform
        );
    }
}

#[tokio::test]
async fn daily_attempt_count_ignores_earlier_days() {
    let manager = AutomationManager::new(crate::test_support::migrated_pool().await);
    sqlx::query("INSERT INTO jobs (hash, title, company, url, score, source) VALUES ('job', 'Role', 'Co', 'https://example.com', 0.5, 'manual')")
        .execute(&manager.db)
        .await
        .unwrap();
    let old = manager
        .create_attempt("job", AtsPlatform::Lever)
        .await
        .unwrap();
    manager
        .create_attempt("job", AtsPlatform::Lever)
        .await
        .unwrap();
    sqlx::query(
        "UPDATE application_attempts SET created_at = datetime('now', '-2 days') WHERE id = ?",
    )
    .bind(old)
    .execute(&manager.db)
    .await
    .unwrap();

    assert_eq!(manager.count_attempts_created_today().await.unwrap(), 1);
}
