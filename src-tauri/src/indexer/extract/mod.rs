//! Turning a file into passages of text that know where they came from.
//! One module per kind of file; `extract_chunks` picks the right one.

mod office;
mod pdf;
mod spreadsheet;
mod text;

use crate::settings;
use std::fs;
use std::path::Path;

/// A passage of a file, with its page, slide, sheet or lines.
#[derive(Debug, Clone, Default)]
pub struct TextChunk {
    pub content: String,
    pub sheet_name: Option<String>,
    pub line_start: Option<i64>,
    pub line_end: Option<i64>,
    pub page_number: Option<i64>,
    pub slide_number: Option<i64>,
}

pub fn ocr_enabled() -> bool {
    settings::current().is_some_and(|s| s.ocr)
}

/// Build location-aware chunks for any supported file type.
pub fn extract_chunks(path: &str) -> Result<Vec<TextChunk>, String> {
    let ext = Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "pdf" => pdf::extract(path),
        "docx" => office::extract_docx(path),
        "pptx" => office::extract_pptx(path),
        "xlsx" | "xls" | "ods" => spreadsheet::extract(path),
        "ppt" => Err("Legacy .ppt is not supported — save as .pptx".into()),
        _ => {
            let bytes = fs::read(path).map_err(|e| format!("read {path}: {e}"))?;
            Ok(text::chunk_plain_text(&String::from_utf8_lossy(&bytes)))
        }
    }
}
