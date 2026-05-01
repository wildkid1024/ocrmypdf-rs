use anyhow::Result;
use clap::Parser;
use tracing::info;
use tracing_subscriber;

mod cli;
mod processor;
mod pdf;
mod ocr;
mod image_processor;
mod error;
mod utils;
mod docx;

use cli::CliArgs;
use processor::PdfProcessor;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive(tracing::Level::INFO.into()),
        )
        .init();

    // Parse command line arguments
    let args = CliArgs::parse();

    info!("Starting OCRmyPDF with input: {:?}", args.input);
    info!("Output file: {:?}", args.output);

    // Create processor and run
    let mut processor = PdfProcessor::new(args)?;
    processor.process().await?;

    info!("OCR processing completed successfully");
    Ok(())
}
