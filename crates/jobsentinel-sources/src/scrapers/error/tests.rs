// Tests scraper error construction and log-safe display text.

use super::*;

#[test]
fn test_sanitize_url() {
    let url = "https://example.com/api?token=secret123&key=abc";
    let sanitized = ScraperError::sanitize_url(url);
    assert_eq!(sanitized, "https://example.com/api");
    assert!(!sanitized.contains("secret123"));
}

#[test]
fn test_display_messages_do_not_expose_raw_urls_or_queries() {
    let raw_url = "https://user:pass@example.com/jobs?token=secret123&query=security#private";

    let status = ScraperError::http_status(503, raw_url, "Service Unavailable");
    let status_text = status.to_string();
    assert!(status_text.contains("https://example.com/jobs"));
    assert!(!status_text.contains("secret123"));
    assert!(!status_text.contains("query=security"));
    assert!(!status_text.contains("user"));
    assert!(!status_text.contains("pass"));
    assert!(!status_text.contains("private"));

    let invalid = ScraperError::InvalidUrl {
        url: raw_url.to_string(),
        reason: "bad host".to_string(),
    };
    let invalid_text = invalid.to_string();
    assert!(invalid_text.contains("https://example.com/jobs"));
    assert!(!invalid_text.contains("secret123"));
    assert!(!invalid_text.contains("user"));
    assert!(!invalid_text.contains("pass"));
    assert!(!invalid_text.contains("private"));
}

#[test]
fn external_timeout_does_not_claim_a_fixed_duration() {
    let error =
        ScraperError::from_external("source", jobsentinel_network::ExternalFetchError::Timeout);

    assert_eq!(error.to_string(), "Request timed out");
}
