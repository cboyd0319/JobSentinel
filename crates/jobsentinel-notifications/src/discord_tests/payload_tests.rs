//! Tests complete Discord payload structures and content boundaries.

use super::super::*;
use super::notification_fixture;

#[test]
fn test_webhook_url_validation_error_messages() {
    let test_cases = vec![
        (
            "http://discord.com/api/webhooks/123/token",
            "full Discord connection link",
        ),
        (
            "https://evil.com/api/webhooks/123/token",
            "connection link copied from Discord",
        ),
        (
            "https://discord.com/wrong/path",
            "connection link copied from Discord",
        ),
    ];

    for (url, expected_fragment) in test_cases {
        let result = validate_webhook_url(url);
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains(expected_fragment));
    }
}

#[test]
fn test_webhook_url_validation_https_only() {
    let test_cases = vec![
        ("https://discord.com/api/webhooks/123/token", true),
        ("http://discord.com/api/webhooks/123/token", false),
        ("ftp://discord.com/api/webhooks/123/token", false),
    ];

    for (url, should_pass) in test_cases {
        assert_eq!(validate_webhook_url(url).is_ok(), should_pass);
    }
}

#[test]
fn test_webhook_url_host_validation() {
    let test_cases = vec![
        ("https://discord.com/api/webhooks/123/token", true),
        ("https://discordapp.com/api/webhooks/123/token", true),
        ("https://hooks.discord.com/api/webhooks/123/token", true),
        ("https://discord.co/api/webhooks/123/token", false),
        ("https://evil-discord.com/api/webhooks/123/token", false),
    ];

    for (url, should_pass) in test_cases {
        assert_eq!(validate_webhook_url(url).is_ok(), should_pass);
    }
}

#[test]
fn test_webhook_url_path_validation() {
    let test_cases = vec![
        ("https://discord.com/api/webhooks/123/token", true),
        ("https://discord.com/webhooks/123/token", false),
        ("https://discord.com/api/webhook/123/token", false),
        ("https://discord.com/", false),
    ];

    for (url, should_pass) in test_cases {
        assert_eq!(validate_webhook_url(url).is_ok(), should_pass);
    }
}

#[test]
fn test_payload_omits_remote_thumbnail() {
    let config = DiscordConfig::default();
    let payload = build_discord_payload(&config, &notification_fixture());
    let embed = &payload["embeds"][0];

    assert!(embed.get("thumbnail").is_none());
    assert!(!payload.to_string().contains("raw.githubusercontent.com"));
}

#[test]
fn test_empty_string_url_validation() {
    let result = validate_webhook_url("");
    assert!(result.is_err());
}

#[test]
fn test_whitespace_leading_url_succeeds() {
    // The url crate handles leading whitespace gracefully
    let _result = validate_webhook_url(" https://discord.com/api/webhooks/123/token");
    assert!(
        _result.is_ok(),
        "Leading whitespace should be handled: {:?}",
        _result
    );
}
