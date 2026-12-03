//! Stores, decodes, and marks read the market alerts raised from job-market anomalies.

use crate::sqlite_time::parse_sqlite_datetime;
use anyhow::Result;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{Row, SqlitePool};

/// Market alert types
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AlertType {
    SkillSurge,   // Skill demand suddenly increased
    SalarySpike,  // Salaries jumped significantly
    HiringFreeze, // Company stopped hiring
    HiringSpree,  // Company hiring aggressively
    LocationBoom, // New hot location
    RoleObsolete, // Role demand declining
}

impl AlertType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SkillSurge => "skill_surge",
            Self::SalarySpike => "salary_spike",
            Self::HiringFreeze => "hiring_freeze",
            Self::HiringSpree => "hiring_spree",
            Self::LocationBoom => "location_boom",
            Self::RoleObsolete => "role_obsolete",
        }
    }

    pub fn parse(s: &str) -> Self {
        match s {
            "skill_surge" => Self::SkillSurge,
            "salary_spike" => Self::SalarySpike,
            "hiring_freeze" => Self::HiringFreeze,
            "hiring_spree" => Self::HiringSpree,
            "location_boom" => Self::LocationBoom,
            "role_obsolete" => Self::RoleObsolete,
            _ => Self::SkillSurge,
        }
    }
}

/// Alert severity levels
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AlertSeverity {
    Info,
    Warning,
    Critical,
}

impl AlertSeverity {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Info => "info",
            Self::Warning => "warning",
            Self::Critical => "critical",
        }
    }

    pub fn parse(s: &str) -> Self {
        match s {
            "info" => Self::Info,
            "warning" => Self::Warning,
            "critical" => Self::Critical,
            _ => Self::Info,
        }
    }
}

/// Entity types for alerts
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum EntityType {
    Skill,
    Company,
    Location,
    Role,
}

impl EntityType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Skill => "skill",
            Self::Company => "company",
            Self::Location => "location",
            Self::Role => "role",
        }
    }

    pub fn parse(s: &str) -> Self {
        match s {
            "skill" => Self::Skill,
            "company" => Self::Company,
            "location" => Self::Location,
            "role" => Self::Role,
            _ => Self::Skill,
        }
    }
}

/// Market alert
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketAlert {
    pub id: i64,
    pub alert_type: AlertType,
    pub title: String,
    pub description: String,
    pub severity: AlertSeverity,
    pub related_entity: Option<String>,
    pub related_entity_type: Option<EntityType>,
    pub metric_value: Option<f64>,
    pub metric_change_pct: Option<f64>,
    pub is_read: bool,
    pub created_at: DateTime<Utc>,
}

fn row_to_alert(r: &sqlx::sqlite::SqliteRow) -> Result<MarketAlert> {
    let created_str: String = r.try_get("created_at")?;
    let created_at = parse_sqlite_datetime(&created_str)?;

    Ok(MarketAlert {
        id: r.try_get("id")?,
        alert_type: AlertType::parse(&r.try_get::<String, _>("alert_type")?),
        title: r.try_get("title")?,
        description: r.try_get("description")?,
        severity: AlertSeverity::parse(&r.try_get::<String, _>("severity")?),
        related_entity: r.try_get("related_entity")?,
        related_entity_type: r
            .try_get::<Option<String>, _>("related_entity_type")?
            .map(|t| EntityType::parse(&t)),
        metric_value: r.try_get("metric_value")?,
        metric_change_pct: r.try_get("metric_change_pct")?,
        is_read: r.try_get::<Option<bool>, _>("is_read")?.unwrap_or(false),
        created_at,
    })
}

/// Get all unread market alerts
pub(super) async fn get_unread_alerts(db: &SqlitePool) -> Result<Vec<MarketAlert>> {
    let rows = sqlx::query(
        r#"
        SELECT
            id, alert_type, title, description, severity,
            related_entity, related_entity_type,
            metric_value, metric_change_pct, is_read, created_at
        FROM market_alerts
        WHERE is_read = 0
        ORDER BY created_at DESC
        "#,
    )
    .fetch_all(db)
    .await?;

    rows.iter().map(row_to_alert).collect()
}

/// Mark all alerts as read
pub(super) async fn mark_all_read(db: &SqlitePool) -> Result<u64> {
    let result = sqlx::query("UPDATE market_alerts SET is_read = 1 WHERE is_read = 0")
        .execute(db)
        .await?;

    Ok(result.rows_affected())
}

/// Mark a single alert as read by ID
pub(super) async fn mark_alert_read(db: &SqlitePool, id: i64) -> Result<bool> {
    let result = sqlx::query("UPDATE market_alerts SET is_read = 1 WHERE id = ?")
        .bind(id)
        .execute(db)
        .await?;

    Ok(result.rows_affected() > 0)
}

#[cfg(test)]
#[path = "alerts_tests.rs"]
mod tests;
