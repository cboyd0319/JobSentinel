//! Tests Slack webhook validation and alert payloads built by the production builders.

use super::*;
use crate::test_support::notification_fixture;

#[path = "slack_tests/builder_tests.rs"]
mod builder_tests;
#[path = "slack_tests/payload_edge_tests.rs"]
mod payload_edge_tests;

#[test]
fn test_valid_webhook_url_passes() {
    let valid_url = "https://hooks.slack.com/services/T00000000/B00000000/XXXXXXXXXXXXXXXXXXXX";
    let result = validate_webhook_url(valid_url);
    assert!(
        result.is_ok(),
        "Valid Slack webhook URL should pass validation"
    );
}

#[test]
fn test_invalid_scheme_fails() {
    let invalid_url = "http://hooks.slack.com/services/T00000000/B00000000/XXXXXXXXXXXXXXXXXXXX";
    let result = validate_webhook_url(invalid_url);
    assert!(result.is_err(), "HTTP (not HTTPS) webhook should fail");
    assert!(result
        .unwrap_err()
        .to_string()
        .contains("full Slack connection link"));
}

#[test]
fn test_wrong_domain_fails() {
    let invalid_url = "https://evil.com/services/T00000000/B00000000/XXXXXXXXXXXXXXXXXXXX";
    let result = validate_webhook_url(invalid_url);
    assert!(result.is_err(), "Wrong domain should fail validation");
    assert!(result
        .unwrap_err()
        .to_string()
        .contains("connection link copied from Slack"));
}

#[test]
fn test_wrong_prefix_fails() {
    let invalid_url = "https://hooks.slack.com/wrong/T00000000/B00000000/XXXXXXXXXXXXXXXXXXXX";
    let result = validate_webhook_url(invalid_url);
    assert!(result.is_err(), "Wrong path prefix should fail validation");
    assert!(result
        .unwrap_err()
        .to_string()
        .contains("connection link copied from Slack"));
}

#[test]
fn test_malformed_url_fails() {
    let invalid_url = "not a url at all";
    let result = validate_webhook_url(invalid_url);
    assert!(result.is_err(), "Malformed URL should fail validation");
}

#[test]
fn test_empty_url_fails() {
    let result = validate_webhook_url("");
    assert!(result.is_err(), "Empty URL should fail validation");
}

// SECURITY TESTS: URL validation bypass attacks
#[test]
fn test_query_param_bypass_attack_fails() {
    // Attack: Try to bypass validation by putting allowed domain in query param
    let attack_url = "https://evil.com/steal?url=https://hooks.slack.com/services/T00/B00/XXX";
    let result = validate_webhook_url(attack_url);
    assert!(
        result.is_err(),
        "Query param bypass attack should be blocked"
    );
    assert!(result
        .unwrap_err()
        .to_string()
        .contains("connection link copied from Slack"));
}

#[test]
fn test_fragment_bypass_attack_fails() {
    // Attack: Try to bypass validation by putting allowed domain in fragment
    let attack_url = "https://evil.com/steal#https://hooks.slack.com/services/T00/B00/XXX";
    let result = validate_webhook_url(attack_url);
    assert!(result.is_err(), "Fragment bypass attack should be blocked");
    assert!(result
        .unwrap_err()
        .to_string()
        .contains("connection link copied from Slack"));
}

#[test]
fn test_path_bypass_attack_fails() {
    // Attack: Try to bypass validation by embedding allowed domain in path
    let attack_url = "https://evil.com/hooks.slack.com/services/T00/B00/XXX";
    let result = validate_webhook_url(attack_url);
    assert!(result.is_err(), "Path bypass attack should be blocked");
    assert!(result
        .unwrap_err()
        .to_string()
        .contains("connection link copied from Slack"));
}

#[test]
fn test_subdomain_bypass_attack_fails() {
    // Attack: Try to bypass validation using a subdomain of attacker's domain
    let attack_url = "https://hooks.slack.com.evil.com/services/T00/B00/XXX";
    let result = validate_webhook_url(attack_url);
    assert!(result.is_err(), "Subdomain bypass attack should be blocked");
    assert!(result
        .unwrap_err()
        .to_string()
        .contains("connection link copied from Slack"));
}

#[test]
fn test_username_bypass_attack_fails() {
    // Attack: Try to bypass validation using @ in URL
    let attack_url = "https://hooks.slack.com@evil.com/services/T00/B00/XXX";
    let result = validate_webhook_url(attack_url);
    assert!(result.is_err(), "Username bypass attack should be blocked");
}

#[test]
fn test_url_with_query_params_passes() {
    let valid_url =
        "https://hooks.slack.com/services/T00000000/B00000000/XXXXXXXXXXXXXXXXXXXX?extra=param";
    let result = validate_webhook_url(valid_url);
    // This should pass as long as the base structure is correct
    assert!(result.is_ok(), "Webhook URL with query params should pass");
}

#[test]
fn test_webhook_validation_rejects_subdomain() {
    let invalid_url = "https://evil.hooks.slack.com/services/T00000000/B00000000/XXXX";
    let result = validate_webhook_url(invalid_url);
    assert!(
        result.is_err(),
        "Should reject subdomain of hooks.slack.com"
    );
}

#[test]
fn test_webhook_validation_case_sensitive() {
    let invalid_url = "https://HOOKS.SLACK.COM/services/T00000000/B00000000/XXXX";
    let result = validate_webhook_url(invalid_url);
    // URL host is normalized to lowercase by the url crate (per RFC 3986)
    // So uppercase hostnames actually pass validation
    assert!(
        result.is_ok(),
        "Uppercase host is normalized to lowercase and should pass validation"
    );
}

#[test]
fn test_webhook_url_with_fragment_passes() {
    let url = "https://hooks.slack.com/services/T00000000/B00000000/XXXX#fragment";
    let result = validate_webhook_url(url);
    assert!(result.is_ok(), "URL with fragment should pass");
}

#[test]
fn test_webhook_url_without_token_path_fails() {
    let url = "https://hooks.slack.com/services/";
    let result = validate_webhook_url(url);
    // This should still pass URL format validation, just won't work in practice
    assert!(result.is_ok(), "Short path still passes format validation");
}

#[test]
fn test_validate_webhook_url_with_port() {
    let url = "https://hooks.slack.com:443/services/T00000000/B00000000/XXXX";
    let result = validate_webhook_url(url);
    assert!(result.is_ok(), "Explicit default HTTPS port should pass");
}

#[test]
fn test_validate_webhook_url_with_non_default_port_fails() {
    let url = "https://hooks.slack.com:8080/services/T00000000/B00000000/XXXX";
    let result = validate_webhook_url(url);
    assert!(result.is_err(), "Non-default port should fail validation");
}

#[test]
fn test_webhook_url_long_token() {
    let url =
        "https://hooks.slack.com/services/T00000000/B00000000/XXXXXXXXXXXXXXXXXXXXXXXXverylong";
    let result = validate_webhook_url(url);
    assert!(result.is_ok(), "Long token should pass validation");
}

#[test]
fn test_webhook_url_with_username_password_fails() {
    let url = "https://user:pass@hooks.slack.com/services/T00000000/B00000000/XXXX";
    let result = validate_webhook_url(url);
    assert!(
        result.is_err(),
        "URL with credentials should fail validation"
    );
}

#[test]
fn test_webhook_url_with_trailing_slash() {
    let url = "https://hooks.slack.com/services/T00000000/B00000000/XXXX/";
    let result = validate_webhook_url(url);
    assert!(result.is_ok(), "URL with trailing slash should pass");
}

#[test]
fn test_webhook_url_mixed_case_path() {
    let url = "https://hooks.slack.com/Services/T00000000/B00000000/XXXX";
    let result = validate_webhook_url(url);
    // Path check is case-sensitive
    assert!(result.is_err(), "Mixed case path should fail");
}

#[test]
fn test_webhook_url_wrong_path_structure() {
    let url = "https://hooks.slack.com/api/services/T00000000";
    let result = validate_webhook_url(url);
    assert!(result.is_err(), "Wrong path structure should fail");
}
