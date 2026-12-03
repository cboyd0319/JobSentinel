//! Formats bounded HTML and plain-text job alerts and sends them through async SMTP.

use super::{
    notification_job_href, Notification, LOCAL_JOB_LINK_MESSAGE, LOCAL_MATCH_DETAILS_MESSAGE,
};
use crate::EmailConfig;
use anyhow::{anyhow, Context, Result};
use jobsentinel_security::encode_html_text as escape_html;
use lettre::{
    message::{header::ContentType, Mailbox, MultiPart},
    transport::smtp::authentication::Credentials,
    AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor,
};

/// Send email notification
pub async fn send_email_notification(
    config: &EmailConfig,
    notification: &Notification,
) -> Result<()> {
    let to_addresses: Vec<Mailbox> = config
        .to_emails
        .iter()
        .map(|email| email.parse())
        .collect::<Result<Vec<_>, _>>()
        .context("Invalid recipient email address")?;
    let from_address: Mailbox = config
        .from_email
        .parse()
        .context("Invalid from email address")?;
    let mailer = smtp_mailer(config)?;

    // Send to each recipient (some SMTP servers require individual sends)
    for to_address in to_addresses {
        let email = build_alert_message(from_address.clone(), to_address, notification)?;
        mailer
            .send(email)
            .await
            .context("Failed to send email via SMTP")?;
    }

    Ok(())
}

/// Build one alert with a plain-text fallback and an HTML part.
fn build_alert_message(from: Mailbox, to: Mailbox, notification: &Notification) -> Result<Message> {
    let (job, score) = (&notification.job, &notification.score);
    Message::builder()
        .from(from)
        .to(to)
        .subject(format!(
            "🎯 High Match Job Alert: {} at {}",
            job.title, job.company
        ))
        .multipart(MultiPart::alternative_plain_html(
            format_text_email(job, score),
            format_html_email(job, score),
        ))
        .context("Failed to build email message")
}

fn smtp_mailer(config: &EmailConfig) -> Result<AsyncSmtpTransport<Tokio1Executor>> {
    let builder = if config.use_starttls {
        // STARTTLS (port 587)
        AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&config.smtp_server)
            .context("Failed to create STARTTLS relay")?
    } else {
        // Direct TLS/SSL (port 465)
        AsyncSmtpTransport::<Tokio1Executor>::relay(&config.smtp_server)
            .context("Failed to create SMTP relay")?
    };
    let creds = Credentials::new(config.smtp_username.clone(), config.smtp_password.clone());
    Ok(builder.credentials(creds).port(config.smtp_port).build())
}

/// Format email as HTML
fn format_html_email(
    job: &jobsentinel_domain::Job,
    score: &jobsentinel_intelligence::JobScore,
) -> String {
    let title = escape_html(&job.title);
    let company = escape_html(&job.company);
    let location = escape_html(job.location.as_deref().unwrap_or("N/A"));
    let source = escape_html(&job.source);
    let salary_display = super::format_salary_range(job);
    let salary_display = escape_html(&salary_display);

    let reason_items = format!("<li>{}</li>", escape_html(LOCAL_MATCH_DETAILS_MESSAGE));

    let job_link = validated_job_href(&job.url)
        .map(|href| {
            format!(
                r#"<a href="{}" style="display: inline-block; background: #3b82f6; color: white; padding: 12px 32px; border-radius: 6px; text-decoration: none; font-weight: 600; font-size: 16px;">
                    View Full Job Posting
                </a>"#,
                escape_html(&href)
            )
        })
        .unwrap_or_else(|| {
            r#"<span style="display: inline-block; background: #6b7280; color: white; padding: 12px 32px; border-radius: 6px; font-weight: 600; font-size: 16px;">
                    Open this job in JobSentinel
                </span>"#
                .to_string()
        });

    let remote_badge = if job.remote.unwrap_or(false) {
        r#"<span style="background: #10b981; color: white; padding: 4px 8px; border-radius: 4px; font-size: 12px; font-weight: 600;">🌍 REMOTE</span>"#
    } else {
        ""
    };

    format!(
        r#"<!DOCTYPE html>
<html>
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Job Alert</title>
</head>
<body style="font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, 'Helvetica Neue', Arial, sans-serif; line-height: 1.6; color: #333; max-width: 600px; margin: 0 auto; padding: 20px;">
    <div style="background: linear-gradient(135deg, #667eea 0%, #764ba2 100%); color: white; padding: 30px; border-radius: 8px 8px 0 0; text-align: center;">
        <h1 style="margin: 0; font-size: 24px;">🎯 High Match Job Alert</h1>
        <p style="margin: 10px 0 0 0; opacity: 0.9;">JobSentinel found a great opportunity for you</p>
    </div>

    <div style="background: #f9fafb; padding: 30px; border-radius: 0 0 8px 8px; border: 1px solid #e5e7eb; border-top: none;">
        <div style="background: white; padding: 24px; border-radius: 8px; box-shadow: 0 1px 3px rgba(0,0,0,0.1);">
            <h2 style="margin: 0 0 16px 0; color: #1f2937; font-size: 20px;">{}</h2>

            <div style="margin-bottom: 16px;">
                <span style="background: #3b82f6; color: white; padding: 6px 12px; border-radius: 16px; font-size: 14px; font-weight: 600;">
                    {} Match
                </span>
                {}
            </div>

            <table style="width: 100%; margin: 20px 0; border-collapse: collapse;">
                <tr>
                    <td style="padding: 12px 0; border-bottom: 1px solid #e5e7eb;">
                        <strong style="color: #6b7280;">Company:</strong>
                    </td>
                    <td style="padding: 12px 0; border-bottom: 1px solid #e5e7eb; text-align: right;">
                        {}
                    </td>
                </tr>
                <tr>
                    <td style="padding: 12px 0; border-bottom: 1px solid #e5e7eb;">
                        <strong style="color: #6b7280;">Location:</strong>
                    </td>
                    <td style="padding: 12px 0; border-bottom: 1px solid #e5e7eb; text-align: right;">
                        {}
                    </td>
                </tr>
                <tr>
                    <td style="padding: 12px 0; border-bottom: 1px solid #e5e7eb;">
                        <strong style="color: #6b7280;">Salary:</strong>
                    </td>
                    <td style="padding: 12px 0; border-bottom: 1px solid #e5e7eb; text-align: right;">
                        {}
                    </td>
                </tr>
                <tr>
                    <td style="padding: 12px 0; border-bottom: 1px solid #e5e7eb;">
                        <strong style="color: #6b7280;">Source:</strong>
                    </td>
                    <td style="padding: 12px 0; border-bottom: 1px solid #e5e7eb; text-align: right;">
                        {}
                    </td>
                </tr>
            </table>

            <div style="margin: 24px 0;">
                <h3 style="margin: 0 0 12px 0; color: #1f2937; font-size: 16px;">Why this matches your preferences:</h3>
                <ul style="margin: 0; padding-left: 20px; color: #4b5563;">
                    {}
                </ul>
            </div>

            <div style="text-align: center; margin-top: 30px;">
                {}
            </div>
        </div>

        <div style="text-align: center; margin-top: 20px; color: #6b7280; font-size: 14px;">
            <p>This alert was sent by <strong>JobSentinel</strong> because this job scored <strong>{:.0}%</strong> match</p>
            <p style="margin-top: 8px; font-size: 12px;">You can adjust your notification preferences in the JobSentinel app settings</p>
        </div>
    </div>
</body>
</html>"#,
        title,
        (score.total * 100.0).round(),
        remote_badge,
        company,
        location,
        salary_display,
        source,
        reason_items,
        job_link,
        score.total * 100.0,
    )
}

fn validated_job_href(url: &str) -> Option<String> {
    notification_job_href(url)
}

/// Format email as plain text (fallback for non-HTML clients)
fn format_text_email(
    job: &jobsentinel_domain::Job,
    score: &jobsentinel_intelligence::JobScore,
) -> String {
    let salary_display = super::format_salary_range(job);
    let local_match_details = format!("  - {}", LOCAL_MATCH_DETAILS_MESSAGE);
    let job_link =
        validated_job_href(&job.url).unwrap_or_else(|| LOCAL_JOB_LINK_MESSAGE.to_string());

    format!(
        r#"🎯 HIGH MATCH JOB ALERT
{}
Match Score: {:.0}%

COMPANY: {}
LOCATION: {}
SALARY: {}
SOURCE: {}
REMOTE: {}

WHY THIS MATCHES:
{}

VIEW JOB: {}

---
This alert was sent by JobSentinel because this job scored {:.0}% match.
You can adjust your notification preferences in the app settings.
"#,
        job.title,
        score.total * 100.0,
        job.company,
        job.location.as_deref().unwrap_or("N/A"),
        salary_display,
        job.source,
        if job.remote.unwrap_or(false) {
            "Yes"
        } else {
            "No"
        },
        local_match_details,
        job_link,
        score.total * 100.0,
    )
}

/// Validate email configuration by sending a test email
pub async fn validate_email_config(config: &EmailConfig) -> Result<bool> {
    // Parse addresses
    let from_address: Mailbox = config
        .from_email
        .parse()
        .context("Invalid from email address")?;

    let to_address: Mailbox = config
        .to_emails
        .first()
        .ok_or_else(|| anyhow!("No recipient emails configured"))?
        .parse()
        .context("Invalid recipient email address")?;

    // Build test message
    let email = Message::builder()
        .from(from_address)
        .to(to_address)
        .subject("JobSentinel Email Test")
        .header(ContentType::TEXT_HTML)
        .body(
            r#"<html>
<body style="font-family: Arial, sans-serif; padding: 20px;">
    <h2 style="color: #3b82f6;">✅ Email Configuration Successful!</h2>
    <p>This is a test email from JobSentinel to verify your SMTP settings are working correctly.</p>
    <p>You should now receive job alerts at this email address when high-matching jobs are found.</p>
    <hr style="margin: 20px 0; border: none; border-top: 1px solid #e5e7eb;">
    <p style="color: #6b7280; font-size: 14px;">If you did not request this test, please check your JobSentinel settings.</p>
</body>
</html>"#
                .to_string(),
        )
        .context("Failed to build test email")?;

    smtp_mailer(config)?
        .send(email)
        .await
        .context("Failed to send test email")?;

    Ok(true)
}

#[cfg(test)]
mod tests;
