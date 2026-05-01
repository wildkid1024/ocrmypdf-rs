use clap::{Parser, ValueEnum};
use std::path::PathBuf;

#[derive(Debug, Clone, ValueEnum)]
pub enum OutputType {
    #[value(name = "pdf")]
    Pdf,
    #[value(name = "pdfa")]
    PdfA,
    #[value(name = "pdfa-1")]
    PdfA1,
    #[value(name = "pdfa-2")]
    PdfA2,
    #[value(name = "pdfa-3")]
    PdfA3,
    #[value(name = "docx")]
    Docx,
}

#[derive(Debug, Parser)]
#[command(name = "ocrmypdf")]
#[command(author, version, about, long_about = None)]
pub struct CliArgs {
    /// Input PDF file or image
    #[arg(value_name = "INPUT_FILE")]
    pub input: PathBuf,

    /// Output PDF file
    #[arg(value_name = "OUTPUT_FILE")]
    pub output: PathBuf,

    /// Language(s) for OCR (e.g., eng, fra, chi_sim, eng+fra)
    #[arg(short, long, default_value = "eng")]
    pub language: String,

    /// Output type
    #[arg(long, value_enum, default_value_t = OutputType::PdfA)]
    pub output_type: OutputType,

    /// Number of parallel jobs (0 = auto-detect CPU cores)
    #[arg(short, long, default_value_t = 0)]
    pub jobs: usize,

    /// Deskew pages before OCR
    #[arg(long)]
    pub deskew: bool,

    /// Rotate pages to correct orientation
    #[arg(long)]
    pub rotate_pages: bool,

    /// Clean images before OCR (remove noise)
    #[arg(long)]
    pub clean: bool,

    /// Optimize images in output PDF
    #[arg(long)]
    pub optimize: bool,

    /// Set PDF title metadata
    #[arg(long)]
    pub title: Option<String>,

    /// Set PDF author metadata
    #[arg(long)]
    pub author: Option<String>,

    /// Set PDF subject metadata
    #[arg(long)]
    pub subject: Option<String>,

    /// Set PDF keywords metadata
    #[arg(long)]
    pub keywords: Option<String>,

    /// DPI for rendering pages (higher = better quality but slower)
    #[arg(long, default_value_t = 300)]
    pub dpi: u32,

    /// Skip pages that already have text
    #[arg(long)]
    pub skip_text: bool,

    /// Force OCR on all pages
    #[arg(long)]
    pub force_ocr: bool,

    /// Verbose output
    #[arg(short, long, action = clap::ArgAction::Count)]
    pub verbose: u8,

    /// Quiet mode (suppress output)
    #[arg(short, long)]
    pub quiet: bool,
}
