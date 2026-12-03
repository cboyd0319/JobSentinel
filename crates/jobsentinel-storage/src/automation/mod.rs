//! SQL-backed application-assistance repositories.

mod attempts;
mod profile;

pub use attempts::AutomationManager;
pub use profile::ProfileManager;
