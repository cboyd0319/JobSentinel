//! Candidate-controlled application assistance: users review every application before submission,
//! and the app stops at security challenges instead of bypassing site protections.

mod ats_detector;
mod browser;
mod form_filler;

pub use ats_detector::AtsDetector;
pub use browser::{AutomationPage, BrowserManager, FillResult};
pub use form_filler::FormFiller;
pub use jobsentinel_domain::{
    screening_question_matches, ApplicationAttempt, ApplicationProfile, ApplicationProfileInput,
    AtsPlatform, AutomationStats, AutomationStatus, ScreeningAnswer,
};

pub(super) const GENERIC_AUTOMATION_PLATFORMS: &[AtsPlatform] = &[
    AtsPlatform::BreezyHr,
    AtsPlatform::JazzHr,
    AtsPlatform::Bullhorn,
    AtsPlatform::Jobvite,
    AtsPlatform::Teamtailor,
    AtsPlatform::SuccessFactors,
    AtsPlatform::OracleRecruiting,
    AtsPlatform::Phenom,
    AtsPlatform::Personio,
    AtsPlatform::Comeet,
    AtsPlatform::Jobylon,
    AtsPlatform::Eightfold,
    AtsPlatform::AdpRecruiting,
    AtsPlatform::Ukg,
    AtsPlatform::Rippling,
    AtsPlatform::ZohoRecruit,
    AtsPlatform::Freshteam,
    AtsPlatform::Pinpoint,
    AtsPlatform::JobScore,
];

pub(super) fn has_generic_automation_contract(platform: &AtsPlatform) -> bool {
    GENERIC_AUTOMATION_PLATFORMS.contains(platform)
}
