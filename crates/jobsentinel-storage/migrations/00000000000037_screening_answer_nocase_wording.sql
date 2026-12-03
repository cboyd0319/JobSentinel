-- Makes saved screening-answer wording unique regardless of ASCII letter case.
-- Rows that differ only by case keep the most recently updated one (then the highest id).

UPDATE screening_answer_history
SET screening_answer_id = (
    SELECT keeper.id
    FROM screening_answers AS saved
    JOIN screening_answers AS keeper
        ON keeper.question_pattern = saved.question_pattern COLLATE NOCASE
    WHERE saved.id = screening_answer_history.screening_answer_id
    ORDER BY keeper.updated_at DESC, keeper.id DESC
    LIMIT 1
)
WHERE screening_answer_id IN (SELECT id FROM screening_answers);

DELETE FROM screening_answers
WHERE EXISTS (
    SELECT 1
    FROM screening_answers AS keeper
    WHERE keeper.question_pattern = screening_answers.question_pattern COLLATE NOCASE
      AND (
          keeper.updated_at > screening_answers.updated_at
          OR (keeper.updated_at = screening_answers.updated_at AND keeper.id > screening_answers.id)
      )
);

CREATE UNIQUE INDEX idx_screening_answers_question_pattern_nocase
    ON screening_answers(question_pattern COLLATE NOCASE);

UPDATE compatibility_metadata SET migration_version = 37 WHERE singleton = 1;
