//! Defines the salary benchmark record read from stored H1B and user-reported data.

use super::SeniorityLevel;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Salary benchmark data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SalaryBenchmark {
    pub job_title: String,
    pub location: String,
    pub seniority_level: SeniorityLevel,
    pub min_salary: i64,
    pub p25_salary: i64,    // 25th percentile
    pub median_salary: i64, // 50th percentile
    pub p75_salary: i64,    // 75th percentile
    pub max_salary: i64,
    pub average_salary: i64,
    pub sample_size: i64,
    pub last_updated: DateTime<Utc>,
}
