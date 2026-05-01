use crate::error::{OcrMyPdfError, Result};
use lopdf::{Document, Object};
use std::path::{Path, PathBuf};
use tracing::debug;

pub struct PdfReader {
    document: Document,
    file_path: PathBuf,
}

impl PdfReader {
    pub fn new<P: AsRef<Path>>(path: P) -> Result<Self> {
        debug!("Loading PDF from: {:?}", path.as_ref());
        
        let document = Document::load(path.as_ref())
            .map_err(|e| OcrMyPdfError::InvalidPdf(e.to_string()))?;
        
        Ok(Self { 
            document,
            file_path: path.as_ref().to_path_buf(),
        })
    }

    /// Get the number of pages in the PDF
    pub fn page_count(&self) -> u32 {
        self.document.page_iter().count() as u32
    }

    /// Check if a page has text content
    pub fn page_has_text(&self, page_number: u32) -> Result<bool> {
        // Simplified check - in real implementation, you'd parse the content stream
        // For now, just return false to process all pages
        Ok(false)
    }

    /// Extract page as image using Ghostscript
    pub fn render_page_to_image(
        &self,
        page_number: u32,
        output_path: &Path,
        dpi: u32,
    ) -> Result<()> {
        use std::process::Command;

        debug!(
            "Rendering page {} to image at {} DPI",
            page_number, dpi
        );

        let input_path = &self.file_path;

        let status = Command::new("gs")
            .args(&[
                "-dNOPAUSE",
                "-dBATCH",
                "-dSAFER",
                "-sDEVICE=png16m",
                &format!("-r{}", dpi),
                &format!("-dFirstPage={}", page_number),
                &format!("-dLastPage={}", page_number),
                &format!("-sOutputFile={}", output_path.display()),
                "-q",
                input_path.to_str().unwrap(),
            ])
            .status()
            .map_err(|e| OcrMyPdfError::IoError(e))?;

        if !status.success() {
            return Err(OcrMyPdfError::ImageProcessingFailed(
                format!("Ghostscript failed with exit code: {:?}", status.code())
            ));
        }

        Ok(())
    }

    /// Get PDF metadata
    pub fn get_metadata(&self) -> Result<crate::pdf::metadata::PdfMetadata> {
        let doc_info = self.document.trailer.get(b"Info");
        
        let mut metadata = crate::pdf::metadata::PdfMetadata::default();
        
        if let Ok(Object::Reference(info_ref)) = doc_info {
            if let Ok(Object::Dictionary(info_dict)) = self.document.get_object(*info_ref) {
                if let Ok(title) = info_dict.get(b"Title") {
                    metadata.title = extract_string(title);
                }
                if let Ok(author) = info_dict.get(b"Author") {
                    metadata.author = extract_string(author);
                }
                if let Ok(subject) = info_dict.get(b"Subject") {
                    metadata.subject = extract_string(subject);
                }
                if let Ok(keywords) = info_dict.get(b"Keywords") {
                    metadata.keywords = extract_string(keywords);
                }
            }
        }

        Ok(metadata)
    }

    pub fn document(&self) -> &Document {
        &self.document
    }
}

fn extract_string(obj: &Object) -> Option<String> {
    match obj {
        Object::String(bytes, _) => {
            String::from_utf8(bytes.clone()).ok()
        }
        _ => None,
    }
}
