// Verifies company preference normalization, fuzzy matching, and company score bonuses.
#![allow(clippy::float_cmp)] // Tests compare exact computed values.

use super::*;

#[test]
fn test_blocked_companies() {
    let mut config = create_test_config();
    config.blocked_companies = vec!["BadCompany".to_string(), "WorstCorp".to_string()];
    let mut job = create_test_job();
    job.company = "BadCompany Inc.".to_string();

    let engine = ScoringEngine::new(Arc::new(config));
    let score = engine.score(&job);

    assert_eq!(
        score.breakdown.company, 0.0,
        "Blocked company should get 0 score"
    );
    assert!(
        score.reasons.iter().any(|r| r.contains("blocklisted")),
        "Should have blocklisted reason, got: {:?}",
        score.reasons
    );
}

#[test]
fn test_preferred_companies() {
    let mut config = create_test_config();
    config.preferred_companies = vec!["Metro Transit".to_string(), "CommunityCare".to_string()];
    let mut job = create_test_job();
    job.company = "Metro Transit LLC".to_string();

    let engine = ScoringEngine::new(Arc::new(config));
    let score = engine.score(&job);

    // Should get 1.5x bonus (0.10 * 1.5 = 0.15)
    assert!(
        (score.breakdown.company - 0.15).abs() < 0.001,
        "Preferred company should get 1.5x bonus"
    );
    assert!(
        score
            .reasons
            .iter()
            .any(|r| r.contains("preferred") && r.contains("+50% bonus")),
        "Should have preferred reason with bonus, got: {:?}",
        score.reasons
    );
}

#[test]
fn test_company_neutral() {
    let mut config = create_test_config();
    config.preferred_companies = vec!["Metro Transit".to_string()];
    config.blocked_companies = vec!["BadCompany".to_string()];
    let mut job = create_test_job();
    job.company = "County Services".to_string(); // Not in either list

    let engine = ScoringEngine::new(Arc::new(config));
    let score = engine.score(&job);

    // Should get full base score
    assert!(
        (score.breakdown.company - 0.10).abs() < 0.001,
        "Neutral company should get base score"
    );
    assert!(
        score.reasons.iter().any(|r| r.contains("neutral")),
        "Should have neutral reason, got: {:?}",
        score.reasons
    );
}

#[test]
fn test_company_no_preferences() {
    let config = create_test_config();
    let job = create_test_job();

    let engine = ScoringEngine::new(Arc::new(config));
    let score = engine.score(&job);

    // Should get full base score
    assert!(
        (score.breakdown.company - 0.10).abs() < 0.001,
        "Should get base score with no preferences configured"
    );
    assert!(
        score
            .reasons
            .iter()
            .any(|r| r.contains("No company preferences configured")),
        "Should have no preferences reason, got: {:?}",
        score.reasons
    );
}

#[test]
fn test_company_fuzzy_matching_case_insensitive() {
    let mut config = create_test_config();
    config.preferred_companies = vec!["communitycare".to_string()];
    let mut job = create_test_job();
    job.company = "COMMUNITYCARE INC".to_string();

    let engine = ScoringEngine::new(Arc::new(config));
    let score = engine.score(&job);

    assert!(
        (score.breakdown.company - 0.15).abs() < 0.001,
        "Case-insensitive fuzzy match should work"
    );
}

#[test]
fn test_company_fuzzy_matching_suffixes() {
    let mut config = create_test_config();
    config.blocked_companies = vec!["BadCorp".to_string()];
    let mut job = create_test_job();

    // Test various suffixes
    let test_cases = vec![
        "BadCorp Inc",
        "BadCorp Inc.",
        "BadCorp LLC",
        "BadCorp Ltd",
        "BadCorp Corporation",
        "BadCorp Co.",
    ];

    for company_name in test_cases {
        job.company = company_name.to_string();
        let engine = ScoringEngine::new(Arc::new(config.clone()));
        let score = engine.score(&job);

        assert_eq!(
            score.breakdown.company, 0.0,
            "Should match '{}' as blocklisted",
            company_name
        );
    }
}

#[test]
fn test_company_partial_match() {
    let mut config = create_test_config();
    config.preferred_companies = vec!["Metro Transit".to_string()];
    let mut job = create_test_job();
    job.company = "Metro Transit Community Services".to_string();

    let engine = ScoringEngine::new(Arc::new(config));
    let score = engine.score(&job);

    // Use approximate comparison for floating point
    assert!(
        (score.breakdown.company - 0.15).abs() < 0.001,
        "Partial match (contains) should work, got: {}",
        score.breakdown.company
    );
}

#[test]
fn test_blocked_companies_takes_precedence() {
    let mut config = create_test_config();
    config.preferred_companies = vec!["BadCompany".to_string()];
    config.blocked_companies = vec!["BadCompany".to_string()];
    let mut job = create_test_job();
    job.company = "BadCompany Inc.".to_string();

    let engine = ScoringEngine::new(Arc::new(config));
    let score = engine.score(&job);

    assert_eq!(
        score.breakdown.company, 0.0,
        "Blocked companies should take precedence over preferred companies"
    );
    assert!(
        score.reasons.iter().any(|r| r.contains("blocklisted")),
        "Should show blocklisted reason"
    );
}

#[test]
fn test_normalize_company_name() {
    assert_eq!(normalize_company_name("Metro Transit LLC"), "metro transit");
    assert_eq!(
        normalize_company_name("County Services Corporation"),
        "county services"
    );
    assert_eq!(
        normalize_company_name("Neighborhood Health Inc."),
        "neighborhood health"
    );
    assert_eq!(normalize_company_name("Harbor Retail Co"), "harbor retail");
    assert_eq!(normalize_company_name("  Spaces  Inc  "), "spaces");
    assert_eq!(normalize_company_name("Company L.L.C."), "company");
}

#[test]
fn test_fuzzy_match_company() {
    // Exact match after normalization
    assert!(fuzzy_match_company("Metro Transit LLC", "Metro Transit"));
    assert!(fuzzy_match_company(
        "County Services Corporation",
        "County Services Corp"
    ));

    // Partial match
    assert!(fuzzy_match_company(
        "Metro Transit Community Services",
        "Metro Transit"
    ));
    assert!(fuzzy_match_company(
        "Neighborhood Health Inc",
        "Neighborhood Health"
    ));

    // Case insensitive
    assert!(fuzzy_match_company("COMMUNITYCARE INC", "communitycare"));

    // Should not match
    assert!(!fuzzy_match_company("Metro Transit", "Harbor Retail"));
    assert!(!fuzzy_match_company(
        "County Services",
        "Public Benefit Office"
    ));
}

#[test]
fn empty_company_never_matches_company_lists() {
    assert!(!fuzzy_match_company("", "Metro Transit"));
    assert!(!fuzzy_match_company("Metro Transit", " "));

    let mut config = create_test_config();
    config.blocked_companies = vec!["BadCorp".to_string()];
    let mut job = create_test_job();
    job.company = String::new();
    let score = ScoringEngine::new(Arc::new(config)).score(&job);

    assert!(
        (score.breakdown.company - 0.10).abs() < 0.001,
        "Empty company should stay neutral, got: {}",
        score.breakdown.company
    );
}

#[test]
fn test_company_scoring_with_multiple_lists() {
    let mut config = create_test_config();
    config.preferred_companies = vec![
        "Metro Transit".to_string(),
        "CommunityCare".to_string(),
        "Harbor Retail".to_string(),
    ];
    config.blocked_companies = vec!["BadCorp".to_string(), "WorstCompany".to_string()];

    let engine = ScoringEngine::new(Arc::new(config));

    // Test preferred company (use approximate comparison for floating point).
    let mut job = create_test_job();
    job.company = "Harbor Retail Supply Services".to_string();
    let score = engine.score(&job);
    assert!(
        (score.breakdown.company - 0.15).abs() < 0.001,
        "Preferred company should receive a bonus, got: {}",
        score.breakdown.company
    );

    // Test blocked company.
    job.company = "WorstCompany LLC".to_string();
    let score = engine.score(&job);
    assert_eq!(
        score.breakdown.company, 0.0,
        "WorstCompany should be blocked"
    );

    // Test neutral (use approximate comparison for floating point)
    job.company = "County Services".to_string();
    let score = engine.score(&job);
    assert!(
        (score.breakdown.company - 0.10).abs() < 0.001,
        "County Services should be neutral, got: {}",
        score.breakdown.company
    );
}
