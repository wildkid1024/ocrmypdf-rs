use crate::cli::CliArgs;
use crate::docx::DocxWriter;
use crate::error::{OcrMyPdfError, Result};
use crate::image_processor::ImageProcessor;
use crate::ocr::TesseractEngine;
use crate::pdf::{PdfReader, PdfWriter};
use crate::utils;
use image::GenericImageView;
use indicatif::{ProgressBar, ProgressStyle};
use rayon::prelude::*;
use std::path::PathBuf;
use tempfile::TempDir;
use tracing::{debug, info, warn};

pub struct PdfProcessor {
    args: CliArgs,
    temp_dir: TempDir,
}

impl PdfProcessor {
    pub fn new(args: CliArgs) -> Result<Self> {
        let temp_dir = utils::create_temp_dir()?;
        
        Ok(Self { args, temp_dir })
    }

    /// Main processing entry point
    pub async fn process(&mut self) -> Result<()> {
        info!("Starting PDF processing");

        // Validate inputs
        self.validate_inputs()?;

        // Determine number of jobs
        let num_jobs = if self.args.jobs == 0 {
            utils::num_cpus()
        } else {
            self.args.jobs
        };
        info!("Using {} parallel jobs", num_jobs);

        // Handle image input (convert to single-page PDF)
        if utils::is_image_file(&self.args.input) {
            return self.process_image_input().await;
        }

        // Process PDF
        self.process_pdf().await
    }

    fn validate_inputs(&self) -> Result<()> {
        if !self.args.input.exists() {
            return Err(OcrMyPdfError::InvalidPdf(
                format!("Input file does not exist: {:?}", self.args.input)
            ));
        }

        // Check if output directory exists
        if let Some(parent) = self.args.output.parent() {
            if !parent.exists() {
                return Err(OcrMyPdfError::InvalidPdf(
                    format!("Output directory does not exist: {:?}", parent)
                ));
            }
        }

        Ok(())
    }

    async fn process_image_input(&self) -> Result<()> {
        info!("Processing image input: {:?}", self.args.input);

        // Convert image to PDF first
        // TODO: Implement image to PDF conversion
        warn!("Image to PDF conversion not yet implemented");
        
        Err(OcrMyPdfError::UnsupportedFeature(
            "Image input not yet fully supported".to_string()
        ))
    }

    async fn process_pdf(&self) -> Result<()> {
        info!("Processing PDF file");

        // Load PDF
        let reader = PdfReader::new(&self.args.input)?;
        let page_count = reader.page_count();
        info!("PDF has {} pages", page_count);

        // Get metadata
        let metadata = reader.get_metadata()?;

        // Initialize OCR engine
        let ocr_engine = TesseractEngine::new(&self.args.language, self.args.dpi)?;

        // Initialize image processor
        let image_proc = ImageProcessor::new();

        // Create progress bar
        let pb = ProgressBar::new(page_count as u64);
        pb.set_style(ProgressStyle::default_bar()
            .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} ({eta})")
            .unwrap()
            .progress_chars("#>-"));

        // Process pages in parallel
        let pages_data: Vec<_> = (1..=page_count)
            .collect::<Vec<_>>()
            .par_iter()
            .map(|&page_num| {
                self.process_single_page(
                    page_num,
                    &reader,
                    &ocr_engine,
                    &image_proc,
                )
            })
            .collect();

        // Collect results
        let mut processed_pages = Vec::new();
        for result in pages_data {
            match result {
                Ok(page_data) => processed_pages.push(page_data),
                Err(e) => {
                    pb.finish_with_message("Error occurred");
                    return Err(e);
                }
            }
        }

        pb.finish_with_message("Processing complete");

        // Check output type and create appropriate writer
        match self.args.output_type {
            crate::cli::OutputType::Docx => {
                info!("Creating output DOCX");
                self.create_docx_output(processed_pages)?;
            }
            _ => {
                info!("Creating output PDF");
                self.create_pdf_output(processed_pages, metadata)?;
            }
        }

        info!("Output saved to: {:?}", self.args.output);

        Ok(())
    }

    fn process_single_page(
        &self,
        page_number: u32,
        reader: &PdfReader,
        ocr_engine: &TesseractEngine,
        image_proc: &ImageProcessor,
    ) -> Result<PageData> {
        debug!("Processing page {}", page_number);

        // Skip pages with text if requested
        if self.args.skip_text && !self.args.force_ocr {
            if reader.page_has_text(page_number)? {
                debug!("Skipping page {} (already has text)", page_number);
                return Ok(PageData {
                    page_number,
                    ocr_text: String::new(),
                    image_width: 0,
                    image_height: 0,
                });
            }
        }

        // Render page to image
        let image_path = utils::temp_file_path(self.temp_dir.path(), "png");
        reader.render_page_to_image(page_number, &image_path, self.args.dpi)?;

        // Load and process image
        let mut img = image_proc.load_image(&image_path)?;

        // Deskew if requested
        if self.args.deskew {
            img = image_proc.deskew(&img)?;
        }

        // Clean if requested
        if self.args.clean {
            img = image_proc.clean_image(&img)?;
        }

        // Get dimensions
        let (width, height) = img.dimensions();

        // Save processed image
        let processed_image_path = utils::temp_file_path(self.temp_dir.path(), "png");
        image_proc.save_image(&img, &processed_image_path)?;

        // Run OCR
        let output_base = utils::temp_file_path(self.temp_dir.path(), "ocr")
            .to_string_lossy()
            .to_string();
        
        let ocr_text = ocr_engine.recognize_image(&processed_image_path, &output_base)?;

        debug!("Page {} OCR complete ({} chars)", page_number, ocr_text.len());

        Ok(PageData {
            page_number,
            ocr_text,
            image_width: width,
            image_height: height,
        })
    }

    /// Create PDF output
    fn create_pdf_output(
        &self,
        processed_pages: Vec<PageData>,
        metadata: crate::pdf::metadata::PdfMetadata,
    ) -> Result<()> {
        let mut writer = PdfWriter::new(&self.args.input)?;

        // Add OCR text layers
        for page_data in processed_pages {
            writer.add_text_layer(
                page_data.page_number,
                &page_data.ocr_text,
                page_data.image_width,
                page_data.image_height,
            )?;
        }

        // Update metadata if provided
        let mut final_metadata = metadata;
        if let Some(title) = &self.args.title {
            final_metadata.title = Some(title.clone());
        }
        if let Some(author) = &self.args.author {
            final_metadata.author = Some(author.clone());
        }
        if let Some(subject) = &self.args.subject {
            final_metadata.subject = Some(subject.clone());
        }
        if let Some(keywords) = &self.args.keywords {
            final_metadata.keywords = Some(keywords.clone());
        }
        writer.update_metadata(&final_metadata)?;

        // Convert to PDF/A if requested
        if matches!(
            self.args.output_type,
            crate::cli::OutputType::PdfA
                | crate::cli::OutputType::PdfA1
                | crate::cli::OutputType::PdfA2
                | crate::cli::OutputType::PdfA3
        ) {
            writer.convert_to_pdfa("2")?;
        }

        // Save output
        writer.save(&self.args.output)?;

        Ok(())
    }

    /// Create DOCX output
    fn create_docx_output(&self, processed_pages: Vec<PageData>) -> Result<()> {
        let mut writer = DocxWriter::new();

        // Set document properties
        writer.set_properties(
            self.args.title.as_deref(),
            self.args.author.as_deref(),
        )?;

        // Add pages with OCR text
        for page_data in processed_pages {
            writer.add_page(
                page_data.page_number,
                &page_data.ocr_text,
            )?;
        }

        // Save output
        writer.save(&self.args.output)?;

        Ok(())
    }
}

struct PageData {
    page_number: u32,
    ocr_text: String,
    image_width: u32,
    image_height: u32,
}
