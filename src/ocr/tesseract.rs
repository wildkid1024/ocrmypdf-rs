use crate::error::{OcrMyPdfError, Result};
use std::path::Path;
use std::process::Command;
use tracing::debug;

pub struct TesseractEngine {
    languages: String,
    dpi: u32,
}

impl TesseractEngine {
    pub fn new(languages: &str, dpi: u32) -> Result<Self> {
        // Check if tesseract is available
        if !which::which("tesseract").is_ok() {
            return Err(OcrMyPdfError::TesseractNotFound(
                "tesseract command not found in PATH".to_string()
            ));
        }

        // Check version
        let version = Self::get_version()?;
        debug!("Using Tesseract version: {}", version);

        Ok(Self {
            languages: languages.to_string(),
            dpi,
        })
    }

    /// Perform OCR on an image file
    pub fn recognize_image<P: AsRef<Path>>(
        &self,
        image_path: P,
        output_base: &str,
    ) -> Result<String> {
        debug!(
            "Running OCR on: {:?} with languages: {}",
            image_path.as_ref(),
            self.languages
        );

        let output_path = format!("{}.txt", output_base);

        let status = Command::new("tesseract")
            .arg(image_path.as_ref())
            .arg(output_base)
            .arg("-l")
            .arg(&self.languages)
            .arg("--psm")
            .arg("6") // Assume uniform block of text
            .arg("--dpi")
            .arg(self.dpi.to_string())
            .output()
            .map_err(|e| OcrMyPdfError::IoError(e))?;

        if !status.status.success() {
            let stderr = String::from_utf8_lossy(&status.stderr);
            return Err(OcrMyPdfError::OcrFailed {
                page_number: 0,
                message: format!("Tesseract failed: {}", stderr),
            });
        }

        // Read the output file
        let ocr_text = std::fs::read_to_string(&output_path)
            .map_err(|e| OcrMyPdfError::IoError(e))?;

        // Clean up temporary files
        let _ = std::fs::remove_file(&output_path);
        let hocr_path = format!("{}.hocr", output_base);
        let _ = std::fs::remove_file(&hocr_path);

        Ok(ocr_text)
    }

    /// Perform OCR and get HOCR output for better text positioning
    pub fn recognize_image_hocr<P: AsRef<Path>>(
        &self,
        image_path: P,
        output_base: &str,
    ) -> Result<String> {
        debug!(
            "Running OCR with HOCR output on: {:?}",
            image_path.as_ref()
        );

        let output_path = format!("{}.hocr", output_base);

        let status = Command::new("tesseract")
            .arg(image_path.as_ref())
            .arg(output_base)
            .arg("-l")
            .arg(&self.languages)
            .arg("hocr")
            .arg("--psm")
            .arg("6")
            .arg("--dpi")
            .arg(self.dpi.to_string())
            .output()
            .map_err(|e| OcrMyPdfError::IoError(e))?;

        if !status.status.success() {
            let stderr = String::from_utf8_lossy(&status.stderr);
            return Err(OcrMyPdfError::OcrFailed {
                page_number: 0,
                message: format!("Tesseract failed: {}", stderr),
            });
        }

        // Read the HOCR output
        let hocr_text = std::fs::read_to_string(&output_path)
            .map_err(|e| OcrMyPdfError::IoError(e))?;

        // Clean up
        let _ = std::fs::remove_file(&output_path);

        Ok(hocr_text)
    }

    /// Get Tesseract version
    fn get_version() -> Result<String> {
        let output = Command::new("tesseract")
            .arg("--version")
            .output()
            .map_err(|e| OcrMyPdfError::TesseractNotFound(e.to_string()))?;

        let version_str = String::from_utf8_lossy(&output.stdout);
        
        // Extract version number from first line
        version_str
            .lines()
            .next()
            .map(|s| s.to_string())
            .ok_or_else(|| OcrMyPdfError::DependencyVersion(
                "Could not parse Tesseract version".to_string()
            ))
    }

    /// Check if language pack is available
    pub fn check_language(&self, lang: &str) -> Result<bool> {
        let tessdata_dir = std::env::var("TESSDATA_PREFIX")
            .unwrap_or_else(|_| "/usr/share/tesseract-ocr/4.00/tessdata".to_string());

        let lang_file = Path::new(&tessdata_dir)
            .join(format!("{}.traineddata", lang));

        Ok(lang_file.exists())
    }
}
