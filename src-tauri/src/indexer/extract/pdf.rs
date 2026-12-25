//! PDFs: their text layer, or Windows OCR for scanned pages.

use super::text::chunk_plain_text;
use super::{ocr_enabled, TextChunk};
use crate::platform::winmedia;
use std::fs;
use std::path::Path;

/// Pages read with OCR from one scanned PDF, at most.
const MAX_OCR_PAGES: u32 = 40;

/// A PDF page with fewer readable characters than this is treated as scanned.
const SCANNED_PAGE_CHARS: usize = 40;

/// Text of a PDF: its own text layer, and for scanned pages, what Windows OCR reads.
pub fn extract(path: &str) -> Result<Vec<TextChunk>, String> {
    let chunks = extract_pdf_text(path)?;
    let readable: usize = chunks
        .iter()
        .map(|c| c.content.chars().filter(|ch| ch.is_alphanumeric()).count())
        .sum();
    let pages = chunks
        .iter()
        .filter_map(|c| c.page_number)
        .max()
        .unwrap_or(1)
        .max(1) as usize;
    let scanned = chunks.is_empty() || readable < SCANNED_PAGE_CHARS * pages;
    if !scanned || !ocr_enabled() {
        return Ok(if chunks.is_empty() {
            vec![scanned_placeholder(path)]
        } else {
            chunks
        });
    }
    match winmedia::ocr_pdf(Path::new(path), MAX_OCR_PAGES) {
        Ok(pages) if !pages.is_empty() => Ok(pages
            .into_iter()
            .map(|(page, text)| page_chunk(page as i64, text))
            .collect()),
        _ if !chunks.is_empty() => Ok(chunks),
        _ => Ok(vec![scanned_placeholder(path)]),
    }
}

fn page_chunk(page: i64, content: String) -> TextChunk {
    TextChunk {
        content,
        page_number: Some(page),
        ..TextChunk::default()
    }
}

fn scanned_placeholder(path: &str) -> TextChunk {
    let name = Path::new(path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(path);
    page_chunk(
        1,
        format!("{name} (PDF has little extractable text — may be scanned or image-based)"),
    )
}

fn extract_pdf_text(path: &str) -> Result<Vec<TextChunk>, String> {
    let bytes = fs::read(path).map_err(|e| format!("pdf read {path}: {e}"))?;
    if bytes.len() < 5 || !bytes.starts_with(b"%PDF") {
        return Err(format!("pdf {path}: not a PDF (bad header)"));
    }

    if let Ok(pages) = pdf_extract::extract_text_from_mem_by_pages(&bytes) {
        let mut out = Vec::new();
        for (i, page) in pages.into_iter().enumerate() {
            let content = page.trim().to_string();
            if content.is_empty() {
                continue;
            }
            out.push(page_chunk((i + 1) as i64, content));
        }
        if !out.is_empty() {
            return Ok(out);
        }
    }

    let text = match pdf_extract::extract_text_from_mem(&bytes) {
        Ok(t) if !t.trim().is_empty() => t,
        _ => salvage_pdf_strings(&bytes),
    };

    if text.trim().is_empty() {
        return Ok(Vec::new());
    }

    let pages: Vec<&str> = text
        .split('\u{000C}')
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .collect();
    if pages.is_empty() {
        return Ok(chunk_plain_text(&text));
    }
    let mut out = Vec::new();
    for (i, page) in pages.iter().enumerate() {
        out.push(page_chunk((i + 1) as i64, (*page).to_string()));
    }
    Ok(out)
}

/// Pull readable `(...)` Tj / TJ strings when pdf-extract fails (corrupt trailer, etc.).
fn salvage_pdf_strings(bytes: &[u8]) -> String {
    let lossy = String::from_utf8_lossy(bytes);
    let mut out = String::new();
    let mut chars = lossy.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '(' {
            continue;
        }
        let mut piece = String::new();
        let mut depth = 1i32;
        let mut escaped = false;
        while let Some(c) = chars.next() {
            if escaped {
                match c {
                    'n' => piece.push('\n'),
                    'r' => piece.push('\r'),
                    't' => piece.push('\t'),
                    _ => piece.push(c),
                }
                escaped = false;
                continue;
            }
            match c {
                '\\' => escaped = true,
                '(' => {
                    depth += 1;
                    piece.push(c);
                }
                ')' => {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                    piece.push(c);
                }
                _ => piece.push(c),
            }
        }
        let trimmed = piece.trim();
        if trimmed.len() < 2 {
            continue;
        }
        // Skip binary-ish garbage.
        let printable = trimmed
            .chars()
            .filter(|c| c.is_ascii_graphic() || c.is_whitespace())
            .count();
        if printable * 10 < trimmed.chars().count() * 7 {
            continue;
        }
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(trimmed);
        if out.len() > 80_000 {
            break;
        }
    }
    out
}
