//! Tests the structural contract of Microsoft Teams job-alert payloads.

use super::super::*;
use super::notification_fixture;

#[test]
fn test_full_message_card_payload_structure() {
    let notification = notification_fixture();
    let payload = build_teams_payload(&notification);

    assert_eq!(payload["@type"], "MessageCard");
    assert_eq!(payload["@context"], "https://schema.org/extensions");
    assert_eq!(
        payload["summary"],
        "New job alert: Care Coordinator at Community Care Network"
    );
    assert_eq!(payload["themeColor"], "00FF00");
    assert_eq!(payload["title"], "🎯 High Match Job Alert (95% Match)");

    let sections = payload["sections"].as_array().unwrap();
    assert_eq!(sections.len(), 1);
    assert_eq!(sections[0]["activityTitle"], "**Care Coordinator**");
    assert_eq!(
        sections[0]["activitySubtitle"],
        "Community Care Network • greenhouse"
    );

    let facts = sections[0]["facts"].as_array().unwrap();
    assert_eq!(facts.len(), 4);
    assert_eq!(facts[0]["name"], "Location:");
    assert_eq!(facts[0]["value"], "Remote");
    assert_eq!(facts[1]["name"], "Salary:");
    assert_eq!(facts[1]["value"], "USD 180000–220000 period not disclosed");
    assert_eq!(facts[2]["name"], "Remote:");
    assert_eq!(facts[2]["value"], "✅ Yes");
    assert_eq!(facts[3]["name"], "Match Score:");
    assert_eq!(facts[3]["value"], "95%");

    assert!(sections[0]["text"]
        .as_str()
        .unwrap()
        .contains("Why this matches"));
    assert!(sections[0]["text"]
        .as_str()
        .unwrap()
        .contains(LOCAL_MATCH_DETAILS_MESSAGE));

    let actions = payload["potentialAction"].as_array().unwrap();
    assert_eq!(actions.len(), 1);
    assert_eq!(actions[0]["@type"], "OpenUri");
    assert_eq!(actions[0]["name"], "View Full Job Posting");
    assert_eq!(
        actions[0]["targets"][0]["uri"],
        "https://example.com/jobs/123"
    );
}

#[test]
fn test_workflow_url_selects_adaptive_card_envelope() {
    let workflow_url =
        "https://prod-12.westus.logic.azure.com:443/workflows/abc/triggers/manual/paths/invoke";
    let connector_url = "https://tenant.webhook.office.com/12345678-1234-1234-1234-123456789012";

    assert!(validate_webhook_url(workflow_url).unwrap());
    assert!(!validate_webhook_url(connector_url).unwrap());
    assert!(!validate_webhook_url("https://outlook.office.com/webhook/test").unwrap());
}

#[test]
fn test_full_workflow_adaptive_card_payload_structure() {
    let mut notification = notification_fixture();
    notification.job.url = "https://example.com/jobs/123?utm_source=alert#private".to_string();
    let payload = build_teams_workflow_payload(&notification);

    assert_eq!(payload["type"], "message");
    assert!(payload.get("@type").is_none());
    let attachments = payload["attachments"].as_array().unwrap();
    assert_eq!(attachments.len(), 1);
    assert_eq!(
        attachments[0]["contentType"],
        "application/vnd.microsoft.card.adaptive"
    );

    let card = &attachments[0]["content"];
    assert_eq!(
        card["$schema"],
        "http://adaptivecards.io/schemas/adaptive-card.json"
    );
    assert_eq!(card["type"], "AdaptiveCard");
    assert_eq!(card["version"], "1.4");

    let body = card["body"].as_array().unwrap();
    assert_eq!(body[0]["text"], "High Match Job Alert (95% Match)");
    assert_eq!(body[1]["text"], "**Care Coordinator**");
    assert_eq!(body[2]["text"], "Community Care Network • greenhouse");
    assert_eq!(body[3]["type"], "FactSet");
    let facts = body[3]["facts"].as_array().unwrap();
    assert_eq!(facts.len(), 4);
    assert_eq!(facts[0]["value"], "Remote");
    assert_eq!(facts[1]["value"], "USD 180000–220000 period not disclosed");
    assert_eq!(facts[2]["value"], "Yes");
    assert_eq!(facts[3]["value"], "95%");
    assert!(body[4]["text"]
        .as_str()
        .unwrap()
        .contains(LOCAL_MATCH_DETAILS_MESSAGE));

    let actions = card["actions"].as_array().unwrap();
    assert_eq!(actions.len(), 1);
    assert_eq!(actions[0]["type"], "Action.OpenUrl");
    assert_eq!(actions[0]["title"], "View Full Job Posting");
    assert_eq!(actions[0]["url"], "https://example.com/jobs/123");
}

#[test]
fn test_workflow_payload_omits_action_without_safe_job_link() {
    let mut notification = notification_fixture();
    notification.job.url = "javascript:alert(1)".to_string();
    let payload = build_teams_workflow_payload(&notification);

    assert!(payload["attachments"][0]["content"]
        .get("actions")
        .is_none());
}
