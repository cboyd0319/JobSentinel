<!-- Explains how JobSentinel Rust code chooses error types, logs failures, and shows safe user-facing errors. -->

# Error Handling Guide

**Comprehensive error handling strategy for JobSentinel**

---

## Table of Contents

- [Philosophy](#philosophy)
- [Error Types](#error-types)
- [When to Use What](#when-to-use-what)
- [Error Patterns](ERROR_HANDLING_PATTERNS.md)
- [Logging Strategy](#logging-strategy)
- [User-Facing Errors](#user-facing-errors)

---

## Philosophy

> **"Errors are not exceptional; they're part of normal operation."**

JobSentinel treats errors as first-class citizens:

1. **Errors are typed**: We use Rust's type system to distinguish error categories
2. **Errors carry context**: Every error explains what went wrong and where
3. **Errors are recoverable**: Graceful degradation over crashes
4. **Errors are logged**: All errors are traced for debugging

---

## Error Types

### 1. Domain-Specific Errors with Controlled Display

**Use for**: Module-specific errors with rich context, user-friendly messages,
and safe display output for logs or stored health rows.

**Reference:** `ScraperError` in `crates/jobsentinel-sources/src/scrapers/error.rs`.
Each variant carries context fields, `Display` routes URLs through
`sanitize_url_for_logging`, and constructors such as `ScraperError::http_status`,
`ScraperError::parse`, and `ScraperError::from_external` build it.

**Benefits:**

- Type-safe error handling with rich context
- Explicit display and source chaining where sensitive fields need sanitizing
- URL sanitization to prevent information leakage
- Pattern matching support

### 2. `thiserror` - Library Errors (Legacy Pattern)

**Use for**: Simple library errors (being phased out in favor of domain-specific errors)

From `crates/jobsentinel-sources/src/job_page/types.rs`:

```rust
use thiserror::Error;

#[derive(Debug, Error)]
pub enum JobPageParseError {
    #[error("No Schema.org JobPosting data found at URL")]
    NoSchemaOrgData,

    #[error("Multiple JobPosting objects found")]
    MultipleJobPostings(usize),

    #[error("HTML parsing failed")]
    HtmlParseError(String),
}
```

**Benefits:**

- Type-safe error handling
- Automatic `From` implementations
- Good error messages
- Pattern matching support

### 3. `anyhow` - Application Errors

**Use for**: Errors in application code where you want context

```rust
use anyhow::{Context, Result};

pub async fn scrape_company(url: &str) -> Result<Vec<Job>> {
    let response = client.get(url)
        .send()
        .await
        .context("Failed to fetch company page")?;

    let html = response.text()
        .await
        .context("Failed to read response body")?;

    parse_jobs(&html)
        .context(format!("Failed to parse jobs from {}", url))
}
```

**Benefits:**

- Easy context addition
- Error chaining
- Less boilerplate
- Good for application code

### 4. `Box<dyn std::error::Error>` - FFI/Dynamic Errors

**Use for**: Public API boundaries (Tauri commands, config loading)

```rust
impl Config {
    pub fn load(path: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        let content = std::fs::read_to_string(path)?;
        let config: Config = serde_json::from_str(&content)?;
        config.validate()?;
        Ok(config)
    }
}
```

**Benefits:**

- Works with any error type
- Simple to use
- Good for public APIs

---

## When to Use What

| Situation | Use | Example |
|-----------|-----|---------|
| Library with specific errors | Domain-specific error enum | `ScraperError` |
| Application logic | `anyhow` | Scheduler, command handlers |
| Public API boundaries | `Box<dyn Error>` | Config loading, Tauri commands |
| Cannot fail | Return value directly | Pure computation |

### Decision Tree

Use this sequence:

1. Library code that others will use: define a domain-specific error enum.
2. Domain error enum: include context fields, controlled `Display` output,
   and URL or sensitive-data sanitization.
3. Application code: use `anyhow::Result` with `.context()`.
4. Public API boundary: use `Box<dyn Error>` only where the caller needs a generic
   error type.

---

## Error Patterns

Detailed validation, network, degradation, cleanup, and context-chain examples live in [Error Handling Patterns](ERROR_HANDLING_PATTERNS.md).

## Logging Strategy

### Log Levels

```rust
use tracing::{trace, debug, info, warn, error};

// trace: Very detailed, development only
trace!("Parsing HTML element: {:#?}", element);

// debug: Useful for debugging, not in production
debug!("Computed hash for job: {}", hash);

// info: Important state changes, normal operation
info!("Scraping complete: {} jobs found", count);

// warn: Recoverable errors, degraded operation
warn!("Failed to scrape company {}: {}. Continuing...", name, err);

// error: Unrecoverable errors, requires attention
error!("Database connection failed: {}", err);
```

### Structured Logging

```rust
use tracing::{error, info};

// Good: structured fields
info!(
    company = %company.name,
    jobs_count = jobs.len(),
    duration_ms = start.elapsed().as_millis(),
    "Scraping complete"
);

// Bad: string interpolation only
info!("Scraping {} complete: {} jobs in {}ms",
    company.name, jobs.len(), start.elapsed().as_millis());
```

**Benefits of structured logging:**

- Queryable in log aggregators
- Better for monitoring/alerting
- Easier to parse programmatically

### Error Logging Pattern

```rust
match dangerous_operation().await {
    Ok(result) => {
        info!("Operation succeeded: {:?}", result);
        result
    }
    Err(e) => {
        error!(
            error = %e,
            context = "dangerous_operation",
            "Operation failed"
        );
        return Err(e);
    }
}
```

---

## User-Facing Errors

**Security Considerations:**

- URL sanitization removes credentials, query parameters, and fragments before
  error display or logging
- Error messages never expose internal paths or secrets
- Stack traces logged but not shown to users

### Error Message Guidelines

**Do:**

- Explain what happened
- Suggest next steps
- Be specific when possible
- Use plain language

**Do not:**

- Show stack traces to users
- Use technical jargon
- Blame the user
- Be vague ("An error occurred")

**Examples:**

| Bad | Good |
| --- | ---- |
| "Error" | "Failed to save configuration. Please check file permissions." |
| "HTTP 404" | "Company page not found. This company may no longer be hiring." |
| "Validation failed" | "Salary must be between $0 and $10,000,000." |
| "Database error" | "Unable to save job. Please make sure the app has write permissions." |

---

## Error Recovery Strategies

### 1. Retry Transient Network Failures

Scrapers send requests through `send_external_http_text_with_retry` in
`crates/jobsentinel-network/src/external_request.rs`, which owns retry policy.

### 2. Fallback Values

```rust
fn auto_search_interval_minutes(&self) -> u64 {
    u64::from(self.config.auto_refresh.interval_minutes).max(1) // Never below 1 minute
}
```

### 3. Partial Success

```rust
pub struct ScrapingResult {
    pub jobs_found: usize,
    pub jobs_new: usize,
    pub errors: Vec<String>, // Collect errors, don't fail entirely
}
```

---

## Testing Error Paths

### Test Both Success and Failure

```rust
#[test]
fn test_negative_salary_floor_fails() {
    let mut config = create_valid_config();
    config.salary_floor_usd = -1000;

    let result = config.validate();
    assert!(result.is_err(), "Negative salary should fail");
    assert!(result.unwrap_err().to_string().contains("negative"));
}

#[test]
fn test_valid_salary_floor_passes() {
    let mut config = create_valid_config();
    config.salary_floor_usd = 150000;

    assert!(config.validate().is_ok());
}
```

### Test Error Messages

```rust
#[test]
fn test_error_message_quality() {
    let err = validate_webhook_url("http://evil.com");

    assert!(err.is_err());
    let msg = err.unwrap_err().to_string();

    // Verify error message quality
    assert!(msg.contains("HTTPS"), "Should mention HTTPS requirement");
    assert!(msg.contains("hooks.slack.com"), "Should mention correct domain");
}
```

---

## Best Practices Summary

### Do

- Use appropriate error types (domain-specific `thiserror` vs `anyhow`)
- Add context to errors (`.context()` or structured fields)
- Sanitize URLs and sensitive data in error messages and logs
- Log errors with structured fields
- Provide user-friendly error messages
- Test error paths
- Clean up resources automatically (RAII)
- Fail fast on programmer errors (assertions)
- Degrade gracefully on external errors

### Do Not

- Use `.unwrap()` in production code
- Ignore errors silently
- Return generic error messages
- Mix error handling strategies
- Log sensitive data in errors
- Show stack traces to users
- Panic in library code
- Use error strings for control flow

---

## Resources

- [anyhow Documentation](https://docs.rs/anyhow/)
- [thiserror Documentation](https://docs.rs/thiserror/)
- [Rust Error Handling Book](https://doc.rust-lang.org/book/ch09-00-error-handling.html)
- [tracing Documentation](https://docs.rs/tracing/)
