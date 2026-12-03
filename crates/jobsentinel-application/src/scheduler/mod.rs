//! Runs scheduled source checks and coordinates their shutdown and recovery.

use anyhow::Result;
use chrono::Utc;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use std::time::Duration;
use tokio::{sync::RwLock, time};

use crate::desktop::SchedulerStatus;

// Module declarations
mod pipeline;
mod types;
mod workers;

// Re-exports
pub use types::{ScheduleConfig, Scheduler, ScrapingResult};

impl Scheduler {
    pub fn new(
        config: Arc<crate::config::Config>,
        database: Arc<jobsentinel_storage::Database>,
    ) -> Self {
        Self::new_shared(Arc::new(RwLock::new((*config).clone())), database)
    }

    pub fn new_shared(
        config: Arc<RwLock<crate::config::Config>>,
        database: Arc<jobsentinel_storage::Database>,
    ) -> Self {
        let credentials = Arc::new(crate::credentials::CredentialService::new(
            database.credentials(),
        ));
        Self::new_shared_with_credentials(config, database, credentials)
    }

    pub fn new_shared_with_credentials(
        config: Arc<RwLock<crate::config::Config>>,
        database: Arc<jobsentinel_storage::Database>,
        credentials: Arc<crate::credentials::CredentialService>,
    ) -> Self {
        let (shutdown_tx, _) = tokio::sync::broadcast::channel(1);
        Self {
            config,
            database,
            credentials,
            shutdown_tx,
            shutdown_requested: AtomicBool::new(false),
            scrape_lock: Arc::new(tokio::sync::Mutex::new(())),
        }
    }

    /// Get a shutdown signal receiver
    ///
    /// This can be used to gracefully stop the scheduler
    pub fn subscribe_shutdown(&self) -> tokio::sync::broadcast::Receiver<()> {
        let receiver = self.shutdown_tx.subscribe();
        if self.is_shutdown_requested() {
            self.shutdown_tx.send(()).ok();
        }
        receiver
    }

    /// Shutdown the scheduler gracefully
    pub fn shutdown(&self) -> Result<()> {
        tracing::info!("Shutting down scheduler");
        self.shutdown_requested.store(true, Ordering::Release);
        self.shutdown_tx.send(()).ok();
        Ok(())
    }

    /// Stop accepting cycles and await scheduler-owned writes already in progress.
    /// Other application writers must be quiesced separately before update handoff.
    pub async fn shutdown_and_wait(&self) -> Result<()> {
        self.shutdown()?;
        let _guard = self.scrape_lock.lock().await;
        Ok(())
    }

    /// Reconcile source checks interrupted before their terminal audit write.
    pub async fn recover_interrupted_runs(&self) -> Result<u64> {
        if self.is_shutdown_requested() {
            return Ok(0);
        }
        let _guard = self.scrape_lock.lock().await;
        if self.is_shutdown_requested() {
            return Ok(0);
        }
        let scraper_runs = crate::health::interrupt_running_runs(&self.database)
            .await
            .map_err(|_| anyhow::anyhow!("Could not recover interrupted source checks"))?;
        let request_attempts = crate::health::interrupt_started_source_requests(&self.database)
            .await
            .map_err(|_| anyhow::anyhow!("Could not recover interrupted source requests"))?;
        Ok(scraper_runs.saturating_add(request_attempts))
    }

    /// Run the background source-check loop until shutdown, keeping `status` current and
    /// calling `on_cycle` after each cycle once `status` shows the next run.
    pub async fn start(
        &self,
        status: &RwLock<SchedulerStatus>,
        on_cycle: impl Fn(&ScrapingResult),
    ) -> Result<()> {
        let mut shutdown_rx = self.subscribe_shutdown();
        let interrupted_runs = self.recover_interrupted_runs().await?;
        if interrupted_runs > 0 {
            tracing::warn!(
                interrupted_runs,
                "Recovered interrupted source checks before scheduler start"
            );
        }

        while !self.is_shutdown_requested() {
            let schedule = {
                let config = self.config.read().await;
                ScheduleConfig::from(&*config)
            };
            status.write().await.next_run = None;
            let wait = if schedule.enabled {
                status.write().await.is_running = true;
                let result = match self.run_scraping_cycle().await {
                    Ok(result) => {
                        tracing::info!(
                            "Scraping cycle complete: {} jobs found, {} new, {} high matches, {} alerts sent",
                            result.jobs_found,
                            result.jobs_new,
                            result.high_matches,
                            result.alerts_sent
                        );
                        result
                    }
                    Err(_e) => {
                        tracing::error!("Scraping cycle failed");
                        ScrapingResult::default()
                    }
                };
                let interval = Duration::from_mins(schedule.interval_minutes.max(1));
                let now = Utc::now();
                {
                    let mut status = status.write().await;
                    status.is_running = false;
                    status.last_run = Some(now);
                    status.next_run = chrono::Duration::from_std(interval)
                        .ok()
                        .and_then(|interval| now.checked_add_signed(interval));
                }
                on_cycle(&result);
                interval
            } else {
                Duration::from_mins(1)
            };

            tokio::select! {
                _ = time::sleep(wait) => {}
                _ = shutdown_rx.recv() => break,
            }
        }

        let mut status = status.write().await;
        status.is_running = false;
        status.next_run = None;
        tracing::info!("Scheduler stopped");
        Ok(())
    }
}

// Tests
#[cfg(test)]
mod tests;
