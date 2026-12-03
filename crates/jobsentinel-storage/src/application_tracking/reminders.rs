//! Reminder management for applications

use super::tracker::ApplicationTracker;
use super::types::*;
use anyhow::Result;
use chrono::{DateTime, Utc};

impl ApplicationTracker {
    /// Set a reminder for an application
    pub async fn set_reminder(
        &self,
        application_id: i64,
        reminder_type: &str,
        reminder_time: DateTime<Utc>,
        message: &str,
    ) -> Result<()> {
        let mut transaction = self.db.begin().await?;
        Self::set_reminder_on(
            &mut transaction,
            application_id,
            reminder_type,
            reminder_time,
            message,
        )
        .await?;
        transaction.commit().await?;
        Ok(())
    }

    pub(super) async fn set_reminder_on(
        connection: &mut sqlx::SqliteConnection,
        application_id: i64,
        reminder_type: &str,
        reminder_time: DateTime<Utc>,
        message: &str,
    ) -> Result<()> {
        let reminder_time_str = reminder_time.to_rfc3339();

        sqlx::query!(
            "INSERT INTO application_reminders (application_id, reminder_type, reminder_time, message)
             VALUES (?, ?, ?, ?)",
            application_id,
            reminder_type,
            reminder_time_str,
            message
        )
        .execute(&mut *connection)
        .await?;

        // Log reminder set event
        Self::log_event_on(
            connection,
            application_id,
            "reminder_set",
            serde_json::json!({
                "type": reminder_type,
                "time": reminder_time_str,
                "has_message": !message.trim().is_empty(),
                "message_chars": message.chars().count()
            }),
        )
        .await?;

        Ok(())
    }

    /// Get pending reminders
    pub async fn get_pending_reminders(&self) -> Result<Vec<PendingReminder>> {
        let now = Utc::now().to_rfc3339();

        let reminders = sqlx::query_as::<_, PendingReminder>(
            r#"
            SELECT
                r.id,
                r.application_id,
                r.reminder_type,
                r.reminder_time,
                r.message,
                a.job_hash,
                j.title as job_title,
                j.company
            FROM application_reminders r
            JOIN applications a ON r.application_id = a.id
            JOIN jobs j ON a.job_hash = j.hash
            WHERE r.completed = 0 AND r.reminder_time <= ?
              AND a.status NOT IN ('offer_accepted', 'offer_rejected', 'rejected', 'ghosted', 'withdrawn')
            ORDER BY r.reminder_time ASC
            "#,
        )
        .bind(now)
        .fetch_all(&self.db)
        .await?;

        Ok(reminders)
    }

    /// Mark reminder as completed
    pub async fn complete_reminder(&self, reminder_id: i64) -> Result<()> {
        let now = Utc::now().to_rfc3339();

        sqlx::query!(
            "UPDATE application_reminders SET completed = 1, completed_at = ? WHERE id = ?",
            now,
            reminder_id
        )
        .execute(&self.db)
        .await?;

        Ok(())
    }
}
