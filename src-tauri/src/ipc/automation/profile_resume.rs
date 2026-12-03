//! Owns Application Assist resume selection, bounded private copies, opaque tokens, and cleanup.

use crate::application::automation::ApplicationProfileInput;
use crate::desktop;
use crate::ipc::local_file::{copy_bounded, open_regular_source};
use crate::ipc::resume_file_names::safe_resume_file_stem;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use tauri_plugin_dialog::DialogExt;
use uuid::Uuid;

const APPLICATION_RESUME_DIR: &str = "application-resumes";
const ALLOWED_APPLICATION_RESUME_EXTENSIONS: &[&str] = &["pdf", "docx", "doc"];
const MAX_APPLICATION_RESUME_FILE_BYTES: u64 = 10 * 1024 * 1024;

pub(super) fn resume_file_display_name(path: &str) -> Option<String> {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return None;
    }

    let name = trimmed
        .rsplit(['/', '\\'])
        .next()
        .map(str::trim)
        .filter(|name| !name.is_empty())?;

    if let Some((token_prefix, display_name)) = name.split_once("--") {
        if Uuid::parse_str(token_prefix).is_ok() && !display_name.trim().is_empty() {
            return Some(display_name.to_string());
        }
    }

    Some(name.to_string())
}

fn resume_reselect_error() -> String {
    "Choose the resume file again before using Application Assist.".to_string()
}

pub(super) fn application_resume_dir() -> PathBuf {
    desktop::get_data_dir().join(APPLICATION_RESUME_DIR)
}

fn allowed_application_resume_extension(path: &Path) -> Result<&'static str, String> {
    let extension = path
        .extension()
        .and_then(|value| value.to_str())
        .map(|value| value.to_ascii_lowercase())
        .ok_or_else(|| "Choose a PDF, DOCX, or DOC resume file.".to_string())?;

    ALLOWED_APPLICATION_RESUME_EXTENSIONS
        .iter()
        .copied()
        .find(|allowed| *allowed == extension)
        .ok_or_else(|| "Choose a PDF, DOCX, or DOC resume file.".to_string())
}

fn safe_resume_file_name(path: &Path, extension: &str) -> String {
    let safe_stem = safe_resume_file_stem(path, "resume");
    format!("{safe_stem}.{extension}")
}

fn validate_application_resume_token(token: &str) -> Result<&str, String> {
    let trimmed = token.trim();
    if trimmed.is_empty() || trimmed != token {
        return Err(resume_reselect_error());
    }

    if trimmed.contains(['/', '\\', ':']) || trimmed.contains("..") {
        return Err(resume_reselect_error());
    }

    let Some((uuid_part, display_name)) = trimmed.split_once("--") else {
        return Err(resume_reselect_error());
    };

    Uuid::parse_str(uuid_part).map_err(|_| resume_reselect_error())?;

    if display_name.is_empty()
        || display_name.len() > 120
        || display_name.starts_with('.')
        || display_name.ends_with('.')
    {
        return Err(resume_reselect_error());
    }

    allowed_application_resume_extension(Path::new(display_name))?;

    Ok(trimmed)
}

fn resolve_application_resume_path(managed_dir: &Path, token: &str) -> Result<PathBuf, String> {
    let token = validate_application_resume_token(token)?;
    Ok(managed_dir.join(token))
}

fn managed_application_resume_cleanup_path(
    stored_path: Option<&str>,
    managed_dir: &Path,
) -> Option<PathBuf> {
    let stored_path = stored_path.map(str::trim).filter(|path| !path.is_empty())?;
    let stored_path = PathBuf::from(stored_path);
    let file_name = stored_path.file_name()?.to_str()?;
    validate_application_resume_token(file_name).ok()?;

    let canonical_dir = managed_dir.canonicalize().ok()?;
    let canonical_parent = stored_path.parent()?.canonicalize().ok()?;
    if canonical_parent != canonical_dir {
        return None;
    }

    let metadata = std::fs::symlink_metadata(&stored_path).ok()?;
    if metadata.is_file() || metadata.file_type().is_symlink() {
        Some(stored_path)
    } else {
        None
    }
}

pub(super) fn delete_managed_application_resume_file(
    stored_path: Option<&str>,
    managed_dir: &Path,
) -> Result<(), String> {
    let Some(path) = managed_application_resume_cleanup_path(stored_path, managed_dir) else {
        return Ok(());
    };

    match std::fs::remove_file(&path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(_) => Err(
            "Profile was saved, but JobSentinel could not remove the old local resume copy."
                .to_string(),
        ),
    }
}

pub(super) fn prepare_application_profile_resume_input(
    mut input: ApplicationProfileInput,
    managed_dir: &Path,
) -> Result<ApplicationProfileInput, String> {
    if input.clear_resume_file.unwrap_or(false) {
        input.resume_file_path = None;
        input.resume_file_token = None;
        return Ok(input);
    }

    if input
        .resume_file_path
        .as_deref()
        .is_some_and(|path| !path.trim().is_empty())
    {
        return Err("Choose the resume file with Browse before saving.".to_string());
    }
    input.resume_file_path = None;

    if let Some(token) = input
        .resume_file_token
        .as_deref()
        .map(str::trim)
        .filter(|token| !token.is_empty())
    {
        let managed_path = resolve_application_resume_path(managed_dir, token)?;
        if !managed_path.is_file() {
            return Err(resume_reselect_error());
        }
        input.resume_file_path = Some(managed_path.to_string_lossy().to_string());
    }
    input.resume_file_token = None;

    Ok(input)
}

pub(super) fn trusted_application_resume_path(
    stored_path: Option<&str>,
    managed_dir: &Path,
) -> Result<Option<PathBuf>, String> {
    let Some(stored_path) = stored_path.map(str::trim).filter(|path| !path.is_empty()) else {
        return Ok(None);
    };

    let stored_path = PathBuf::from(stored_path);
    let file_name = stored_path
        .file_name()
        .and_then(|value| value.to_str())
        .ok_or_else(resume_reselect_error)?;
    let expected_path = resolve_application_resume_path(managed_dir, file_name)?;

    let canonical_dir = managed_dir
        .canonicalize()
        .map_err(|_| resume_reselect_error())?;
    let canonical_stored = stored_path
        .canonicalize()
        .map_err(|_| resume_reselect_error())?;
    let canonical_expected = expected_path
        .canonicalize()
        .map_err(|_| resume_reselect_error())?;

    if canonical_stored != canonical_expected || !canonical_stored.starts_with(canonical_dir) {
        return Err(resume_reselect_error());
    }

    Ok(Some(canonical_stored))
}

fn copy_selected_resume_to_managed_storage(
    source_path: &Path,
    managed_dir: &Path,
) -> Result<ApplicationResumeFileSelection, String> {
    let extension = allowed_application_resume_extension(source_path)?;
    let mut source = open_regular_source(source_path)
        .map_err(|_| "Choose a regular resume file, not a folder or link.".to_string())?;
    let display_name = safe_resume_file_name(source_path, extension);
    let token = format!("{}--{}", Uuid::new_v4(), display_name);
    desktop::ensure_private_dir(managed_dir)
        .map_err(|_| "Could not prepare local resume storage.".to_string())?;
    let destination = resolve_application_resume_path(managed_dir, &token)?;
    copy_bounded(
        &mut source,
        destination,
        MAX_APPLICATION_RESUME_FILE_BYTES,
        || true,
    )
    .map_err(|error| {
        if error.kind() == std::io::ErrorKind::FileTooLarge {
            "That resume file is too large for Application Assist. Choose a PDF, DOCX, or DOC file under 10 MB."
                .to_string()
        } else {
            "Could not copy the selected resume file.".to_string()
        }
    })?
    .keep();

    Ok(ApplicationResumeFileSelection {
        token,
        file_name: display_name,
    })
}

/// Backend-owned resume selection result. Renderer receives only display data
/// and an opaque app-owned token, never the user's source file path.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ApplicationResumeFileSelection {
    pub token: String,
    pub file_name: String,
}

pub(super) async fn select_application_resume_file(
    app: tauri::AppHandle,
) -> Result<Option<ApplicationResumeFileSelection>, String> {
    let Some(file_path) = app
        .dialog()
        .file()
        .add_filter("Resume", ALLOWED_APPLICATION_RESUME_EXTENSIONS)
        .blocking_pick_file()
    else {
        return Ok(None);
    };

    let source_path = file_path
        .into_path()
        .map_err(|_| "Could not read the selected resume file.".to_string())?;

    copy_selected_resume_to_managed_storage(&source_path, &application_resume_dir()).map(Some)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn application_resume_selection_copies_supported_file_under_limit() {
        let temp_dir = tempfile::tempdir().unwrap();
        let managed_dir = temp_dir.path().join("managed");
        let resume_path = temp_dir.path().join("resume.docx");
        std::fs::write(&resume_path, b"resume").unwrap();

        let selection =
            copy_selected_resume_to_managed_storage(&resume_path, &managed_dir).unwrap();

        assert_eq!(selection.file_name, "resume.docx");
        assert_eq!(
            std::fs::read(managed_dir.join(&selection.token)).unwrap(),
            b"resume"
        );
    }

    #[test]
    fn application_resume_selection_rejects_oversized_file_without_a_copy() {
        let temp_dir = tempfile::tempdir().unwrap();
        let managed_dir = temp_dir.path().join("managed");
        let resume_path = temp_dir.path().join("large-resume.pdf");
        let file = std::fs::File::create(&resume_path).unwrap();
        file.set_len(MAX_APPLICATION_RESUME_FILE_BYTES + 1).unwrap();
        drop(file);

        let err = copy_selected_resume_to_managed_storage(&resume_path, &managed_dir).unwrap_err();

        assert!(err.contains("too large"));
        assert!(err.contains("10 MB"));
        assert!(
            std::fs::read_dir(&managed_dir).map_or(true, |mut entries| entries.next().is_none())
        );
    }

    #[cfg(unix)]
    #[test]
    fn application_resume_selection_does_not_follow_a_final_symlink() {
        let temp_dir = tempfile::tempdir().unwrap();
        let managed_dir = temp_dir.path().join("managed");
        let target = temp_dir.path().join("private.txt");
        std::fs::write(&target, b"private").unwrap();
        let link = temp_dir.path().join("resume.pdf");
        std::os::unix::fs::symlink(&target, &link).unwrap();

        assert!(copy_selected_resume_to_managed_storage(&link, &managed_dir).is_err());
    }

    #[test]
    fn managed_application_resume_cleanup_deletes_only_managed_tokens() {
        let managed_dir = tempfile::tempdir().unwrap();
        let outside_dir = tempfile::tempdir().unwrap();
        let token = "7d9d16a1-2e5d-4b32-9eb2-bfbffb4ee871--selected-resume.pdf";
        let managed_resume = managed_dir.path().join(token);
        let outside_resume = outside_dir.path().join(token);
        std::fs::write(&managed_resume, b"managed").unwrap();
        std::fs::write(&outside_resume, b"outside").unwrap();

        delete_managed_application_resume_file(
            Some(outside_resume.to_string_lossy().as_ref()),
            managed_dir.path(),
        )
        .unwrap();
        assert!(outside_resume.exists());
        assert!(managed_resume.exists());

        delete_managed_application_resume_file(
            Some(managed_resume.to_string_lossy().as_ref()),
            managed_dir.path(),
        )
        .unwrap();
        assert!(!managed_resume.exists());
    }
}
