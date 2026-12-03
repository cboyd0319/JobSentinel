//! Proves job note storage, overwrite, clearing and special-character handling.

use super::*;

mod notes_tests {
    use super::*;

    #[tokio::test]
    async fn test_set_job_notes() {
        let db = crate::test_support::migrated_database().await;

        let job = create_test_job("notes_test", "Test Job", 0.9);
        let id = db.upsert_job(&job).await.unwrap();

        // Set notes
        db.set_job_notes(id, Some("Great company culture!"))
            .await
            .unwrap();

        // Verify notes were set
        let after = db.get_job_by_id(id).await.unwrap().unwrap();
        assert_eq!(after.notes.as_deref(), Some("Great company culture!"));
    }

    #[tokio::test]
    async fn test_set_job_notes_update() {
        let db = crate::test_support::migrated_database().await;

        let job = create_test_job("notes_update", "Test Job", 0.9);
        let id = db.upsert_job(&job).await.unwrap();

        // Set initial notes
        db.set_job_notes(id, Some("Original notes")).await.unwrap();

        // Update notes
        db.set_job_notes(id, Some("Updated notes")).await.unwrap();

        let after = db.get_job_by_id(id).await.unwrap().unwrap();
        assert_eq!(after.notes.as_deref(), Some("Updated notes"));
    }

    #[tokio::test]
    async fn test_set_job_notes_clear() {
        let db = crate::test_support::migrated_database().await;

        let job = create_test_job("notes_clear", "Test Job", 0.9);
        let id = db.upsert_job(&job).await.unwrap();

        // Set notes
        db.set_job_notes(id, Some("Some notes")).await.unwrap();

        // Clear notes by setting to None
        db.set_job_notes(id, None).await.unwrap();

        let after = db.get_job_by_id(id).await.unwrap().unwrap();
        assert!(after.notes.is_none());
    }

    #[tokio::test]
    async fn test_get_job_notes() {
        let db = crate::test_support::migrated_database().await;

        let job = create_test_job("get_notes", "Test Job", 0.9);
        let id = db.upsert_job(&job).await.unwrap();

        // Set notes
        db.set_job_notes(id, Some("Test notes")).await.unwrap();

        // Get notes using dedicated method
        let notes = db.get_job_notes(id).await.unwrap();
        assert_eq!(notes.as_deref(), Some("Test notes"));
    }

    #[tokio::test]
    async fn test_get_job_notes_none() {
        let db = crate::test_support::migrated_database().await;

        let job = create_test_job("no_notes", "Test Job", 0.9);
        let id = db.upsert_job(&job).await.unwrap();

        // Get notes (should be None)
        let notes = db.get_job_notes(id).await.unwrap();
        assert!(notes.is_none());
    }

    #[tokio::test]
    async fn test_get_job_notes_nonexistent() {
        let db = crate::test_support::migrated_database().await;

        // Get notes for non-existent job
        let notes = db.get_job_notes(999999).await.unwrap();
        assert!(notes.is_none());
    }

    #[tokio::test]
    async fn test_notes_with_special_characters() {
        let db = crate::test_support::migrated_database().await;

        let job = create_test_job("special_chars", "Test Job", 0.9);
        let id = db.upsert_job(&job).await.unwrap();

        let special_notes = "Notes with 'quotes', \"double quotes\", and émojis 🎉";
        db.set_job_notes(id, Some(special_notes)).await.unwrap();

        let notes = db.get_job_notes(id).await.unwrap();
        assert_eq!(notes.as_deref(), Some(special_notes));
    }

    #[tokio::test]
    async fn test_notes_with_long_text() {
        let db = crate::test_support::migrated_database().await;

        let job = create_test_job("long_notes", "Test Job", 0.9);
        let id = db.upsert_job(&job).await.unwrap();

        let long_notes = "x".repeat(10000);
        db.set_job_notes(id, Some(&long_notes)).await.unwrap();

        let notes = db.get_job_notes(id).await.unwrap();
        assert_eq!(notes.as_deref(), Some(long_notes.as_str()));
    }
}

mod notes_coverage {
    use super::*;

    #[tokio::test]
    async fn test_set_job_notes_overwrites_existing() {
        let db = crate::test_support::migrated_database().await;

        let job = create_test_job("notes_overwrite", "Test", 0.9);
        let id = db.upsert_job(&job).await.unwrap();

        // Set initial notes
        db.set_job_notes(id, Some("First notes")).await.unwrap();

        // Overwrite with new notes
        db.set_job_notes(id, Some("Second notes")).await.unwrap();

        let notes = db.get_job_notes(id).await.unwrap();
        assert_eq!(notes.as_deref(), Some("Second notes"));
    }

    #[tokio::test]
    async fn test_notes_with_newlines_and_tabs() {
        let db = crate::test_support::migrated_database().await;

        let job = create_test_job("notes_whitespace", "Test", 0.9);
        let id = db.upsert_job(&job).await.unwrap();

        let notes_with_whitespace = "Line 1\nLine 2\n\tIndented\r\nWindows line";
        db.set_job_notes(id, Some(notes_with_whitespace))
            .await
            .unwrap();

        let notes = db.get_job_notes(id).await.unwrap();
        assert_eq!(notes.as_deref(), Some(notes_with_whitespace));
    }
}
