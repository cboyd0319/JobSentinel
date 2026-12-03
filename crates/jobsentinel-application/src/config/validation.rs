//! Validates configuration values and collects every field error for the caller.

mod alerts;
mod external_ai;
mod scrapers;

use super::types::Config;
use super::validation_error::{ValidationError, ValidationErrors};
use jobsentinel_domain::normalize_country_code;
use jobsentinel_security::validate_external_https_url;
use jobsentinel_sources::{parse_greenhouse_company_url, parse_lever_company_url};

const MIN_BOOKMARKLET_PORT: u16 = 1024;
const MAX_BOOKMARKLET_PORT: u16 = u16::MAX;

pub(super) fn validate_config(config: &Config) -> Result<(), Box<dyn std::error::Error>> {
    let mut errors = ValidationErrors::new();

    validate_core_settings(config, &mut errors);
    validate_salary(config, &mut errors);
    validate_lists(config, &mut errors);
    validate_location(config, &mut errors);
    alerts::validate_alerts(config, &mut errors);
    scrapers::validate_scrapers(config, &mut errors);
    external_ai::validate_external_ai(config, &mut errors);
    validate_urls(config, &mut errors);

    if errors.is_empty() {
        Ok(())
    } else {
        Err(Box::new(errors))
    }
}

fn validate_core_settings(config: &Config, errors: &mut ValidationErrors) {
    // Validate immediate alert threshold (must be between 0.0 and 1.0)
    if !(0.0..=1.0).contains(&config.immediate_alert_threshold) {
        errors.add(ValidationError::out_of_range(
            "immediate_alert_threshold",
            config.immediate_alert_threshold,
            Some(0.0),
            Some(1.0),
        ));
    }

    // Validate scraping interval (must be at least 1 hour, max 168 hours/1 week)
    if config.scraping_interval_hours < 1 || config.scraping_interval_hours > 168 {
        errors.add(ValidationError::out_of_range(
            "scraping_interval_hours",
            config.scraping_interval_hours,
            Some(1_u64),
            Some(168_u64),
        ));
    }

    if config.auto_refresh.enabled && config.auto_refresh.interval_minutes == 0 {
        errors.add(ValidationError::out_of_range(
            "auto_refresh.interval_minutes",
            config.auto_refresh.interval_minutes,
            Some(1_u32),
            None::<u32>,
        ));
    }

    if config.bookmarklet_port < MIN_BOOKMARKLET_PORT {
        errors.add(ValidationError::out_of_range(
            "bookmarklet_port",
            config.bookmarklet_port,
            Some(MIN_BOOKMARKLET_PORT),
            Some(MAX_BOOKMARKLET_PORT),
        ));
    }
}

/// Validate salary configuration
fn validate_salary(config: &Config, errors: &mut ValidationErrors) {
    // Validate salary floor (must be non-negative)
    if config.salary_floor_usd < 0 {
        errors.add(ValidationError::out_of_range(
            "salary_floor_usd",
            config.salary_floor_usd,
            Some(0_i64),
            Some(10_000_000_i64),
        ));
    }

    // Validate salary is reasonable (less than $10M USD)
    if config.salary_floor_usd > 10_000_000 {
        errors.add(ValidationError::out_of_range(
            "salary_floor_usd",
            config.salary_floor_usd,
            Some(0_i64),
            Some(10_000_000_i64),
        ));
    }

    // Validate salary_target_usd if set
    if let Some(target) = config.salary_target_usd {
        if target < 0 {
            errors.add(ValidationError::out_of_range(
                "salary_target_usd",
                target,
                Some(0_i64),
                Some(10_000_000_i64),
            ));
        }
        if target > 10_000_000 {
            errors.add(ValidationError::out_of_range(
                "salary_target_usd",
                target,
                Some(0_i64),
                Some(10_000_000_i64),
            ));
        }
        // Validate that target >= floor
        if target < config.salary_floor_usd {
            errors.add(ValidationError::inconsistent_values(
                "salary_target_usd",
                "salary_floor_usd",
                format!(
                    "salary_target_usd ({}) must be >= salary_floor_usd ({})",
                    target, config.salary_floor_usd
                ),
            ));
        }
    }
}

/// Validate lists (title allowlist/blocklist, keywords, companies)
fn validate_lists(config: &Config, errors: &mut ValidationErrors) {
    const TITLE_MAX: usize = 200;
    const KEYWORD_MAX: usize = 100;
    const COMPANY_MAX: usize = 200;

    for (field, values, max_length, allow_empty) in [
        ("title_allowlist", &config.title_allowlist, TITLE_MAX, false),
        ("title_blocklist", &config.title_blocklist, TITLE_MAX, true),
        ("keywords_boost", &config.keywords_boost, KEYWORD_MAX, false),
        (
            "keywords_exclude",
            &config.keywords_exclude,
            KEYWORD_MAX,
            false,
        ),
        (
            "preferred_companies",
            &config.preferred_companies,
            COMPANY_MAX,
            false,
        ),
        (
            "blocked_companies",
            &config.blocked_companies,
            COMPANY_MAX,
            false,
        ),
    ] {
        validate_string_list(errors, field, values, max_length, allow_empty);
    }
}

/// Validate list size and each entry's length, rejecting empty entries unless allowed.
fn validate_string_list(
    errors: &mut ValidationErrors,
    field: &str,
    values: &[String],
    max_length: usize,
    allow_empty: bool,
) {
    const MAX_ARRAY_SIZE: usize = 500;

    if values.len() > MAX_ARRAY_SIZE {
        errors.add(ValidationError::too_many_elements(
            field,
            values.len(),
            MAX_ARRAY_SIZE,
        ));
    }
    for (i, value) in values.iter().enumerate() {
        if value.is_empty() && !allow_empty {
            errors.add(ValidationError::empty_string(format!("{field}[{i}]")));
        } else if value.len() > max_length {
            errors.add(ValidationError::too_long(
                format!("{field}[{i}]"),
                value.len(),
                max_length,
            ));
        }
    }
}

/// Validate location preferences
fn validate_location(config: &Config, errors: &mut ValidationErrors) {
    const MAX_COUNTRY_LENGTH: usize = 50;

    let location = &config.location_preferences;
    let cities = ("location_preferences.cities", &location.cities, 100);
    let states = ("location_preferences.states", &location.states, 50);
    for (field, values, max_length) in [cities, states] {
        validate_string_list(errors, field, values, max_length, true);
    }

    // Validate country
    if config.location_preferences.country.len() > MAX_COUNTRY_LENGTH {
        errors.add(ValidationError::too_long(
            "location_preferences.country",
            config.location_preferences.country.len(),
            MAX_COUNTRY_LENGTH,
        ));
    }

    if let Some(search_country) = &config.location_preferences.search_country {
        if search_country.len() != 2
            || normalize_country_code(search_country) != Some(search_country.as_str())
        {
            errors.add(ValidationError::invalid_value(
                "location_preferences.search_country",
                search_country,
                "must be a recognized uppercase ISO alpha-2 country code",
            ));
        }
    }

    // Validate that at least one location type is enabled
    if !config.location_preferences.allow_remote
        && !config.location_preferences.allow_hybrid
        && !config.location_preferences.allow_onsite
    {
        errors.add(ValidationError::invalid_value(
            "location_preferences",
            "all disabled",
            "at least one of allow_remote, allow_hybrid, or allow_onsite must be true",
        ));
    }
}

/// Validate URL configurations
fn validate_urls(config: &Config, errors: &mut ValidationErrors) {
    const MAX_COMPANY_URLS: usize = 100;
    const MAX_URL_LENGTH: usize = 500;

    // Validate Greenhouse URLs
    if config.greenhouse_urls.len() > MAX_COMPANY_URLS {
        errors.add(ValidationError::too_many_elements(
            "greenhouse_urls",
            config.greenhouse_urls.len(),
            MAX_COMPANY_URLS,
        ));
    }
    for (i, url) in config.greenhouse_urls.iter().enumerate() {
        if url.is_empty() {
            errors.add(ValidationError::empty_string(format!(
                "greenhouse_urls[{}]",
                i
            )));
        } else if url.len() > MAX_URL_LENGTH {
            errors.add(ValidationError::too_long(
                format!("greenhouse_urls[{}]", i),
                url.len(),
                MAX_URL_LENGTH,
            ));
        } else if let Err(reason) = parse_greenhouse_company_url(url) {
            errors.add(ValidationError::invalid_url(
                format!("greenhouse_urls[{}]", i),
                url,
                reason,
            ));
        }
    }

    // Validate Lever URLs
    if config.lever_urls.len() > MAX_COMPANY_URLS {
        errors.add(ValidationError::too_many_elements(
            "lever_urls",
            config.lever_urls.len(),
            MAX_COMPANY_URLS,
        ));
    }
    for (i, url) in config.lever_urls.iter().enumerate() {
        if url.is_empty() {
            errors.add(ValidationError::empty_string(format!("lever_urls[{}]", i)));
        } else if url.len() > MAX_URL_LENGTH {
            errors.add(ValidationError::too_long(
                format!("lever_urls[{}]", i),
                url.len(),
                MAX_URL_LENGTH,
            ));
        } else if let Err(reason) = parse_lever_company_url(url) {
            errors.add(ValidationError::invalid_url(
                format!("lever_urls[{}]", i),
                url,
                reason,
            ));
        }
    }

    // Validate jobswithgpt_endpoint (optional — empty disables JobsWithGPT)
    if !config.jobswithgpt_endpoint.is_empty() {
        if config.jobswithgpt_endpoint.len() > MAX_URL_LENGTH {
            errors.add(ValidationError::too_long(
                "jobswithgpt_endpoint",
                config.jobswithgpt_endpoint.len(),
                MAX_URL_LENGTH,
            ));
        } else if let Err(reason) = validate_external_https_url(&config.jobswithgpt_endpoint) {
            errors.add(ValidationError::invalid_url(
                "jobswithgpt_endpoint",
                &config.jobswithgpt_endpoint,
                reason,
            ));
        }
    }
}

/// Validate email address format
pub(super) fn is_valid_email(email: &str) -> bool {
    // Basic email validation - not RFC 5322 compliant but good enough
    if email.len() < 3 {
        return false;
    }

    let parts: Vec<&str> = email.split('@').collect();
    if parts.len() != 2 {
        return false;
    }

    let local = parts[0];
    let domain = parts[1];

    // Local part and domain can't be empty
    if local.is_empty() || domain.is_empty() {
        return false;
    }

    // Domain must contain at least one dot
    if !domain.contains('.') {
        return false;
    }

    // Can't start or end with @
    if email.starts_with('@') || email.ends_with('@') {
        return false;
    }

    // Can't have consecutive dots
    if email.contains("..") {
        return false;
    }

    true
}
