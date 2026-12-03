//! Tests Slack payload block types, serialization, and webhook rejection edge cases.

use super::super::*;
use super::notification_fixture;

#[test]
fn test_notification_all_blocks_have_correct_types() {
    let notification = notification_fixture();
    let payload = build_slack_payload(&notification);

    // Verify block types
    assert_eq!(payload["blocks"][0]["type"], "header");
    assert_eq!(payload["blocks"][1]["type"], "section");
    assert_eq!(payload["blocks"][2]["type"], "section");
    assert_eq!(payload["blocks"][3]["type"], "actions");

    // Verify text types
    assert_eq!(payload["blocks"][0]["text"]["type"], "plain_text");
    assert_eq!(payload["blocks"][1]["fields"][0]["type"], "mrkdwn");
    assert_eq!(payload["blocks"][2]["text"]["type"], "mrkdwn");
    assert_eq!(
        payload["blocks"][3]["elements"][0]["text"]["type"],
        "plain_text"
    );

    // Verify button element
    assert_eq!(payload["blocks"][3]["elements"][0]["type"], "button");
    assert_eq!(payload["blocks"][3]["elements"][0]["style"], "primary");
}

#[test]
fn test_validate_webhook_url_error_messages() {
    let test_cases = vec![
        (
            "http://hooks.slack.com/services/T/B/X",
            "full Slack connection link",
        ),
        (
            "https://evil.com/services/T/B/X",
            "connection link copied from Slack",
        ),
        (
            "https://hooks.slack.com/wrong/T/B/X",
            "connection link copied from Slack",
        ),
    ];

    for (url, expected_error_part) in test_cases {
        let result = validate_webhook_url(url);
        assert!(result.is_err(), "URL should fail: {}", url);
        let error_msg = result.unwrap_err().to_string();
        assert!(
            error_msg.contains(expected_error_part),
            "Error for '{}' should contain '{}', got: {}",
            url,
            expected_error_part,
            error_msg
        );
    }
}

#[test]
fn test_webhook_url_malformed_error_message() {
    // Test malformed URL separately as it fails at URL parsing
    let url = "not a url";
    let result = validate_webhook_url(url);
    assert!(result.is_err(), "Malformed URL should fail");
    assert!(result
        .unwrap_err()
        .to_string()
        .contains("full Slack connection link"));
}

#[test]
fn test_webhook_url_ipv4_address_fails() {
    let url = "https://192.168.1.1/services/T00000000/B00000000/XXXX";
    let result = validate_webhook_url(url);
    assert!(result.is_err(), "IP address should fail validation");
}

#[test]
fn test_webhook_url_ipv6_address_fails() {
    let url = "https://[::1]/services/T00000000/B00000000/XXXX";
    let result = validate_webhook_url(url);
    assert!(result.is_err(), "IPv6 address should fail validation");
}

#[test]
fn test_webhook_url_localhost_fails() {
    let url = "https://localhost/services/T00000000/B00000000/XXXX";
    let result = validate_webhook_url(url);
    assert!(result.is_err(), "localhost should fail validation");
}

#[test]
fn test_notification_complete_payload_serializable() {
    let notification = notification_fixture();
    let payload = build_slack_payload(&notification);

    // Test that payload serializes to valid JSON
    let json_string = serde_json::to_string(&payload);
    assert!(json_string.is_ok(), "Payload should serialize to JSON");

    // Verify we can deserialize it back
    let deserialized: serde_json::Value = serde_json::from_str(&json_string.unwrap()).unwrap();
    assert_eq!(deserialized, payload);
}

#[test]
fn test_webhook_url_path_traversal_normalized() {
    let url = "https://hooks.slack.com/services/../../etc/passwd";
    let result = validate_webhook_url(url);
    // URL parser normalizes path traversal to "/etc/passwd"
    // which fails the /services/ prefix check
    assert!(result.is_err(), "Normalized path should fail prefix check");
}

#[test]
fn test_webhook_url_double_slash_in_path() {
    let url = "https://hooks.slack.com//services//T00000000//B00000000//XXXX";
    let result = validate_webhook_url(url);
    // Double slashes don't match "/services/" prefix
    assert!(result.is_err(), "Double slashes should fail prefix check");
}
