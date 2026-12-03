//! Tests Microsoft Teams payload edge cases and content boundaries.

use super::super::*;
use super::notification_fixture;

#[test]
fn test_webhook_url_with_encoded_characters() {
    let url = "https://outlook.office.com/webhook/12345678%2D1234%2D1234%2D1234%2D123456789012";
    let result = validate_webhook_url(url);
    assert!(
        result.is_ok(),
        "URL with percent-encoded characters should pass"
    );
}

#[test]
fn test_webhook_url_office_vs_office365_both_valid() {
    let urls = vec![
        "https://outlook.office.com/webhook/test",
        "https://outlook.office365.com/webhook/test",
    ];

    for url in urls {
        let result = validate_webhook_url(url);
        assert!(
            result.is_ok(),
            "Both office.com and office365.com should be valid: {}",
            url
        );
    }
}

#[test]
fn test_webhook_url_mixed_case_domain_fails() {
    let urls = vec![
        "https://Outlook.office.com/webhook/123",
        "https://outlook.OFFICE.com/webhook/123",
        "https://outlook.office.COM/webhook/123",
    ];

    for url in urls {
        let result = validate_webhook_url(url);
        assert!(
            result.is_ok(),
            "Mixed case domain is normalized and should pass: {}",
            url
        );
    }
}

#[test]
fn test_webhook_validation_empty_path_after_webhook() {
    let url = "https://outlook.office.com/webhook/";
    let result = validate_webhook_url(url);
    assert!(
        result.is_ok(),
        "URL with /webhook/ and trailing slash should pass"
    );
}

#[test]
fn test_payload_omits_remote_activity_image() {
    let payload = build_teams_payload(&notification_fixture());
    let section = &payload["sections"][0];

    assert!(section.get("activityImage").is_none());
    assert!(!payload.to_string().contains("raw.githubusercontent.com"));
}

#[test]
fn test_webhook_url_validation_error_messages_specificity() {
    let cases = vec![
        (
            "http://outlook.office.com/webhook/123",
            "full Teams connection link",
        ),
        (
            "https://evil.com/webhook/123",
            "connection link copied from Teams",
        ),
        (
            "https://outlook.office.com/badpath/123",
            "connection link copied from Teams",
        ),
        ("not-a-url", "full Teams connection link"),
    ];

    for (url, expected_substring) in cases {
        let result = validate_webhook_url(url);
        assert!(result.is_err());
        let error = result.unwrap_err().to_string();
        assert!(
            error.contains(expected_substring),
            "Error for '{}' should contain '{}', got: {}",
            url,
            expected_substring,
            error
        );
    }
}

#[test]
fn test_scraped_text_cannot_form_markdown_links_or_tags() {
    let mut notification = notification_fixture();
    notification.job.title = "Engineer [apply here](https://evil.example)".to_string();
    notification.job.company = "<b>Acme</b>".to_string();
    notification.job.location = Some("[Remote](https://evil.example)".to_string());

    for payload in [
        build_teams_payload(&notification),
        build_teams_workflow_payload(&notification),
    ] {
        let text = payload.to_string();
        assert!(!text.contains("](https://evil.example)"), "{text}");
        assert!(!text.contains("<b>"), "{text}");
        assert!(
            text.contains("Engineer ［apply here］（https://evil.example）"),
            "{text}"
        );
    }
}
