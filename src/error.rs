use thiserror::Error;

#[derive(Error, Debug)]
pub enum OcrMyPdfError {
    #[error("Tesseract not found: {0}")]
    TesseractNotFound(String),

    #[error("Ghostscript not found: {0}")]
    GhostscriptNotFound(String),

    #[error("Invalid PDF file: {0}")]
    InvalidPdf(String),

    #[error("OCR failed on page {page_number}: {message}")]
    OcrFailed {
        page_number: u32,
        message: String,
    },

    #[error("Image processing failed: {0}")]
    ImageProcessingFailed(String),

    #[error("PDF generation failed: {0}")]
    PdfGenerationFailed(String),

    #[error("File I/O error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Temporary file error: {0}")]
    TempFileError(String),

    #[error("Unsupported feature: {0}")]
    UnsupportedFeature(String),

    #[error("Dependency version error: {0}")]
    DependencyVersion(String),

    #[error("Page {0} is encrypted or protected")]
    EncryptedPage(u32),
}

impl From<anyhow::Error> for OcrMyPdfError {
    fn from(err: anyhow::Error) -> Self {
        OcrMyPdfError::TempFileError(err.to_string())
    }
}

pub type Result<T> = std::result::Result<T, OcrMyPdfError>;
