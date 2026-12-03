-- no-transaction
-- Maps saved skill strengths to canonical keys, then rebuilds user_skills so only those keys or NULL are stored.

PRAGMA foreign_keys = OFF;

BEGIN;

UPDATE user_skills
SET proficiency_level = CASE lower(trim(proficiency_level))
    WHEN 'beginner' THEN 'beginner'
    WHEN 'learning' THEN 'beginner'
    WHEN 'intermediate' THEN 'intermediate'
    WHEN 'some practice' THEN 'intermediate'
    WHEN 'advanced' THEN 'advanced'
    WHEN 'regular use' THEN 'advanced'
    WHEN 'proficient' THEN 'advanced'
    WHEN 'expert' THEN 'expert'
    WHEN 'can train others' THEN 'expert'
    ELSE NULL
END
WHERE proficiency_level IS NOT NULL;

CREATE TABLE user_skills_new (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    resume_id INTEGER NOT NULL,
    skill_name TEXT NOT NULL,
    skill_category TEXT, -- 'programming_language', 'framework', 'tool', 'soft_skill'
    confidence_score REAL DEFAULT 1.0 CHECK(confidence_score >= 0.0 AND confidence_score <= 1.0),
    years_experience REAL,
    proficiency_level TEXT CHECK (
        proficiency_level IS NULL
        OR proficiency_level IN ('beginner', 'intermediate', 'advanced', 'expert')
    ),
    source TEXT DEFAULT 'resume' CHECK(source IN ('resume', 'user_input', 'inferred')),
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (resume_id) REFERENCES resumes(id) ON DELETE CASCADE,
    UNIQUE(resume_id, skill_name)
);

INSERT INTO user_skills_new (
    id, resume_id, skill_name, skill_category, confidence_score, years_experience,
    proficiency_level, source, created_at
)
SELECT
    id, resume_id, skill_name, skill_category, confidence_score, years_experience,
    proficiency_level, source, created_at
FROM user_skills;

-- Keep the AUTOINCREMENT high-water mark so deleted skill ids are never reused.
DELETE FROM sqlite_sequence WHERE name = 'user_skills_new';
INSERT INTO sqlite_sequence (name, seq)
SELECT 'user_skills_new', seq FROM sqlite_sequence WHERE name = 'user_skills';

DROP TABLE user_skills;

ALTER TABLE user_skills_new RENAME TO user_skills;

CREATE INDEX idx_user_skills_resume_id ON user_skills(resume_id);
CREATE INDEX idx_user_skills_skill_name ON user_skills(skill_name);

UPDATE compatibility_metadata SET migration_version = 38 WHERE singleton = 1;

COMMIT;

PRAGMA foreign_keys = ON;
