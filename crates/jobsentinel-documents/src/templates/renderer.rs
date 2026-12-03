//! Lists resume layouts and renders user-authored content without translating claims.

use super::{styles, Template, TemplateId};
use crate::structured_resume::StructuredResume;
use jobsentinel_security::encode_html_text as escape_html;

mod variants;

/// Template renderer
pub struct TemplateRenderer;

impl TemplateRenderer {
    /// List all available templates
    pub fn list_templates() -> Vec<Template> {
        vec![
            Template {
                id: TemplateId::Classic,
                name: "Classic Professional",
                description:
                    "Traditional chronological format with clear sections. Works with most upload forms.",
            },
            Template {
                id: TemplateId::Modern,
                name: "Modern Minimal",
                description: "Clean, contemporary design with subtle styling and readable structure.",
            },
            Template {
                id: TemplateId::Technical,
                name: "Skills-First",
                description: "Highlights relevant skills and projects when skills matter most.",
            },
            Template {
                id: TemplateId::Executive,
                name: "Executive Summary",
                description:
                    "Highlights leadership and impact metrics. Ideal for senior positions.",
            },
            Template {
                id: TemplateId::Military,
                name: "Military Transition",
                description:
                    "Formats user-reviewed service experience for civilian applications.",
            },
        ]
    }

    /// Render resume data to HTML using specified template
    pub fn render_html(resume: &StructuredResume, template: TemplateId) -> String {
        match template {
            TemplateId::Classic | TemplateId::Professional => Self::render_classic(resume),
            TemplateId::Modern => Self::render_modern(resume),
            TemplateId::Technical => Self::render_technical(resume),
            TemplateId::Executive | TemplateId::Traditional => Self::render_executive(resume),
            TemplateId::Military => Self::render_military(resume),
        }
    }

    fn append_certifications(html: &mut String, resume: &StructuredResume) {
        if resume.certifications.is_empty() {
            return;
        }

        html.push_str("<h2>CERTIFICATIONS</h2>\n");
        for cert in &resume.certifications {
            html.push_str("<div class=\"certification-item\">\n");
            html.push_str(&format!("<h3>{}</h3>\n", escape_html(&cert.name)));

            let mut details = Vec::new();
            if !cert.issuer.is_empty() {
                details.push(cert.issuer.clone());
            }
            if let Some(date) = &cert.date_obtained {
                details.push(date.clone());
            }
            if let Some(expiry) = &cert.expiration_date {
                details.push(format!("Expires {}", expiry));
            }
            if !details.is_empty() {
                html.push_str(&format!(
                    "<div class=\"details\">{}</div>\n",
                    escape_html(&details.join(" | "))
                ));
            }

            html.push_str("</div>\n\n");
        }
    }

    fn append_projects(html: &mut String, resume: &StructuredResume) {
        if resume.projects.is_empty() {
            return;
        }

        html.push_str("<h2>PROJECTS</h2>\n");
        for project in &resume.projects {
            html.push_str("<div class=\"project-item\">\n");
            html.push_str(&format!("<h3>{}</h3>\n", escape_html(&project.name)));
            if !project.description.is_empty() {
                html.push_str(&format!("<p>{}</p>\n", escape_html(&project.description)));
            }
            if !project.technologies.is_empty() {
                html.push_str(&format!(
                    "<div class=\"project-meta\"><strong>Technologies:</strong> {}</div>\n",
                    escape_html(&project.technologies.join(", "))
                ));
            }
            if let Some(url) = &project.url {
                html.push_str(&format!(
                    "<div class=\"project-url\">{}</div>\n",
                    escape_html(url)
                ));
            }
            html.push_str("</div>\n\n");
        }
    }

    // HTML document structure
    fn html_header(title: &str, styles: impl AsRef<str>) -> String {
        format!(
            r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>{}</title>
<style>
{}
{}
</style>
</head>
<body>
"#,
            escape_html(title),
            styles.as_ref(),
            styles::print()
        )
    }
}
