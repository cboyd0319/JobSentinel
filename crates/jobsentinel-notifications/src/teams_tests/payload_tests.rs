//! Tests Microsoft Teams webhook validation messages and payloads with missing optional fields.

use super::super::*;
use super::notification_fixture;

#[test]
fn test_validation_error_message_for_wrong_scheme() {
    let result = validate_webhook_url("http://outlook.office.com/webhook/123");
    assert!(result.is_err());
    let error = result.unwrap_err().to_string();
    assert!(error.contains("full Teams connection link"));
}

#[test]
fn test_validation_error_message_for_wrong_domain() {
    let result = validate_webhook_url("https://evil.com/webhook/123");
    assert!(result.is_err());
    let error = result.unwrap_err().to_string();
    assert!(error.contains("connection link copied from Teams"));
}

#[test]
fn test_validation_error_message_for_wrong_path() {
    let result = validate_webhook_url("https://outlook.office.com/badpath/123");
    assert!(result.is_err());
    let error = result.unwrap_err().to_string();
    assert!(error.contains("connection link copied from Teams"));
}

#[test]
fn test_validation_error_message_for_malformed_url() {
    let result = validate_webhook_url("not-a-url");
    assert!(result.is_err());
    let error = result.unwrap_err().to_string();
    assert!(error.contains("full Teams connection link"));
}

#[test]
fn test_webhook_url_trailing_slash() {
    let url = "https://outlook.office.com/webhook/12345678-1234-1234-1234-123456789012/";
    let result = validate_webhook_url(url);
    assert!(
        result.is_ok(),
        "Webhook URL with trailing slash should pass"
    );
}

#[test]
fn test_webhook_url_minimal_valid() {
    let url = "https://outlook.office.com/webhook/a";
    let result = validate_webhook_url(url);
    assert!(result.is_ok(), "Minimal valid webhook URL should pass");
}

#[test]
fn test_webhook_url_with_non_standard_port_fails() {
    let url = "https://outlook.office.com:8080/webhook/123";
    let result = validate_webhook_url(url);
    assert!(result.is_err(), "Non-standard port should fail validation");
}

#[test]
fn test_webhook_url_with_username_fails() {
    let url = "https://user@outlook.office.com/webhook/123";
    let result = validate_webhook_url(url);
    assert!(result.is_err(), "URL with username should fail validation");
}

#[test]
fn test_webhook_url_subdomain_validation() {
    let url = "https://subdomain.outlook.office.com/webhook/123";
    let result = validate_webhook_url(url);
    assert!(result.is_err(), "Subdomain should fail validation");
}

#[test]
fn test_webhook_url_path_validation_exact() {
    let url = "https://outlook.office.com/webhook";
    let result = validate_webhook_url(url);
    // Path is "/webhook" not "/webhook/" - validation requires /webhook/ prefix
    assert!(
        result.is_err(),
        "Path /webhook without trailing content should fail"
    );
}

#[test]
fn test_full_payload_with_all_none_optional_fields() {
    let mut notification = notification_fixture();
    notification.job.location = None;
    notification.job.remote = None;
    notification.job.salary_min = None;
    notification.job.salary_max = None;
    notification.job.description = None;

    let payload = build_teams_payload(&notification);

    // Should handle all None fields gracefully
    assert_eq!(payload["sections"][0]["facts"][0]["value"], "N/A");
    assert_eq!(payload["sections"][0]["facts"][1]["value"], "Not specified");
    assert_eq!(payload["sections"][0]["facts"][2]["value"], "❌ No");
}

#[test]
fn test_webhook_url_ipv6_fails() {
    let url = "https://[::1]/webhook/123";
    let result = validate_webhook_url(url);
    assert!(result.is_err(), "IPv6 address should fail validation");
}

#[test]
fn test_webhook_url_path_with_double_slash() {
    let url = "https://outlook.office.com//webhook/123";
    let result = validate_webhook_url(url);
    // URL with double slash fails because path is "//webhook/123" not "/webhook/123"
    assert!(
        result.is_err(),
        "Double slash in path should fail validation"
    );
}
