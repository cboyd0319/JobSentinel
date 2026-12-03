<!-- Shows Rust error handling patterns for validation, scraper requests, partial results, cleanup, and context. -->

# Error Handling Patterns

Use these implementation patterns after choosing the error type and boundary described in [Error Handling Guide](ERROR_HANDLING.md).

## Patterns

### Pattern 1: Validation Errors

```rust
fn validate(&self) -> Result<(), Box<dyn std::error::Error>> {
    if self.salary_floor_usd < 0 {
        return Err("Salary floor cannot be negative".into());
    }

    if self.immediate_alert_threshold < 0.0 || self.immediate_alert_threshold > 1.0 {
        return Err("Immediate alert threshold must be between 0.0 and 1.0".into());
    }

    Ok(())
}
```

**Pattern:**

- Early returns for invalid states
- Clear error messages
- Return descriptive errors

### Pattern 2: Network Errors with Retry and Structured Errors

From `crates/jobsentinel-sources/src/scrapers/remoteok.rs`:

```rust
async fn fetch_jobs(&self) -> ScraperResult {
    self.rate_limiter
        .acquire_paced("remoteok", self.request_limit_per_hour)
        .await?;

    let url = "https://remoteok.com/api";

    let response = send_external_http_text_with_retry(Self::request(url))
        .await
        .map_err(|error| ScraperError::from_external("remoteok", error))?;

    if !(200..300).contains(&response.status) {
        return Err(ScraperError::http_status(
            response.status,
            url,
            format!("RemoteOK API failed: {}", response.status),
        ));
    }

    let json: serde_json::Value = ScraperError::parse_json(url, &response.body)?;
    // ...
}
```

**Pattern:**

- Wait for the source's paced request window before each request
- Let the shared external transport retry transient failures
- Map transport, status, and parse failures to `ScraperError` constructors
- Rely on `ScraperError` display output to sanitize URLs

### Pattern 3: Graceful Degradation with Structured Errors

```rust
pub async fn scrape(&self) -> Result<Vec<Job>, ScraperError> {
    let mut all_jobs = Vec::new();
    let mut errors = Vec::new();

    for company in &self.companies {
        match self.scrape_company(company).await {
            Ok(jobs) => {
                tracing::info!(
                    company = %company.name,
                    jobs_count = jobs.len(),
                    "Successfully scraped company"
                );
                all_jobs.extend(jobs);
            }
            Err(e) => {
                tracing::warn!(
                    company = %company.name,
                    error = %e,
                    "Failed to scrape company"
                );
                errors.push((company.name.clone(), e));
                // Continue with other companies
            }
        }
    }

    // Return partial results even if some scrapers failed
    if !all_jobs.is_empty() || errors.is_empty() {
        Ok(all_jobs)
    } else {
        // All scrapers failed - return first error
        Err(errors.into_iter().next().unwrap().1)
    }
}
```

**Pattern:**

- Log errors with structured fields
- Return partial results
- Don't let one failure stop everything

### Pattern 4: Resource Cleanup

```rust
pub async fn run_scraping_cycle(&self) -> Result<ScrapingResult> {
    // Create resources
    let _guard = self.acquire_lock().await?;

    // Do work (errors here will auto-release lock via Drop)
    let jobs = self.fetch_jobs().await?;
    let results = self.process_jobs(jobs).await?;

    Ok(results)
    // Lock automatically released when _guard drops
}
```

**Pattern:**

- Use RAII for cleanup
- Leverage Rust's ownership
- Automatic cleanup on error

### Pattern 5: Error Context Chain

```rust
pub async fn save_config(&self, path: &Path) -> Result<()> {
    self.validate()
        .context("Config validation failed")?;

    let content = serde_json::to_string_pretty(self)
        .context("Failed to serialize config to JSON")?;

    if let Some(parent) = path.parent() {
        ensure_private_dir(parent)
            .context("Failed to create config directory")?;
    }

    let mut temp = tempfile::NamedTempFile::new_in(
        path.parent().context("Config path must have a parent directory")?,
    )
    .context("Failed to create temporary config file")?;
    temp.write_all(content.as_bytes())
        .context("Failed to write temporary config file")?;
    temp.as_file()
        .sync_all()
        .context("Failed to flush temporary config file")?;
    temp.into_temp_path()
        .persist(path)
        .map_err(|err| err.error)
        .context("Failed to replace config file")?;

    Ok(())
}
```

**Pattern:**

- Add context at each step
- Build error chain from bottom up
- Include relevant details in context, but do not include raw local paths or secrets

---
