//! Tests application statistics, including response and offer rate calculations.
#![allow(clippy::float_cmp)] // Tests compare exact computed values.

use super::*;

// ========================================
// Application stats tests
// ========================================

#[tokio::test]
async fn test_get_application_stats_empty() {
    let pool = crate::test_support::migrated_pool().await;
    let tracker = ApplicationTracker::new(pool);

    let stats = tracker.get_application_stats().await.unwrap();
    assert_eq!(stats.total, 0);
    assert_eq!(stats.response_rate, 0.0);
    assert_eq!(stats.offer_rate, 0.0);
    assert_eq!(stats.weekly_applications.len(), 0);
}

#[tokio::test]
async fn test_get_application_stats_comprehensive() {
    let pool = crate::test_support::migrated_pool().await;

    // Insert test jobs
    for i in 1..=10 {
        let hash = format!("test{}", i);
        sqlx::query("INSERT INTO jobs (hash, title, company, url, source) VALUES (?, 'Case Manager', 'CommunityCare', 'http://test.com', 'test')")
            .bind(&hash)
            .execute(&pool)
            .await
            .unwrap();
    }

    let tracker = ApplicationTracker::new(pool);

    // Create applications with various statuses
    let _app1 = tracker.create_application("test1").await.unwrap(); // to_apply
    let app2 = tracker.create_application("test2").await.unwrap();
    tracker
        .update_status(app2, ApplicationStatus::Applied)
        .await
        .unwrap();
    let app3 = tracker.create_application("test3").await.unwrap();
    tracker
        .update_status(app3, ApplicationStatus::Applied)
        .await
        .unwrap();
    tracker
        .update_status(app3, ApplicationStatus::PhoneInterview)
        .await
        .unwrap();
    let app4 = tracker.create_application("test4").await.unwrap();
    tracker
        .update_status(app4, ApplicationStatus::Applied)
        .await
        .unwrap();
    tracker
        .update_status(app4, ApplicationStatus::TechnicalInterview)
        .await
        .unwrap();
    let app5 = tracker.create_application("test5").await.unwrap();
    tracker
        .update_status(app5, ApplicationStatus::Applied)
        .await
        .unwrap();
    tracker
        .update_status(app5, ApplicationStatus::OfferReceived)
        .await
        .unwrap();
    let app6 = tracker.create_application("test6").await.unwrap();
    tracker
        .update_status(app6, ApplicationStatus::Applied)
        .await
        .unwrap();
    tracker
        .update_status(app6, ApplicationStatus::Rejected)
        .await
        .unwrap();

    let stats = tracker.get_application_stats().await.unwrap();

    assert_eq!(stats.total, 6);
    assert_eq!(stats.by_status.to_apply, 1);
    assert_eq!(stats.by_status.applied, 1);
    assert_eq!(stats.by_status.phone_interview, 1);
    assert_eq!(stats.by_status.technical_interview, 1);
    assert_eq!(stats.by_status.offer_received, 1);
    assert_eq!(stats.by_status.rejected, 1);

    // Response rate: 4 responses out of 5 applied = 80%
    assert!((stats.response_rate - 80.0).abs() < 0.1);

    // Offer rate: 1 offer out of 5 applied = 20%
    assert!((stats.offer_rate - 20.0).abs() < 0.1);
}

#[tokio::test]
async fn test_get_application_stats_response_rate_calculation() {
    let pool = crate::test_support::migrated_pool().await;

    for i in 1..=5 {
        let hash = format!("test{}", i);
        sqlx::query("INSERT INTO jobs (hash, title, company, url, source) VALUES (?, 'Case Manager', 'CommunityCare', 'http://test.com', 'test')")
            .bind(&hash)
            .execute(&pool)
            .await
            .unwrap();
    }

    let tracker = ApplicationTracker::new(pool);

    // 3 applied with no response
    for i in 1..=3 {
        let hash = format!("test{}", i);
        let app_id = tracker.create_application(&hash).await.unwrap();
        tracker
            .update_status(app_id, ApplicationStatus::Applied)
            .await
            .unwrap();
    }

    // 2 applied with response
    for i in 4..=5 {
        let hash = format!("test{}", i);
        let app_id = tracker.create_application(&hash).await.unwrap();
        tracker
            .update_status(app_id, ApplicationStatus::Applied)
            .await
            .unwrap();
        tracker
            .update_status(app_id, ApplicationStatus::PhoneInterview)
            .await
            .unwrap();
    }

    let stats = tracker.get_application_stats().await.unwrap();

    // Response rate: 2 responses out of 5 applied = 40%
    assert!((stats.response_rate - 40.0).abs() < 0.1);
}

#[tokio::test]
async fn test_get_application_stats_offer_rate_calculation() {
    let pool = crate::test_support::migrated_pool().await;

    for i in 1..=10 {
        let hash = format!("test{}", i);
        sqlx::query("INSERT INTO jobs (hash, title, company, url, source) VALUES (?, 'Case Manager', 'CommunityCare', 'http://test.com', 'test')")
            .bind(&hash)
            .execute(&pool)
            .await
            .unwrap();
    }

    let tracker = ApplicationTracker::new(pool);

    // 8 applied with no offer
    for i in 1..=8 {
        let hash = format!("test{}", i);
        let app_id = tracker.create_application(&hash).await.unwrap();
        tracker
            .update_status(app_id, ApplicationStatus::Applied)
            .await
            .unwrap();
    }

    // 2 applied with offers
    for i in 9..=10 {
        let hash = format!("test{}", i);
        let app_id = tracker.create_application(&hash).await.unwrap();
        tracker
            .update_status(app_id, ApplicationStatus::Applied)
            .await
            .unwrap();
        tracker
            .update_status(app_id, ApplicationStatus::OfferReceived)
            .await
            .unwrap();
    }

    let stats = tracker.get_application_stats().await.unwrap();

    // Offer rate: 2 offers out of 10 applied = 20%
    assert!((stats.offer_rate - 20.0).abs() < 0.1);
}
