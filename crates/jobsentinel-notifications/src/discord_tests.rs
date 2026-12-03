//! Tests Discord notification formatting, payloads, and webhook validation.

use super::*;
use crate::test_support::notification_fixture;
use jobsentinel_domain::{contracts::PayPeriod, ListedPay, PayQualifier};

#[path = "discord_tests/display_tests.rs"]
mod display_tests;
#[path = "discord_tests/payload_tests.rs"]
mod payload_tests;
#[path = "discord_tests/webhook_url_tests.rs"]
mod webhook_url_tests;

#[test]
fn payload_uses_validated_native_pay() {
    let mut notification = notification_fixture();
    notification.job.listed_pay = Some(ListedPay {
        min: Some(2_400_000.0),
        max: None,
        currency: Some("INR".to_string()),
        period: PayPeriod::Annual,
        qualifiers: vec![PayQualifier::Ctc],
        raw_text: Some("₹24,00,000 CTC".to_string()),
    });
    let config = DiscordConfig {
        enabled: true,
        webhook_url: "https://discord.com/api/webhooks/123/token".to_string(),
        user_id_to_mention: None,
    };

    let payload = build_discord_payload(&config, &notification);
    assert_eq!(
        payload["embeds"][0]["fields"][1]["value"],
        "INR From 2400000 annual (ctc)"
    );
    assert!(!payload.to_string().contains("₹24,00,000 CTC"));
}

#[test]
fn payload_formats_fields_keeps_reasons_local_and_mentions_only_when_set() {
    let mut notification = notification_fixture();
    notification.job.location = None;
    notification.job.remote = None;
    let mut config = DiscordConfig {
        enabled: true,
        webhook_url: String::new(),
        user_id_to_mention: None,
    };
    assert!(build_discord_payload(&config, &notification)
        .get("content")
        .is_none());

    config.user_id_to_mention = Some("123456789012345678".to_string());
    let payload = build_discord_payload(&config, &notification);
    let embed = &payload["embeds"][0];
    assert_eq!(payload["content"], "<@123456789012345678>");
    assert!(embed["title"]
        .as_str()
        .unwrap()
        .ends_with("Care Coordinator - Community Care Network"));
    assert_eq!(embed["description"], "**95% Match** • greenhouse");
    assert_eq!(embed["color"], 0x10b981);
    assert_eq!(embed["fields"][0]["value"], "N/A");
    assert!(embed["fields"][2]["value"]
        .as_str()
        .unwrap()
        .ends_with(" No"));
    assert_eq!(embed["fields"][3]["value"], LOCAL_MATCH_DETAILS_MESSAGE);
    for reason in &notification.score.reasons {
        assert!(!payload.to_string().contains(reason.as_str()));
    }
}

#[test]
fn test_webhook_url_with_query_params_passes() {
    let url = "https://discord.com/api/webhooks/123456789/abcdefghijklmnopqrstuvwxyz?wait=true";
    let result = validate_webhook_url(url);
    assert!(result.is_ok(), "Webhook URL with query params should pass");
}

#[test]
fn test_webhook_url_with_fragment_passes() {
    let url = "https://discord.com/api/webhooks/123456789/abcdefghijklmnopqrstuvwxyz#fragment";
    let result = validate_webhook_url(url);
    assert!(result.is_ok(), "Webhook URL with fragment should pass");
}

#[test]
fn test_webhook_validation_no_host() {
    let invalid_url = "https:///api/webhooks/123/token";
    let result = validate_webhook_url(invalid_url);
    assert!(result.is_err(), "URL without host should fail");
}

#[test]
fn test_webhook_url_case_normalization() {
    let url = "https://DISCORD.COM/api/webhooks/123456789/abcdefghijklmnopqrstuvwxyz";
    let result = validate_webhook_url(url);
    // URL host is normalized to lowercase by the url crate (per RFC 3986)
    // So uppercase hostnames actually pass validation
    assert!(
        result.is_ok(),
        "Uppercase host is normalized to lowercase and should pass validation"
    );
}

#[test]
fn test_webhook_url_with_port() {
    let url = "https://discord.com:443/api/webhooks/123456789/token";
    let result = validate_webhook_url(url);
    assert!(result.is_ok(), "Explicit default HTTPS port should pass");
}

#[test]
fn test_webhook_url_with_non_default_port_fails() {
    let url = "https://discord.com:8080/api/webhooks/123456789/token";
    let result = validate_webhook_url(url);
    assert!(result.is_err(), "Non-default port should fail validation");
}

#[test]
fn test_discord_payload_minimizes_job_url() {
    let mut notification = notification_fixture();
    notification.job.url =
        "https://example.com/jobs?utm_source=alert&gh_jid=123&token=secret&candidate_email=person@example.com#private"
            .to_string();
    let config = DiscordConfig {
        enabled: true,
        webhook_url: "https://discord.com/api/webhooks/123/token".to_string(),
        user_id_to_mention: None,
    };

    let payload = build_discord_payload(&config, &notification);
    let url = payload["embeds"][0]["url"].as_str().unwrap();

    assert_eq!(url, "https://example.com/jobs?gh_jid=123");
    assert!(!url.contains("utm_source"));
    assert!(!url.contains("token"));
    assert!(!url.contains("candidate_email"));
    assert!(!url.contains("person@example.com"));
    assert!(!url.contains("private"));
}

#[test]
fn test_webhook_url_trailing_slash() {
    let url = "https://discord.com/api/webhooks/123456789/token/";
    let result = validate_webhook_url(url);
    assert!(
        result.is_ok(),
        "Webhook URL with trailing slash should pass"
    );
}

#[test]
fn test_webhook_url_mixed_case_path() {
    let url = "https://discord.com/API/WEBHOOKS/123456789/token";
    let result = validate_webhook_url(url);
    assert!(result.is_err(), "Path is case-sensitive and should fail");
}

#[path = "discord_tests/formatting_and_boundary_tests.rs"]
mod formatting_and_boundary_tests;
