//! Starts the JobSentinel desktop app, or serves one isolated PDF text extraction when asked.

extern crate self as jobsentinel;

use jobsentinel_application as application;

mod bootstrap;
mod desktop;
mod ipc;
mod policy;

/// Start the JobSentinel desktop application.
pub fn run() {
    if std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == application::resume::PDF_TEXT_CHILD_ARG)
    {
        std::process::exit(application::resume::serve_pdf_text_child());
    }
    #[cfg(feature = "embedded-ml")]
    {
        std::env::set_var("HF_HUB_DISABLE_IMPLICIT_TOKEN", "1");
        std::env::set_var(
            "HF_XET_CACHE",
            desktop::get_data_dir().join("ml_models").join(".xet"),
        );
    }
    bootstrap::run();
}
