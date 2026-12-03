//! Tests automatic reminders for interview and closing statuses and follow-up reminder deduplication.

use super::*;

// ========================================
// Auto-reminder tests for interview statuses
// ========================================

#[tokio::test]
async fn test_technical_interview_auto_sets_thank_you_reminder() {
    let pool = crate::test_support::migrated_pool().await;

    sqlx::query("INSERT INTO jobs (hash, title, company, url, source) VALUES ('test123', 'Case Manager', 'CommunityCare', 'http://test.com', 'test')")
        .execute(&pool)
        .await
        .unwrap();

    let tracker = ApplicationTracker::new(pool.clone());
    let app_id = tracker.create_application("test123").await.unwrap();

    tracker
        .update_status(app_id, ApplicationStatus::TechnicalInterview)
        .await
        .unwrap();

    let reminders = sqlx::query("SELECT * FROM application_reminders WHERE application_id = ?")
        .bind(app_id)
        .fetch_all(&pool)
        .await
        .unwrap();

    assert_eq!(reminders.len(), 1);
    assert!(reminders[0]
        .get::<Option<String>, _>("message")
        .as_ref()
        .unwrap()
        .contains("thank-you"));
}

#[tokio::test]
async fn test_onsite_interview_auto_sets_thank_you_reminder() {
    let pool = crate::test_support::migrated_pool().await;

    sqlx::query("INSERT INTO jobs (hash, title, company, url, source) VALUES ('test123', 'Case Manager', 'CommunityCare', 'http://test.com', 'test')")
        .execute(&pool)
        .await
        .unwrap();

    let tracker = ApplicationTracker::new(pool.clone());
    let app_id = tracker.create_application("test123").await.unwrap();

    tracker
        .update_status(app_id, ApplicationStatus::OnsiteInterview)
        .await
        .unwrap();

    let reminders = sqlx::query("SELECT * FROM application_reminders WHERE application_id = ?")
        .bind(app_id)
        .fetch_all(&pool)
        .await
        .unwrap();

    assert_eq!(reminders.len(), 1);
    assert!(reminders[0]
        .get::<Option<String>, _>("message")
        .as_ref()
        .unwrap()
        .contains("thank-you"));
}

#[tokio::test]
async fn test_screening_call_no_auto_reminder() {
    let pool = crate::test_support::migrated_pool().await;

    sqlx::query("INSERT INTO jobs (hash, title, company, url, source) VALUES ('test123', 'Case Manager', 'CommunityCare', 'http://test.com', 'test')")
        .execute(&pool)
        .await
        .unwrap();

    let tracker = ApplicationTracker::new(pool.clone());
    let app_id = tracker.create_application("test123").await.unwrap();

    tracker
        .update_status(app_id, ApplicationStatus::ScreeningCall)
        .await
        .unwrap();

    let reminders = sqlx::query("SELECT * FROM application_reminders WHERE application_id = ?")
        .bind(app_id)
        .fetch_all(&pool)
        .await
        .unwrap();

    // ScreeningCall is not in the auto-reminder list (line 301), so no reminders
    assert_eq!(reminders.len(), 0);
}

#[tokio::test]
async fn test_withdrawn_status_no_auto_reminder() {
    let pool = crate::test_support::migrated_pool().await;

    sqlx::query("INSERT INTO jobs (hash, title, company, url, source) VALUES ('test1', 'Case Manager', 'CommunityCare', 'http://test.com', 'test')")
        .execute(&pool)
        .await
        .unwrap();

    let tracker = ApplicationTracker::new(pool.clone());
    let app_id = tracker.create_application("test1").await.unwrap();

    tracker
        .update_status(app_id, ApplicationStatus::Withdrawn)
        .await
        .unwrap();

    let reminders = sqlx::query("SELECT * FROM application_reminders WHERE application_id = ?")
        .bind(app_id)
        .fetch_all(&pool)
        .await
        .unwrap();

    // Withdrawn is not in the auto-reminder list (line 301), so no reminders
    assert_eq!(reminders.len(), 0);
}

async fn tracker_with_application(hash: &str) -> (sqlx::SqlitePool, ApplicationTracker, i64) {
    let pool = crate::test_support::migrated_pool().await;
    sqlx::query("INSERT INTO jobs (hash, title, company, url, source) VALUES (?, 'Case Manager', 'CommunityCare', 'http://test.com', 'test')")
        .bind(hash)
        .execute(&pool)
        .await
        .unwrap();
    let tracker = ApplicationTracker::new(pool.clone());
    let app_id = tracker.create_application(hash).await.unwrap();
    (pool, tracker, app_id)
}

#[tokio::test]
async fn reentering_applied_keeps_one_open_follow_up() {
    let (pool, tracker, app_id) = tracker_with_application("undo-redo").await;
    for status in [
        ApplicationStatus::Applied,
        ApplicationStatus::ToApply,
        ApplicationStatus::Applied,
    ] {
        tracker.update_status(app_id, status).await.unwrap();
    }

    let open: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM application_reminders WHERE application_id = ? AND completed = 0",
    )
    .bind(app_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(open, 1);
}

#[tokio::test]
async fn closed_application_reminders_are_not_pending() {
    use ApplicationStatus::*;
    for next in [
        ToApply,
        ScreeningCall,
        PhoneInterview,
        TechnicalInterview,
        OnsiteInterview,
        OfferReceived,
        OfferAccepted,
        OfferRejected,
        Rejected,
        Ghosted,
        Withdrawn,
    ] {
        let (pool, tracker, app_id) = tracker_with_application("closed-role").await;
        tracker.update_status(app_id, Applied).await.unwrap();
        sqlx::query("UPDATE application_reminders SET reminder_time = '2026-01-01T00:00:00+00:00' WHERE application_id = ?")
            .bind(app_id)
            .execute(&pool)
            .await
            .unwrap();
        assert_eq!(tracker.get_pending_reminders().await.unwrap().len(), 1);

        tracker.update_status(app_id, next).await.unwrap();
        let expected = usize::from(!next.is_terminal());
        assert_eq!(
            tracker.get_pending_reminders().await.unwrap().len(),
            expected,
            "{next} pending reminders must follow ApplicationStatus::is_terminal"
        );
    }
}
