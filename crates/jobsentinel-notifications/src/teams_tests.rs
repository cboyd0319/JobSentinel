//! Tests Microsoft Teams payload formatting and webhook validation.

use super::*;
use crate::test_support::notification_fixture;
use jobsentinel_domain::{contracts::PayPeriod, ListedPay};

#[path = "teams_tests/payload_edge_tests.rs"]
mod payload_edge_tests;
#[path = "teams_tests/payload_structure_tests.rs"]
mod payload_structure_tests;
#[path = "teams_tests/payload_tests.rs"]
mod payload_tests;
#[path = "teams_tests/webhook_validation_tests.rs"]
mod webhook_validation_tests;

#[test]
fn payload_uses_native_max_only_pay() {
    let mut notification = notification_fixture();
    notification.job.listed_pay = Some(ListedPay {
        min: None,
        max: Some(220_456.0),
        currency: Some("USD".to_string()),
        period: PayPeriod::Annual,
        qualifiers: Vec::new(),
        raw_text: None,
    });

    let payload = build_teams_payload(&notification);
    assert_eq!(
        payload["sections"][0]["facts"][1]["value"],
        "USD Up to 220456 annual"
    );
}

#[test]
fn test_theme_color_for_high_score() {
    let notification = notification_fixture();
    let score = notification.score.total;

    let theme_color = teams_theme_color(score);

    assert_eq!(theme_color, "00FF00", "Score of 95% should use green color");
}

#[test]
fn test_theme_color_for_medium_score() {
    let mut notification = notification_fixture();
    notification.score.total = 0.85;
    let score = notification.score.total;

    let theme_color = teams_theme_color(score);

    assert_eq!(
        theme_color, "FFA500",
        "Score of 85% should use orange color"
    );
}

#[test]
fn test_theme_color_for_low_score() {
    let mut notification = notification_fixture();
    notification.score.total = 0.75;
    let score = notification.score.total;

    let theme_color = teams_theme_color(score);

    assert_eq!(
        theme_color, "0078D4",
        "Score of 75% should use Microsoft blue color"
    );
}

#[test]
fn test_webhook_url_with_query_params_passes() {
    let url = "https://outlook.office.com/webhook/12345678-1234-1234-1234-123456789012@12345678-1234-1234-1234-123456789012/IncomingWebhook/abcdef/12345678-1234-1234-1234-123456789012?param=value";
    let result = validate_webhook_url(url);
    assert!(result.is_ok(), "Webhook URL with query params should pass");
}

#[test]
fn test_webhook_url_with_fragment_passes() {
    let url = "https://outlook.office.com/webhook/12345678-1234-1234-1234-123456789012#fragment";
    let result = validate_webhook_url(url);
    assert!(result.is_ok(), "Webhook URL with fragment should pass");
}

#[test]
fn test_theme_color_boundary_90_percent() {
    let mut notification = notification_fixture();
    notification.score.total = 0.9;

    let theme_color = teams_theme_color(notification.score.total);

    assert_eq!(
        theme_color, "00FF00",
        "Score of exactly 90% should use green"
    );
}

#[test]
fn test_theme_color_boundary_80_percent() {
    let mut notification = notification_fixture();
    notification.score.total = 0.8;

    let theme_color = teams_theme_color(notification.score.total);

    assert_eq!(
        theme_color, "FFA500",
        "Score of exactly 80% should use orange"
    );
}

#[test]
fn test_teams_payload_minimizes_job_url() {
    let mut notification = notification_fixture();
    notification.job.url =
        "https://example.com/jobs?utm_source=alert&gh_jid=123&token=secret&candidate_email=person@example.com#private"
            .to_string();

    let payload = build_teams_payload(&notification);
    let url = payload["potentialAction"][0]["targets"][0]["uri"]
        .as_str()
        .unwrap();

    assert_eq!(url, "https://example.com/jobs?gh_jid=123");
    assert!(!url.contains("utm_source"));
    assert!(!url.contains("token"));
    assert!(!url.contains("candidate_email"));
    assert!(!url.contains("person@example.com"));
    assert!(!url.contains("private"));
}

#[test]
fn test_webhook_validation_no_host() {
    let invalid_url = "https:///webhook/123/456";
    let result = validate_webhook_url(invalid_url);
    assert!(result.is_err(), "URL without host should fail");
}

#[test]
fn test_webhook_url_case_normalization() {
    let url = "https://OUTLOOK.OFFICE.COM/webhook/12345678-1234-1234-1234-123456789012";
    let result = validate_webhook_url(url);
    // URL hosts normalize to lowercase, so uppercase passes.
    assert!(
        result.is_ok(),
        "Uppercase host is normalized to lowercase and should pass validation"
    );
}
