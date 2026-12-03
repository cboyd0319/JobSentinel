//! Tests the background scheduler loop, its status updates, and its shutdown.

use super::*;
use crate::desktop::SchedulerStatus;
use std::sync::atomic::{AtomicUsize, Ordering};

#[tokio::test]
async fn scheduled_checks_follow_the_visible_auto_search_interval() {
    let mut config = create_test_config();
    config.auto_refresh.interval_minutes = 15;
    let database = Database::connect_memory().await.unwrap();
    database.migrate().await.unwrap();
    let scheduler = Arc::new(Scheduler::new(Arc::new(config), Arc::new(database)));
    let status = Arc::new(RwLock::new(SchedulerStatus::default()));
    let cycles = Arc::new(AtomicUsize::new(0));
    let handle = tokio::spawn({
        let (scheduler, status, cycles) = (scheduler.clone(), status.clone(), cycles.clone());
        async move {
            let on_cycle = |_: &ScrapingResult| {
                cycles.fetch_add(1, Ordering::Relaxed);
            };
            scheduler.start(&status, on_cycle).await
        }
    });

    let (last_run, next_run) = tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let current = status.read().await.clone();
            if let (Some(last), Some(next)) = (current.last_run, current.next_run) {
                break (last, next);
            }
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap();
    assert_eq!(next_run - last_run, chrono::Duration::minutes(15));
    assert_eq!(cycles.load(Ordering::Relaxed), 1);

    scheduler.shutdown().unwrap();
    handle.await.unwrap().unwrap();
    let stopped = status.read().await.clone();
    assert!(!stopped.is_running);
    assert!(stopped.next_run.is_none());
}

// ========================================
// Scheduler Start Loop Coverage Tests
// ========================================

#[tokio::test]
async fn test_scheduler_start_logs_interval() {
    // Tests lines 99-100 (logging with scraping_interval_hours)
    let mut config = create_test_config();
    config.scraping_interval_hours = 3;
    let config = Arc::new(config);
    let db = Database::connect_memory().await.unwrap();
    db.migrate().await.unwrap();
    let database = Arc::new(db);

    let scheduler = Arc::new(Scheduler::new(Arc::clone(&config), Arc::clone(&database)));
    let scheduler_clone = Arc::clone(&scheduler);

    // Start scheduler (it will log the interval)
    let handle =
        tokio::spawn(async move { scheduler_clone.start(&Default::default(), |_| {}).await });

    // Give it time to log startup message
    tokio::time::sleep(Duration::from_millis(100)).await;

    // Shutdown
    scheduler.shutdown().unwrap();

    let result = tokio::time::timeout(Duration::from_secs(5), handle).await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_scheduler_start_successful_cycle_logging() {
    // Tests line 109 (success case logging with stats)
    let config = Arc::new(create_test_config());
    let db = Database::connect_memory().await.unwrap();
    db.migrate().await.unwrap();
    let database = Arc::new(db);

    let scheduler = Arc::new(Scheduler::new(Arc::clone(&config), Arc::clone(&database)));
    let scheduler_clone = Arc::clone(&scheduler);

    // Start scheduler - will run one cycle and log success
    let handle =
        tokio::spawn(async move { scheduler_clone.start(&Default::default(), |_| {}).await });

    // Let it complete first cycle
    tokio::time::sleep(Duration::from_millis(200)).await;

    // Shutdown
    scheduler.shutdown().unwrap();

    let result = tokio::time::timeout(Duration::from_secs(5), handle).await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_scheduler_start_with_errors_logging() {
    // Tests lines 116-118 (error logging during cycle)
    let mut config = create_test_config();
    // Configure invalid URLs to trigger errors
    config.greenhouse_urls = vec!["https://boards.greenhouse.io/invalid-company-9999".to_string()];
    let config = Arc::new(config);
    let db = Database::connect_memory().await.unwrap();
    db.migrate().await.unwrap();
    let database = Arc::new(db);

    let scheduler = Arc::new(Scheduler::new(Arc::clone(&config), Arc::clone(&database)));
    let scheduler_clone = Arc::clone(&scheduler);

    // Start scheduler
    let handle =
        tokio::spawn(async move { scheduler_clone.start(&Default::default(), |_| {}).await });

    // Let it complete first cycle (with errors)
    tokio::time::sleep(Duration::from_millis(200)).await;

    // Shutdown
    scheduler.shutdown().unwrap();

    let result = tokio::time::timeout(Duration::from_secs(5), handle).await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_scheduler_start_next_cycle_logging() {
    // Tests lines 127-128 (next cycle timing log)
    let mut config = create_test_config();
    config.scraping_interval_hours = 12;
    let config = Arc::new(config);
    let db = Database::connect_memory().await.unwrap();
    db.migrate().await.unwrap();
    let database = Arc::new(db);

    let scheduler = Arc::new(Scheduler::new(Arc::clone(&config), Arc::clone(&database)));
    let scheduler_clone = Arc::clone(&scheduler);

    // Start scheduler
    let handle =
        tokio::spawn(async move { scheduler_clone.start(&Default::default(), |_| {}).await });

    // Let it complete first cycle and log next cycle timing
    tokio::time::sleep(Duration::from_millis(200)).await;

    // Shutdown
    scheduler.shutdown().unwrap();

    let result = tokio::time::timeout(Duration::from_secs(5), handle).await;
    assert!(result.is_ok());
}
