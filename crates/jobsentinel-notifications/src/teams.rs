//! Formats and sends bounded job-alert payloads through Microsoft Teams webhooks.

use super::{
    format_salary_range, notification_job_href, notification_provider_failure_summary,
    Notification, LOCAL_MATCH_DETAILS_MESSAGE, NOTIFICATION_HTTP_TIMEOUT,
};
use anyhow::{anyhow, Result};
use jobsentinel_security::{validate_webhook_target, WebhookTarget};
use serde_json::json;

/// Validate a Teams webhook URL and report whether it is a Power Automate Workflows trigger.
fn validate_webhook_url(url: &str) -> Result<bool> {
    validate_webhook_target(url, WebhookTarget::Teams)
        .map(|parsed| {
            parsed
                .host_str()
                .is_some_and(|host| host.ends_with(".logic.azure.com"))
        })
        .map_err(|_| anyhow!("Paste the full Teams connection link copied from Teams."))
}

/// Swaps link and tag punctuation in scraped text for look-alikes, because Teams renders
/// markdown in every card field and documents no escape syntax.
fn plain_text(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            '[' => '\u{FF3B}',
            ']' => '\u{FF3D}',
            '(' => '\u{FF08}',
            ')' => '\u{FF09}',
            '<' => '\u{FF1C}',
            '>' => '\u{FF1E}',
            other => other,
        })
        .collect()
}

fn build_teams_payload(notification: &Notification) -> serde_json::Value {
    let job = &notification.job;
    let score = &notification.score;

    let theme_color = teams_theme_color(score.total);
    let salary_display = format_salary_range(job);

    let mut payload = json!({
        "@type": "MessageCard",
        "@context": "https://schema.org/extensions",
        "summary": format!("New job alert: {} at {}", plain_text(&job.title), plain_text(&job.company)),
        "themeColor": theme_color,
        "title": format!("🎯 High Match Job Alert ({}% Match)", (score.total * 100.0).round()),
        "sections": [
            {
                "activityTitle": format!("**{}**", plain_text(&job.title)),
                "activitySubtitle": format!("{} • {}", plain_text(&job.company), plain_text(&job.source)),
                "facts": [
                    {
                        "name": "Location:",
                        "value": job.location.as_deref().map_or_else(|| "N/A".to_string(), plain_text)
                    },
                    {
                        "name": "Salary:",
                        "value": salary_display
                    },
                    {
                        "name": "Remote:",
                        "value": if job.remote.unwrap_or(false) { "✅ Yes" } else { "❌ No" }
                    },
                    {
                        "name": "Match Score:",
                        "value": format!("{}%", (score.total * 100.0).round())
                    }
                ],
                "text": format!("**Why this matches:**\n\n{}", LOCAL_MATCH_DETAILS_MESSAGE)
            }
        ]
    });

    if let Some(href) = notification_job_href(&job.url) {
        payload["potentialAction"] = json!([
             {
                "@type": "OpenUri",
                "name": "View Full Job Posting",
                "targets": [
                    {
                        "os": "default",
                        "uri": href
                    }
                ]
            }
        ]);
    }

    payload
}

/// Builds the Adaptive Card message envelope that Teams Workflows triggers render.
fn build_teams_workflow_payload(notification: &Notification) -> serde_json::Value {
    let job = &notification.job;
    let match_percent = (notification.score.total * 100.0).round();

    let mut card = json!({
        "$schema": "http://adaptivecards.io/schemas/adaptive-card.json",
        "type": "AdaptiveCard",
        "version": "1.4",
        "body": [
            {
                "type": "TextBlock",
                "text": format!("High Match Job Alert ({}% Match)", match_percent),
                "size": "Medium",
                "weight": "Bolder",
                "wrap": true
            },
            {
                "type": "TextBlock",
                "text": format!("**{}**", plain_text(&job.title)),
                "wrap": true
            },
            {
                "type": "TextBlock",
                "text": format!("{} • {}", plain_text(&job.company), plain_text(&job.source)),
                "isSubtle": true,
                "wrap": true
            },
            {
                "type": "FactSet",
                "facts": [
                    {
                        "title": "Location:",
                        "value": job.location.as_deref().map_or_else(|| "N/A".to_string(), plain_text)
                    },
                    {
                        "title": "Salary:",
                        "value": format_salary_range(job)
                    },
                    {
                        "title": "Remote:",
                        "value": if job.remote.unwrap_or(false) { "Yes" } else { "No" }
                    },
                    {
                        "title": "Match Score:",
                        "value": format!("{}%", match_percent)
                    }
                ]
            },
            {
                "type": "TextBlock",
                "text": format!("**Why this matches:**\n\n{}", LOCAL_MATCH_DETAILS_MESSAGE),
                "wrap": true
            }
        ]
    });

    if let Some(href) = notification_job_href(&job.url) {
        card["actions"] = json!([
            {
                "type": "Action.OpenUrl",
                "title": "View Full Job Posting",
                "url": href
            }
        ]);
    }

    json!({
        "type": "message",
        "attachments": [
            {
                "contentType": "application/vnd.microsoft.card.adaptive",
                "content": card
            }
        ]
    })
}

fn teams_theme_color(score: f64) -> &'static str {
    if score >= 0.9 {
        "00FF00"
    } else if score >= 0.8 {
        "FFA500"
    } else {
        "0078D4"
    }
}

/// Send Teams notification via webhook
///
/// Workflows triggers receive an Adaptive Card; Office 365 connector links keep the MessageCard.
pub async fn send_teams_notification(webhook_url: &str, notification: &Notification) -> Result<()> {
    // Validate webhook URL before sending
    let payload = if validate_webhook_url(webhook_url)? {
        build_teams_workflow_payload(notification)
    } else {
        build_teams_payload(notification)
    };

    // Send POST request to Teams webhook with DNS/IP validation and pinned resolution.
    let response = jobsentinel_network::post_external_https_json(
        webhook_url,
        NOTIFICATION_HTTP_TIMEOUT,
        &payload,
    )
    .await
    .map_err(|error| anyhow!("Teams webhook request failed: {error}"))?;

    if !(200..300).contains(&response.status) {
        let error_summary = notification_provider_failure_summary(&response);
        return Err(anyhow!("Teams webhook failed: {}", error_summary));
    }

    Ok(())
}

#[cfg(test)]
#[path = "teams_tests.rs"]
mod tests;
