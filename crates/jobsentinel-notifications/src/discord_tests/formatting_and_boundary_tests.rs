//! Tests Discord webhook validation boundaries for hosts, schemes, and paths.

use super::*;

#[test]
fn test_webhook_url_subdomain() {
    let url = "https://subdomain.discord.com/api/webhooks/123456789/token";
    let result = validate_webhook_url(url);
    assert!(result.is_err(), "Subdomain should fail validation");
}

#[test]
fn test_webhook_url_with_username() {
    let url = "https://user:pass@discord.com/api/webhooks/123/token";
    let result = validate_webhook_url(url);
    assert!(result.is_err(), "URL with auth info should fail validation");
}

#[test]
fn test_webhook_validation_ftp_scheme() {
    let url = "ftp://discord.com/api/webhooks/123/token";
    let result = validate_webhook_url(url);
    assert!(result.is_err(), "FTP scheme should fail validation");
}

#[test]
fn test_webhook_url_ipv4_address() {
    let url = "https://192.168.1.1/api/webhooks/123/token";
    let result = validate_webhook_url(url);
    assert!(result.is_err(), "IP address should fail validation");
}

#[test]
fn test_webhook_url_localhost() {
    let url = "https://localhost/api/webhooks/123/token";
    let result = validate_webhook_url(url);
    assert!(result.is_err(), "localhost should fail validation");
}

#[test]
fn test_webhook_url_path_case_sensitivity() {
    let url = "https://discord.com/api/Webhooks/123456789/token";
    let result = validate_webhook_url(url);
    assert!(result.is_err(), "Mixed-case path should fail");
}
