//! Detects whether a job is remote, hybrid, onsite, or unspecified from structured and text evidence.

use jobsentinel_domain::normalization::resolve_remote_status;
use jobsentinel_domain::Job;

pub use jobsentinel_domain::normalization::RemoteStatus;

/// Detect remote status from job data
pub fn detect_remote_status(job: &Job) -> RemoteStatus {
    let structured = job
        .remote
        .filter(|remote| *remote)
        .map(|_| RemoteStatus::Remote);
    resolve_remote_status(
        structured,
        &[
            &job.title,
            job.location.as_deref().unwrap_or(""),
            job.description.as_deref().unwrap_or(""),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::test_job;
    use jobsentinel_domain::Job;

    fn create_test_job(
        title: &str,
        location: Option<&str>,
        description: Option<&str>,
        remote: Option<bool>,
    ) -> Job {
        Job {
            id: 1,
            url: "https://example.com".to_string(),
            location: location.map(|s| s.to_string()),
            description: description.map(|s| s.to_string()),
            remote,
            ..test_job("test", title, "Test Co")
        }
    }

    #[test]
    fn test_detect_remote_explicit_flag() {
        let job = create_test_job("Care Coordinator", None, None, Some(true));
        assert_eq!(detect_remote_status(&job), RemoteStatus::Remote);
    }

    #[test]
    fn test_detect_remote_from_location() {
        let job = create_test_job("Care Coordinator", Some("Remote - US"), None, None);
        assert_eq!(detect_remote_status(&job), RemoteStatus::Remote);
    }

    #[test]
    fn test_detect_remote_from_title() {
        let job = create_test_job("Remote Care Coordinator", Some("Chicago"), None, None);
        assert_eq!(detect_remote_status(&job), RemoteStatus::Remote);
    }

    #[test]
    fn test_detect_hybrid_from_location() {
        let job = create_test_job("Care Coordinator", Some("Austin (Hybrid)"), None, None);
        assert_eq!(detect_remote_status(&job), RemoteStatus::Hybrid);
    }

    #[test]
    fn test_detect_hybrid_from_description() {
        let job = create_test_job(
            "Care Coordinator",
            Some("Austin"),
            Some("Flexible location - hybrid remote and office"),
            None,
        );
        assert_eq!(detect_remote_status(&job), RemoteStatus::Hybrid);
    }

    #[test]
    fn test_detect_onsite_from_description() {
        let job = create_test_job(
            "Care Coordinator",
            Some("Chicago"),
            Some("This is an on-site position"),
            None,
        );
        assert_eq!(detect_remote_status(&job), RemoteStatus::Onsite);
    }

    #[test]
    fn test_detect_unspecified() {
        let job = create_test_job(
            "Care Coordinator",
            Some("Austin, TX"),
            Some("Great benefits"),
            None,
        );
        assert_eq!(detect_remote_status(&job), RemoteStatus::Unspecified);
    }

    #[test]
    fn test_detect_wfh_as_remote() {
        let job = create_test_job(
            "Care Coordinator",
            None,
            Some("Work from home position"),
            None,
        );
        assert_eq!(detect_remote_status(&job), RemoteStatus::Remote);
    }

    #[test]
    fn test_detect_hybrid_priority_over_remote() {
        // If job says both "remote" and "hybrid", hybrid should win
        let job = create_test_job(
            "Care Coordinator",
            Some("Hybrid"),
            Some("Remote work with occasional office"),
            None,
        );
        assert_eq!(detect_remote_status(&job), RemoteStatus::Hybrid);
    }
}
