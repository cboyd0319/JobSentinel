//! Exports structured resumes to browser-printable HTML and Word DOCX.

use crate::structured_resume::{StructuredResume, TemplateId};
use anyhow::{Context, Result};
use docx_rs::{AlignmentType, Docx, LineSpacing, PageMargin, Paragraph, Run};
use std::io::Cursor;

mod rendering;

use rendering::*;

/// Resume exporter service
pub struct ResumeExporter;

impl ResumeExporter {
    /// Export resume to HTML format for browser-based PDF generation
    ///
    /// Returns HTML string that can be opened in a browser and printed to PDF
    /// using the browser's native print functionality. This approach provides:
    /// - Better PDF quality than custom PDF libraries
    /// - No external dependencies
    /// - Professional typography and layout
    ///
    /// **Implementation**: Option A - HTML + browser print (RECOMMENDED)
    pub fn export_html(resume: &StructuredResume, template: TemplateId) -> String {
        crate::templates::TemplateRenderer::render_html(resume, template.rendering_id())
    }

    /// Export resume to DOCX format
    ///
    /// Returns DOCX bytes suitable for saving to file or sending to client.
    /// Uses application-readable formatting with Calibri font and standard structure.
    pub fn export_docx(resume: &StructuredResume, template: TemplateId) -> Result<Vec<u8>> {
        // Create new document
        let mut doc = Docx::new();

        // Configure document properties
        doc = doc.page_size(12240, 15840); // Letter size: 8.5" x 11" in twentieths of a point
        doc = doc.page_margin(
            PageMargin::new()
                .top(1440)
                .bottom(1440)
                .left(1440)
                .right(1440),
        ); // 1" margins

        // Add name (centered, 18pt, bold)
        doc = doc.add_paragraph(
            Paragraph::new()
                .add_run(Run::new().add_text(&resume.personal.name).size(36).bold()) // 36 half-points = 18pt
                .align(AlignmentType::Center),
        );

        // Add contact info (centered, 11pt)
        let contact_line = format_contact_line(&resume.personal);
        doc = doc.add_paragraph(
            Paragraph::new()
                .add_run(Run::new().add_text(&contact_line).size(22)) // 22 half-points = 11pt
                .align(AlignmentType::Center)
                .line_spacing(LineSpacing::new().after(240)), // 12pt spacing after
        );

        // Add professional summary if present
        if let Some(summary) = &resume.summary {
            doc = add_section_header(doc, "PROFESSIONAL SUMMARY");
            doc = doc.add_paragraph(
                Paragraph::new()
                    .add_run(Run::new().add_text(summary).size(22))
                    .line_spacing(LineSpacing::new().after(240)),
            );
        }

        // Add experience section
        if !resume.experience.is_empty() {
            doc = add_section_header(doc, "EXPERIENCE");
            for exp in &resume.experience {
                doc = add_experience_entry(doc, exp, template);
            }
        }

        // Add education section
        if !resume.education.is_empty() {
            doc = add_section_header(doc, "EDUCATION");
            for edu in &resume.education {
                doc = add_education_entry(doc, edu);
            }
        }

        // Add skills section
        if !resume.skills.is_empty() {
            doc = add_section_header(doc, "SKILLS");
            for skill_cat in &resume.skills {
                doc = add_skill_category(doc, skill_cat);
            }
        }

        // Add certifications if present
        if !resume.certifications.is_empty() {
            doc = add_section_header(doc, "CERTIFICATIONS");
            for cert in &resume.certifications {
                doc = add_certification_entry(doc, cert);
            }
        }

        // Add projects if present
        if !resume.projects.is_empty() {
            doc = add_section_header(doc, "PROJECTS");
            for project in &resume.projects {
                doc = add_project_entry(doc, project);
            }
        }

        // Build DOCX and return bytes
        let mut buffer = Cursor::new(Vec::new());
        doc.build()
            .pack(&mut buffer)
            .context("Failed to generate DOCX bytes")?;

        Ok(buffer.into_inner())
    }
}

#[cfg(test)]
mod tests;
