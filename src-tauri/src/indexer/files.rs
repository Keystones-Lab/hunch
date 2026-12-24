//! Finding files worth reading: which types, which sizes, and the folder walk.

use super::extract::ocr_enabled;
use crate::settings::Filter;
use chrono::{DateTime, Local};
use serde::Serialize;
use std::fs;
use std::path::Path;

/// Office docs / PDFs can be large; still avoid multi-hundred-MB binaries.
pub const MAX_FILE_BYTES: u64 = 80_000_000;

/// Plain text, code and data files (txt, json, xml, csv, logs…) above this are
/// skipped. A file this big is almost always generated data, such as an API
/// dump, a toolchain's XML docs or an export, not something written to be read.
/// One 17 MB JSON file alone made 14,000 passages.
const MAX_TEXT_BYTES: u64 = 2_000_000;

const INDEXABLE_EXTENSIONS: &[&str] = &[
    "txt", "md", "markdown", "rs", "ts", "tsx", "js", "jsx", "py", "css", "html", "htm", "json",
    "toml", "yaml", "yml", "csv", "log", "ini", "cfg", "conf", "xml", "sql", "sh", "bat", "ps1",
    "c", "cpp", "h", "hpp", "java", "go", "rb", "php", "r", "tex", "pdf", "docx", "pptx", "xlsx",
    "xls", "ods",
];

/// One indexed file: a row of `documents`.
#[derive(Debug, Serialize, Clone)]
pub struct DocumentsType {
    pub path: String,
    pub name: String,
    pub file_type: String,
    pub size: i64,
    pub modified_at: String,
    pub indexed_at: String,
    pub hash: String,
}

/// "image", "audio" or "video", or None for files read as text.
pub fn media_kind(ext: &str) -> Option<&'static str> {
    match ext.to_ascii_lowercase().as_str() {
        "jpg" | "jpeg" | "png" | "webp" | "bmp" => Some("image"),
        "wav" | "flac" | "mp3" | "ogg" | "m4a" => Some("audio"),
        "mp4" | "mov" | "webm" | "mkv" => Some("video"),
        _ => None,
    }
}

fn is_indexable_file(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| {
            media_kind(ext).is_some()
                || INDEXABLE_EXTENSIONS
                    .iter()
                    .any(|allowed| ext.eq_ignore_ascii_case(allowed))
        })
        .unwrap_or(false)
}

/// Text read line by line: not a PDF, an Office file or a picture, recording or video.
fn is_plain_text(path: &Path) -> bool {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    media_kind(&ext).is_none()
        && !matches!(
            ext.as_str(),
            "pdf" | "docx" | "pptx" | "xlsx" | "xls" | "ods"
        )
}

/// Whether a file is worth reading: a supported type, not a temporary or lock file,
/// and neither empty nor huge.
pub fn wanted_file(path: &Path) -> bool {
    if !is_indexable_file(path) {
        return false;
    }
    if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
        // Office keeps "~$name.docx" lock files next to open documents.
        if name.eq_ignore_ascii_case("__init__.py")
            || name.eq_ignore_ascii_case(".DS_Store")
            || name.starts_with("~$")
            || name.starts_with(".~lock.")
        {
            return false;
        }
    }
    let limit = if is_plain_text(path) {
        MAX_TEXT_BYTES
    } else {
        MAX_FILE_BYTES
    };
    path.metadata()
        .is_ok_and(|meta| meta.is_file() && meta.len() >= 3 && meta.len() <= limit)
}

/// Every file worth reading in `root` and the folders inside it.
pub fn list_text_files(root: &str, filter: &Filter) -> Result<Vec<String>, String> {
    let mut paths = Vec::new();
    collect_files(Path::new(root), filter, &mut paths, 0)?;
    Ok(paths)
}

fn collect_files(
    dir: &Path,
    filter: &Filter,
    out: &mut Vec<String>,
    depth: usize,
) -> Result<(), String> {
    if depth > 40 {
        return Ok(());
    }
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return Ok(()),
    };
    for entry in entries {
        let entry = match entry {
            Ok(e) => e,
            Err(_) => continue,
        };
        let path = entry.path();
        // Do not follow links into other trees; they can loop.
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_symlink() {
            continue;
        }
        if kind.is_dir() {
            if filter.skips_dir(&path) {
                continue;
            }
            collect_files(&path, filter, out, depth + 1)?;
        } else if wanted_file(&path) {
            out.push(path.to_string_lossy().into_owned());
        }
    }
    Ok(())
}

/// Media takes seconds a file, so read documents first: they are searchable sooner.
pub fn read_order(path: &str) -> u8 {
    let ext = Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("");
    match media_kind(ext) {
        None => 0,
        Some("image") => 1,
        Some("audio") => 2,
        _ => 3,
    }
}

/// What is known about a file without reading it, with the fingerprint that
/// tells whether it changed since it was indexed.
pub fn path_to_document(path: &str) -> Result<DocumentsType, String> {
    let data = fs::metadata(path).map_err(|e| e.to_string())?;
    let p = Path::new(path);
    let name = p
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(path)
        .to_string();
    let file_type = p
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_string();
    let modified = data.modified().map_err(|e| e.to_string())?;
    let modified_nanos = modified
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    // Fast fingerprint: extractor version + size + mtime — bump version to force re-extract.
    let mut hash = format!("gemma2-256-v1:{}:{}", data.len(), modified_nanos);
    // Pictures read with OCR are marked, so turning OCR on reads them again.
    if media_kind(&file_type) == Some("image") && ocr_enabled() {
        hash.push_str(":ocr1");
    }

    Ok(DocumentsType {
        path: path.to_string(),
        name,
        file_type,
        size: data.len() as i64,
        modified_at: DateTime::<Local>::from(modified).to_rfc3339(),
        indexed_at: Local::now().to_rfc3339(),
        hash,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn big_text_and_data_files_are_skipped_but_documents_are_not() {
        let dir = std::env::temp_dir().join(format!("hunch-size-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let big = vec![b'a'; (MAX_TEXT_BYTES + 1) as usize];
        let small = b"some notes";
        for (name, bytes) in [
            ("dump.json", &big[..]),
            ("notes.txt", &small[..]),
            ("report.pdf", &big[..]),
        ] {
            fs::write(dir.join(name), bytes).unwrap();
        }
        assert!(!wanted_file(&dir.join("dump.json")));
        assert!(wanted_file(&dir.join("notes.txt")));
        assert!(wanted_file(&dir.join("report.pdf")));
        let _ = fs::remove_dir_all(&dir);
    }
}
