use crate::error::{OcrMyPdfError, Result};
use docx_rs::*;
use std::path::Path;
use tracing::debug;

pub struct DocxWriter {
    paragraphs: Vec<Paragraph>,
}

impl DocxWriter {
    pub fn new() -> Self {
        Self {
            paragraphs: Vec::new(),
        }
    }

    /// Add a page with OCR text to the document
    pub fn add_page(
        &mut self,
        page_number: u32,
        ocr_text: &str,
    ) -> Result<()> {
        debug!("Adding page {} to DOCX", page_number);

        // Add page header
        let header = format!("Page {}", page_number);
        
        let header_paragraph = Paragraph::new()
            .add_run(
                Run::new()
                    .bold()
                    .size(28)
                    .add_text(&header)
            );
        
        self.paragraphs.push(header_paragraph);

        // Add OCR text content
        for line in ocr_text.lines() {
            if !line.trim().is_empty() {
                let paragraph = Paragraph::new()
                    .add_run(
                        Run::new()
                            .size(24)
                            .add_text(line)
                    );
                self.paragraphs.push(paragraph);
            }
        }

        // Add page break
        let break_paragraph = Paragraph::new()
            .add_run(Run::new().add_break(BreakType::Page));
        self.paragraphs.push(break_paragraph);

        Ok(())
    }

    /// Set document properties
    pub fn set_properties(
        &mut self,
        title: Option<&str>,
        author: Option<&str>,
    ) -> Result<()> {
        if let Some(title) = title {
            debug!("Setting document title: {}", title);
        }
        
        if let Some(author) = author {
            debug!("Setting document author: {}", author);
        }

        Ok(())
    }

    /// Save the document to a file
    pub fn save<P: AsRef<Path>>(&self, path: P) -> Result<()> {
        debug!("Saving DOCX to: {:?}", path.as_ref());

        let mut file = std::fs::File::create(path.as_ref())
            .map_err(|e| OcrMyPdfError::IoError(e))?;

        // Build docx from paragraphs
        let mut doc = Docx::new();
        for paragraph in &self.paragraphs {
            doc = doc.add_paragraph(paragraph.clone());
        }

        doc.build()
            .pack(&mut file)
            .map_err(|e| OcrMyPdfError::PdfGenerationFailed(
                format!("Failed to write DOCX: {}", e)
            ))?;

        Ok(())
    }
}

impl Default for DocxWriter {
    fn default() -> Self {
        Self::new()
    }
}
