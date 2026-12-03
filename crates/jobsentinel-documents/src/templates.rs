//! Lists the five readable resume templates; each renders single-column HTML with
//! standard fonts, no tables or graphics, and a proper heading hierarchy.

use serde::{Deserialize, Serialize};

pub(crate) use crate::structured_resume::TemplateId;

mod styles;

mod renderer;
pub use renderer::TemplateRenderer;

/// Template metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Template {
    pub id: TemplateId,
    pub name: &'static str,
    pub description: &'static str,
}

#[cfg(test)]
#[path = "templates_tests.rs"]
mod tests;
