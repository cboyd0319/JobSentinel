-- Deletes retired LinkedIn session secrets, which nothing reads and no command can remove.

DELETE FROM secret_vault
WHERE key IN ('jobsentinel_linkedin_cookie', 'jobsentinel_linkedin_cookie_expiry');

UPDATE compatibility_metadata SET migration_version = 36 WHERE singleton = 1;
