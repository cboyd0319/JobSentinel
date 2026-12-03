//! Defines the fixed job-scoring weight configuration and its defaults.

/// Scoring weight configuration
///
/// All weights are in range [0.0, 1.0] and sum to 1.0.
#[derive(Debug, Clone)]
pub struct ScoringConfig {
    /// Skills match weight (default: 0.40)
    pub skills_weight: f64,

    /// Salary match weight (default: 0.25)
    pub salary_weight: f64,

    /// Location match weight (default: 0.20)
    pub location_weight: f64,

    /// Company preference weight (default: 0.10)
    pub company_weight: f64,

    /// Job recency weight (default: 0.05)
    pub recency_weight: f64,
}

impl Default for ScoringConfig {
    fn default() -> Self {
        Self {
            skills_weight: 0.40,
            salary_weight: 0.25,
            location_weight: 0.20,
            company_weight: 0.10,
            recency_weight: 0.05,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_weights_sum_to_one() {
        let config = ScoringConfig::default();
        let sum = config.skills_weight
            + config.salary_weight
            + config.location_weight
            + config.company_weight
            + config.recency_weight;
        assert!((sum - 1.0).abs() < 1e-9);
    }
}
