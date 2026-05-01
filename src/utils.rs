use anyhow::Result;
use std::path::PathBuf;
use tempfile::TempDir;
use uuid::Uuid;

/// Create a temporary directory for processing
pub fn create_temp_dir() -> Result<TempDir> {
    let temp_dir = tempfile::Builder::new()
        .prefix("ocrmypdf-")
        .tempdir()?;
    Ok(temp_dir)
}

/// Generate a unique temporary file path
pub fn temp_file_path(dir: &std::path::Path, extension: &str) -> PathBuf {
    let uuid = Uuid::new_v4();
    dir.join(format!("{}.{}", uuid, extension))
}

/// Check if a command exists
pub fn command_exists(cmd: &str) -> bool {
    which::which(cmd).is_ok()
}

/// Get the number of CPU cores
pub fn num_cpus() -> usize {
    std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
}

/// Convert page number to zero-based index
pub fn page_to_index(page_number: u32) -> usize {
    page_number.saturating_sub(1) as usize
}

/// Convert zero-based index to page number
pub fn index_to_page(index: usize) -> u32 {
    (index + 1) as u32
}

/// Validate file extension
pub fn has_pdf_extension(path: &std::path::Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.to_lowercase() == "pdf")
        .unwrap_or(false)
}

/// Validate image file extension
pub fn is_image_file(path: &std::path::Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| {
            matches!(
                ext.to_lowercase().as_str(),
                "jpg" | "jpeg" | "png" | "tiff" | "tif" | "bmp" | "gif"
            )
        })
        .unwrap_or(false)
}
