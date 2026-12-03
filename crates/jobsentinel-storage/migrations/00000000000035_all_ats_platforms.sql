-- no-transaction
-- Rebuilds application_attempts to allow every detected ATS platform, with foreign keys off so child rows stay.

PRAGMA foreign_keys = OFF;

BEGIN;

CREATE TABLE application_attempts_new (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    job_hash TEXT NOT NULL,
    application_id INTEGER, -- Links to applications table if created
    status TEXT NOT NULL CHECK(status IN (
        'pending',        -- Queued for automation
        'in_progress',    -- Currently being processed
        'awaiting_approval', -- Needs user approval
        'submitted',      -- Successfully submitted
        'failed',         -- Failed (see error_message)
        'cancelled'       -- User cancelled
    )),
    ats_platform TEXT CHECK(ats_platform IN (
        'greenhouse', 'lever', 'workday', 'smartrecruiters', 'workable', 'recruitee',
        'taleo', 'icims', 'bamboohr', 'ashbyhq', 'breezyhr', 'jazzhr',
        'bullhorn', 'jobvite', 'teamtailor', 'successfactors', 'oracle_recruiting', 'phenom',
        'personio', 'comeet', 'jobylon', 'eightfold', 'adp_recruiting', 'ukg',
        'rippling', 'zoho_recruit', 'freshteam', 'pinpoint', 'jobscore', 'unknown'
    )),
    error_message TEXT,
    screenshot_path TEXT,
    confirmation_screenshot_path TEXT,
    automation_duration_ms INTEGER,
    user_approved INTEGER DEFAULT 0, -- Boolean
    submitted_at TEXT, -- ISO 8601 timestamp
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (job_hash) REFERENCES jobs(hash) ON DELETE CASCADE,
    FOREIGN KEY (application_id) REFERENCES applications(id) ON DELETE SET NULL
);

INSERT INTO application_attempts_new (
    id, job_hash, application_id, status, ats_platform, error_message, screenshot_path,
    confirmation_screenshot_path, automation_duration_ms, user_approved, submitted_at, created_at
)
SELECT
    id, job_hash, application_id, status, ats_platform, error_message, screenshot_path,
    confirmation_screenshot_path, automation_duration_ms, user_approved, submitted_at, created_at
FROM application_attempts;

DROP TABLE application_attempts;

ALTER TABLE application_attempts_new RENAME TO application_attempts;

CREATE INDEX idx_application_attempts_job_hash ON application_attempts(job_hash);
CREATE INDEX idx_application_attempts_status ON application_attempts(status);
CREATE INDEX idx_application_attempts_ats_platform ON application_attempts(ats_platform);
CREATE INDEX idx_attempts_job_hash_created ON application_attempts(job_hash, created_at DESC);
CREATE INDEX idx_attempts_status_approved ON application_attempts(status, user_approved, created_at ASC)
WHERE user_approved = 1;


UPDATE compatibility_metadata SET migration_version = 35 WHERE singleton = 1;

COMMIT;

PRAGMA foreign_keys = ON;
