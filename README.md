# OCRmyPDF-rs

Rust implementation of OCRmyPDF - adds OCR text layer to scanned PDF files, making them searchable.

[![License](https://img.shields.io/badge/license-MPL--2.0-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.70+-orange.svg)](https://www.rust-lang.org/)

📖 [中文文档](README_zh.md) | [English Documentation](README.md)

## Features

- ✅ Generates searchable PDF from scanned PDF files
- ✅ Supports multiple languages via Tesseract
- ✅ PDF/A output for long-term archival
- ✅ Multi-core parallel processing
- ✅ Deskew and clean images before OCR
- ✅ Preserves original image quality
- ✅ Optimizes output file size
- ✅ Validates input and output files
- ✅ Cross-platform support (Linux, macOS, Windows)

## Prerequisites

Before building, ensure you have these dependencies installed:

### Linux (Debian/Ubuntu)
```bash
sudo apt install build-essential pkg-config libssl-dev ghostscript tesseract-ocr libtesseract-dev
```

### macOS
```bash
brew install openssl ghostscript tesseract
```

### Windows
- Install [Tesseract](https://github.com/UB-Mannheim/tesseract/wiki)
- Install [Ghostscript](https://www.ghostscript.com/download/gsdnld.html)
- Install Rust via [rustup](https://rustup.rs/)

## Building

```bash
# Clone the repository
git clone https://github.com/yourusername/ocrmypdf-rs.git
cd ocrmypdf-rs

# Build in release mode
cargo build --release

# The binary will be at target/release/ocrmypdf
```

## Usage

### Basic usage
```bash
# Add OCR to a PDF
./target/release/ocrmypdf input.pdf output.pdf

# Specify language
./target/release/ocrmypdf -l eng+fra bilingual.pdf output.pdf

# Deskew and clean
./target/release/ocrmypdf --deskew --clean input.pdf output.pdf

# Generate PDF/A
./target/release/ocrmypdf --output-type pdfa input.pdf output.pdf

# Use multiple cores
./target/release/ocrmypdf --jobs 4 input.pdf output.pdf

# Set metadata
./target/release/ocrmypdf --title "My Document" --author "John Doe" input.pdf output.pdf
```

### Command line options

```
USAGE:
    ocrmypdf [OPTIONS] <INPUT_FILE> <OUTPUT_FILE>

ARGS:
    <INPUT_FILE>     Input PDF file or image
    <OUTPUT_FILE>    Output PDF file

OPTIONS:
    -l, --language <LANGUAGE>          Language(s) for OCR [default: eng]
        --output-type <TYPE>           Output type: pdf, pdfa, pdfa-1, pdfa-2, pdfa-3 [default: pdfa]
    -j, --jobs <JOBS>                  Number of parallel jobs (0 = auto) [default: 0]
        --deskew                       Deskew pages before OCR
        --rotate-pages                 Rotate pages to correct orientation
        --clean                        Clean images before OCR
        --optimize                     Optimize images in output PDF
        --title <TITLE>                Set PDF title metadata
        --author <AUTHOR>              Set PDF author metadata
        --subject <SUBJECT>            Set PDF subject metadata
        --keywords <KEYWORDS>          Set PDF keywords metadata
        --dpi <DPI>                    DPI for rendering [default: 300]
        --skip-text                    Skip pages that already have text
        --force-ocr                    Force OCR on all pages
    -v, --verbose...                   Verbose output
    -q, --quiet                        Quiet mode
    -h, --help                         Print help
    -V, --version                      Print version
```

## Supported Languages

OCRmyPDF-rs supports all languages supported by Tesseract OCR. Common language codes:

- `eng` - English
- `fra` - French
- `deu` - German
- `spa` - Spanish
- `chi_sim` - Chinese Simplified
- `chi_tra` - Chinese Traditional
- `jpn` - Japanese
- `kor` - Korean
- `rus` - Russian
- `ara` - Arabic

Install additional language packs for your system to use them.

## Architecture

The project is structured into several modules:

- `cli` - Command-line argument parsing
- `pdf` - PDF reading and writing (using lopdf)
- `ocr` - Tesseract OCR integration
- `image_processor` - Image preprocessing (deskew, clean, etc.)
- `processor` - Main processing logic with parallel execution
- `utils` - Utility functions
- `error` - Error types and handling

## Performance Tips

1. **Use multiple cores**: `--jobs 0` auto-detects CPU cores
2. **Adjust DPI**: Lower DPI (200-300) is faster, higher DPI (400-600) is more accurate
3. **Skip text pages**: `--skip-text` avoids re-OCRing pages that already have text
4. **Selective preprocessing**: Only use `--deskew` and `--clean` when needed

## Differences from Python OCRmyPDF

This Rust implementation aims to provide:
- Better performance through parallel processing
- Lower memory footprint
- Single binary deployment (no Python runtime needed)
- Type safety and compile-time guarantees

Some advanced features from the Python version may not yet be implemented.

## License

Mozilla Public License 2.0 (MPL-2.0)

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## Acknowledgments

This project is inspired by the excellent [OCRmyPDF](https://github.com/ocrmypdf/OCRmyPDF) Python project.
