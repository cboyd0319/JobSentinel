//! Covers required screening, clearance and skills-only constraints in ATS review.
#![allow(clippy::float_cmp)] // Tests compare exact computed values.

use super::{sample_resume, skill_category};
use crate::{AtsAnalyzer, HardConstraintCategory, RequirementMatchState};

#[test]
fn test_missing_required_hard_constraint_caps_overall_score() {
    let mut resume = sample_resume();
    resume.resume.summary =
        Some("Customer success manager with onboarding, retention, and CRM experience".to_string());
    resume.resume.skills = vec![
        skill_category("Customer service", "Client Services"),
        skill_category("CRM", "Tools"),
        skill_category("Salesforce", "Tools"),
    ];

    let result = AtsAnalyzer::analyze_for_job(
        &resume,
        "Required: customer service, CRM, Salesforce, security clearance",
    );

    assert!(result.overall_score <= 60.0);
    assert!(result.hard_constraint_risks.iter().any(|risk| {
        risk.requirement == "security clearance"
            && risk.category == HardConstraintCategory::SecurityClearance
            && risk.score_cap == 60.0
            && risk.action.contains("Check clearance before tailoring")
    }));
    assert!(result.requirement_reviews.iter().any(|review| {
        review.keyword == "security clearance"
            && review.hard_constraint
            && review.match_state == RequirementMatchState::Missing
    }));
}

#[test]
fn test_security_clearance_wording_stays_unconfirmed_and_capped() {
    let result = AtsAnalyzer::analyze_text_for_job(
        "Jordan Lee\njordan@example.com\n\nSummary\nActive clearance.",
        &[],
        "Required: security clearance",
    );

    let clearance = result
        .requirement_reviews
        .iter()
        .find(|review| review.keyword == "security clearance")
        .expect("clearance review");
    assert_eq!(clearance.match_state, RequirementMatchState::Implied);
    assert!(clearance.hard_constraint);
    assert!(clearance.evidence_sections.contains(&"summary".to_string()));
    assert!(result
        .hard_constraint_risks
        .iter()
        .any(|risk| risk.requirement == "security clearance"));
    assert!(result.overall_score <= 60.0);
}

#[test]
fn structured_clearance_wording_stays_unconfirmed_and_capped() {
    let mut resume = sample_resume();
    resume.resume.summary = Some("Active clearance".to_string());

    let result = AtsAnalyzer::analyze_for_job(&resume, "Required: security clearance");
    let clearance = result
        .requirement_reviews
        .iter()
        .find(|review| review.keyword == "security clearance")
        .expect("clearance review");

    assert_eq!(clearance.match_state, RequirementMatchState::Implied);
    assert!(result.overall_score <= 60.0);
    assert!(result
        .hard_constraint_risks
        .iter()
        .any(|risk| risk.requirement == "security clearance"));
}

#[test]
fn test_skills_only_required_hard_constraint_caps_overall_score() {
    let result = AtsAnalyzer::analyze_text_for_job(
        "Jordan Lee\njordan@example.com\n\nSummary\nCustomer support lead.",
        &["security clearance".to_string()],
        "Required: customer service, security clearance",
    );

    let clearance = result
        .requirement_reviews
        .iter()
        .find(|review| review.keyword == "security clearance")
        .expect("clearance review");
    assert_eq!(clearance.match_state, RequirementMatchState::Implied);
    assert!(clearance.hard_constraint);
    assert!(clearance.evidence_sections.contains(&"skills".to_string()));
    assert!(result.overall_score <= 60.0);
    assert!(result.hard_constraint_risks.iter().any(|risk| {
        risk.requirement == "security clearance"
            && risk.category == HardConstraintCategory::SecurityClearance
            && risk.score_cap == 60.0
    }));
}

#[test]
fn test_missing_required_background_screening_caps_overall_score() {
    let resume = sample_resume();

    let result = AtsAnalyzer::analyze_for_job(
        &resume,
        "Required: client intake, background check, drug screen",
    );

    assert!(result.overall_score <= 70.0);
    assert!(result.hard_constraint_risks.iter().any(|risk| {
        risk.requirement == "background check"
            && risk.category == HardConstraintCategory::BackgroundScreening
            && risk.score_cap == 70.0
            && risk.action.contains("Check background, drug")
    }));
    assert!(result.hard_constraint_risks.iter().any(|risk| {
        risk.requirement == "drug screen"
            && risk.category == HardConstraintCategory::BackgroundScreening
            && risk.score_cap == 70.0
    }));
    assert!(result.requirement_reviews.iter().any(|review| {
        review.keyword == "background check"
            && review.hard_constraint
            && review.match_state == RequirementMatchState::Missing
    }));
}

#[test]
fn test_background_check_accepts_background_screening_evidence() {
    let result = AtsAnalyzer::analyze_text_for_job(
            "Jordan Lee\njordan@example.com\n\nSummary\nCompleted background screening for client-site work.",
            &[],
            "Required: background check",
        );

    let background_check = result
        .requirement_reviews
        .iter()
        .find(|review| review.keyword == "background check")
        .expect("background check review");
    assert_eq!(background_check.match_state, RequirementMatchState::Direct);
    assert!(background_check.hard_constraint);
    assert!(background_check
        .evidence_sections
        .contains(&"summary".to_string()));
    assert!(!result
        .hard_constraint_risks
        .iter()
        .any(|risk| risk.requirement == "background check"));
}

#[test]
fn test_drug_screen_accepts_drug_test_evidence() {
    let result = AtsAnalyzer::analyze_text_for_job(
            "Jordan Lee\njordan@example.com\n\nSummary\nCompleted drug testing for safety-sensitive site work.",
            &[],
            "Required: drug screen",
        );

    let drug_screen = result
        .requirement_reviews
        .iter()
        .find(|review| review.keyword == "drug screen")
        .expect("drug screen review");
    assert_eq!(drug_screen.match_state, RequirementMatchState::Direct);
    assert!(drug_screen.hard_constraint);
    assert!(!result
        .hard_constraint_risks
        .iter()
        .any(|risk| risk.requirement == "drug screen"));
}

#[test]
fn inline_requirement_word_does_not_hide_earlier_hard_constraint() {
    let result = AtsAnalyzer::analyze_text_for_job(
        "Jordan Lee\njordan@example.com\n\nSummary\nCustomer service lead.",
        &[],
        "Qualifications:\n- Active security clearance required\n- Customer service",
    );

    assert!(result.hard_constraint_risks.iter().any(|risk| {
        risk.requirement == "security clearance"
            && risk.category == HardConstraintCategory::SecurityClearance
    }));
    assert!(result.overall_score <= 60.0);
}

#[test]
fn supervising_staff_does_not_satisfy_staff_level_seniority() {
    let result = AtsAnalyzer::analyze_text_for_job(
        "Jordan Lee\njordan@example.com\n\nExperience\nFront desk coordinator. Supervised staff schedules and trained new staff.",
        &[],
        "Required: staff-level experience, scheduling",
    );

    assert!(result
        .hard_constraint_risks
        .iter()
        .any(|risk| risk.requirement == "staff/principal-level experience"));
}

#[test]
fn inline_required_sentence_keeps_its_constraint_and_preferred_clause() {
    let result = AtsAnalyzer::analyze_text_for_job(
        "Jordan Lee\njordan@example.com\n\nSummary\nCustomer service lead.",
        &[],
        "Preferred: Salesforce. Active security clearance required; customer service",
    );

    assert!(result
        .hard_constraint_risks
        .iter()
        .any(|risk| risk.requirement == "security clearance"));
    assert!(result.requirement_reviews.iter().any(|review| {
        review.keyword == "salesforce" && review.importance == crate::KeywordImportance::Preferred
    }));
}

#[test]
fn bare_heading_line_keeps_first_listed_hard_constraint() {
    let result = AtsAnalyzer::analyze_text_for_job(
        "Jordan Lee\njordan@example.com\n\nSummary\nCustomer service lead.",
        &[],
        "Qualifications\n- Active security clearance\n- Customer service required",
    );

    assert!(result
        .hard_constraint_risks
        .iter()
        .any(|risk| risk.requirement == "security clearance"));
}

#[test]
fn bare_preferred_heading_ends_required_section() {
    let result = AtsAnalyzer::analyze_text_for_job(
        "Jordan Lee\njordan@example.com\n\nSummary\nCustomer service and CRM lead.",
        &[],
        "Required\n- Customer service\n- CRM\nPreferred\n- Security clearance",
    );

    assert!(result.requirement_reviews.iter().any(|review| {
        review.keyword == "security clearance"
            && review.importance == crate::KeywordImportance::Preferred
    }));
    assert!(result.hard_constraint_risks.is_empty());
}
