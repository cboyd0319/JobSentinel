//! Reads PDF text in a limited child run of the app, so a hostile PDF can only fail its own import.
#![cfg_attr(windows, allow(unsafe_code))]

use anyhow::{bail, Context, Result};
use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use super::MAX_RESUME_FILE_BYTES;

/// Hidden first argument that makes the app binary read one PDF from stdin, write its text, and exit.
pub const PDF_TEXT_CHILD_ARG: &str = "--jobsentinel-pdf-text";
pub(super) const CHILD_TIMEOUT: Duration = Duration::from_secs(30);
const CHILD_CPU_SECONDS: u64 = 30;
const CHILD_MEMORY_BYTES: u64 = 512 * 1024 * 1024;
const MAX_PDF_TEXT_BYTES: u64 = 8 * 1024 * 1024;

pub(super) fn extract_pdf_text(pdf: Vec<u8>) -> Result<String> {
    let app = std::env::current_exe().context("Failed to locate JobSentinel to read the PDF")?;
    let mut command = Command::new(app);
    command.arg(PDF_TEXT_CHILD_ARG);
    run_child(command, pdf, CHILD_TIMEOUT)
}

pub(super) fn run_child(mut command: Command, pdf: Vec<u8>, timeout: Duration) -> Result<String> {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .context("Failed to start reading the PDF")?;
    let (Some(mut stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
        bail!("Failed to start reading the PDF");
    };
    // A child that stops reading early closes the pipe, which ends this write with an error.
    std::thread::spawn(move || stdin.write_all(&pdf));
    let reader = std::thread::spawn(move || {
        let mut text = Vec::new();
        let mut limited = stdout.take(MAX_PDF_TEXT_BYTES + 1);
        limited.read_to_end(&mut text)?;
        // Drain the rest so an oversized result ends as too large, not as a timeout.
        std::io::copy(&mut limited.into_inner(), &mut std::io::sink())?;
        Ok::<_, std::io::Error>(text)
    });
    let deadline = Instant::now() + timeout;
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            bail!("Reading the PDF took too long");
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    let text = reader
        .join()
        .map_err(|_| anyhow::anyhow!("Failed to read the PDF text"))??;
    if !status.success() {
        bail!("Failed to extract text from PDF");
    }
    if text.len() as u64 > MAX_PDF_TEXT_BYTES {
        bail!("PDF text is too large for a resume");
    }
    String::from_utf8(text).context("PDF text was not valid UTF-8")
}

/// Serve one PDF text extraction for the parent app and return the process exit code.
pub fn serve_pdf_text_child() -> i32 {
    if !limit_child() {
        return 2;
    }
    let mut pdf = Vec::new();
    if std::io::stdin()
        .take(MAX_RESUME_FILE_BYTES)
        .read_to_end(&mut pdf)
        .is_err()
    {
        return 1;
    }
    match pdf_extract::extract_text_from_mem(&pdf) {
        Ok(text) if std::io::stdout().write_all(text.as_bytes()).is_ok() => 0,
        _ => 1,
    }
}

#[cfg(unix)]
fn limit_child() -> bool {
    use rustix::process::{setrlimit, Resource, Rlimit};
    let cap = |limit| Rlimit {
        current: Some(limit),
        maximum: Some(limit),
    };
    // CPU time also ends a child the app left behind; macOS does not enforce a data limit.
    #[cfg(target_os = "linux")]
    let linux = setrlimit(Resource::Data, cap(CHILD_MEMORY_BYTES)).is_ok()
        && rustix::process::set_parent_process_death_signal(Some(rustix::process::Signal::KILL))
            .is_ok();
    #[cfg(not(target_os = "linux"))]
    let linux = true;
    linux && setrlimit(Resource::Cpu, cap(CHILD_CPU_SECONDS)).is_ok()
}

#[cfg(windows)]
fn limit_child() -> bool {
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
        SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JOB_OBJECT_LIMIT_PROCESS_MEMORY, JOB_OBJECT_LIMIT_PROCESS_TIME,
    };
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    // SAFETY: every pointer is null or points to a live, initialized local; the job handle
    // stays open for the life of this process so its limits stay in force.
    unsafe {
        let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
        if job.is_null() {
            return false;
        }
        let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
        limits.BasicLimitInformation.LimitFlags =
            JOB_OBJECT_LIMIT_PROCESS_MEMORY | JOB_OBJECT_LIMIT_PROCESS_TIME;
        // User time is counted in 100-nanosecond units.
        limits.BasicLimitInformation.PerProcessUserTimeLimit =
            (CHILD_CPU_SECONDS * 10_000_000) as i64;
        limits.ProcessMemoryLimit = CHILD_MEMORY_BYTES as usize;
        SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            std::ptr::from_ref(&limits).cast(),
            std::mem::size_of_val(&limits) as u32,
        ) != 0
            && AssignProcessToJobObject(job, GetCurrentProcess()) != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pdf_extract::{dictionary, Document, Object, Stream};

    const CHILD_ENV: &str = "JOBSENTINEL_TEST_PDF_TEXT_CHILD";

    /// Runs as the child when the tests below start this test binary again.
    #[test]
    fn pdf_text_child_entry() {
        match std::env::var(CHILD_ENV).as_deref() {
            Ok("serve") => std::process::exit(serve_pdf_text_child()),
            Ok("allocate") if limit_child() => {
                std::hint::black_box(vec![1_u8; 768 * 1024 * 1024]);
                std::process::exit(0);
            }
            Ok(_) => std::process::exit(2),
            Err(_) => {}
        }
    }

    fn child(mode: &str) -> Result<Command> {
        let mut command = Command::new(std::env::current_exe()?);
        command
            .args(["--exact", "parser::pdf_text::tests::pdf_text_child_entry"])
            .args(["--nocapture", "--quiet"])
            .env(CHILD_ENV, mode);
        Ok(command)
    }

    /// One page whose content draws the form `X0`; the form draws itself when `cyclic`.
    fn pdf(page_content: &[u8], cyclic: bool) -> Result<Vec<u8>> {
        let mut doc = Document::with_version("1.5");
        let tree_id = doc.new_object_id();
        let form_id = doc.new_object_id();
        let font_id = doc.add_object(dictionary! {
            "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica",
        });
        let form_content = if cyclic {
            b"/X0 Do".to_vec()
        } else {
            Vec::new()
        };
        let form = Stream::new(
            dictionary! {
                "Type" => "XObject", "Subtype" => "Form",
                "BBox" => vec![0.into(), 0.into(), 10.into(), 10.into()],
                "Resources" => dictionary! { "XObject" => dictionary! { "X0" => form_id } },
            },
            form_content,
        );
        doc.objects.insert(form_id, Object::Stream(form));
        let content_id = doc.add_object(Stream::new(dictionary! {}, page_content.to_vec()));
        let page_id = doc.add_object(dictionary! {
            "Type" => "Page", "Parent" => tree_id, "Contents" => content_id,
            "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
            "Resources" => dictionary! {
                "Font" => dictionary! { "F1" => font_id },
                "XObject" => dictionary! { "X0" => form_id },
            },
        });
        doc.objects.insert(
            tree_id,
            Object::Dictionary(dictionary! {
                "Type" => "Pages", "Kids" => vec![page_id.into()], "Count" => 1,
            }),
        );
        let catalog_id = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => tree_id });
        doc.trailer.set("Root", catalog_id);
        let mut bytes = Vec::new();
        doc.save_to(&mut bytes)?;
        Ok(bytes)
    }

    #[test]
    fn reads_resume_text_in_the_child() -> Result<()> {
        let resume = pdf(b"BT /F1 24 Tf 72 700 Td (Staff accountant) Tj ET", false)?;
        let text = run_child(child("serve")?, resume, CHILD_TIMEOUT)?;
        assert!(text.contains("Staff accountant"), "{text}");
        Ok(())
    }

    #[test]
    fn self_referencing_form_fails_only_its_own_import() -> Result<()> {
        let hostile = pdf(b"/X0 Do", true)?;
        assert!(run_child(child("serve")?, hostile, CHILD_TIMEOUT).is_err());
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn stops_a_child_that_runs_too_long() {
        let started = Instant::now();
        let mut command = Command::new("sleep");
        command.arg("10");
        let error = run_child(command, Vec::new(), Duration::from_millis(200));
        assert!(error.is_err_and(|error| error.to_string().contains("too long")));
        assert!(started.elapsed() < Duration::from_secs(5));
    }

    #[cfg(unix)]
    #[test]
    fn rejects_oversized_text() {
        let mut command = Command::new("sh");
        command.args(["-c", "head -c 9000000 /dev/zero"]);
        let error = run_child(command, Vec::new(), CHILD_TIMEOUT);
        assert!(error.is_err_and(|error| error.to_string().contains("too large")));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn child_memory_is_capped() -> Result<()> {
        let status = child("allocate")?.stdout(Stdio::null()).status()?;
        assert!(!status.success());
        Ok(())
    }
}
