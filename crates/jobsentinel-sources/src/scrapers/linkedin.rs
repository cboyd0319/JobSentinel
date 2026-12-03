//! LinkedIn source boundary: JobSentinel runs no hidden LinkedIn collection; users rely on
//! user-opened search links, manual entry, and Browser Import for pages they choose.

pub const LINKEDIN_AUTOMATION_DISABLED_MESSAGE: &str =
    "JobSentinel does not run hidden LinkedIn monitoring. Use LinkedIn when you choose, \
     then use JobSentinel to keep a local record of jobs you save, apply to, \
     track, or review. JobSentinel will not click for you, read LinkedIn pages \
     in the background, or save your sign-in. LinkedIn says third-party software \
     that scrapes or automates activity can violate its User Agreement, may lead \
     to account restrictions, and may raise privacy-law concerns.";
