//! Word documents and PowerPoint slides, read from the XML inside them.

use super::text::chunk_plain_text;
use super::TextChunk;
use std::fs;
use std::io::Read;
use std::path::Path;

pub fn extract_docx(path: &str) -> Result<Vec<TextChunk>, String> {
    let file = fs::File::open(path).map_err(|e| format!("docx open {path}: {e}"))?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| format!("docx zip {path}: {e}"))?;

    let mut combined = String::new();
    let mut names: Vec<String> = Vec::new();
    for i in 0..archive.len() {
        let item = archive.by_index(i).map_err(|e| e.to_string())?;
        let name = item.name().to_string();
        if name == "word/document.xml"
            || name.starts_with("word/header")
            || name.starts_with("word/footer")
            || name.starts_with("word/footnotes")
            || name.starts_with("word/endnotes")
        {
            names.push(name);
        }
    }
    names.sort();
    for name in names {
        let mut part = archive.by_name(&name).map_err(|e| e.to_string())?;
        let mut xml = String::new();
        part.read_to_string(&mut xml)
            .map_err(|e| format!("docx read {path}: {e}"))?;
        let with_breaks = xml
            .replace("</w:p>", "</w:p>\n")
            .replace("</a:t>", "</a:t> ");
        let text = strip_xml_to_text(&with_breaks);
        if !text.trim().is_empty() {
            if !combined.is_empty() {
                combined.push_str("\n\n");
            }
            combined.push_str(&text);
        }
    }

    if combined.trim().is_empty() {
        let name = Path::new(path)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(path);
        return Ok(vec![TextChunk {
            content: format!("{name} (Word file appears image-only — open the file to view)"),
            line_start: Some(1),
            line_end: Some(1),
            ..TextChunk::default()
        }]);
    }
    Ok(chunk_plain_text(&combined))
}

pub fn extract_pptx(path: &str) -> Result<Vec<TextChunk>, String> {
    let file = fs::File::open(path).map_err(|e| format!("pptx open {path}: {e}"))?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| format!("pptx zip {path}: {e}"))?;
    let mut slide_names: Vec<String> = Vec::new();
    for i in 0..archive.len() {
        let item = archive.by_index(i).map_err(|e| e.to_string())?;
        let name = item.name().to_string();
        if name.starts_with("ppt/slides/slide") && name.ends_with(".xml") {
            slide_names.push(name);
        }
    }
    slide_names.sort_by(|a, b| {
        let num = |s: &str| {
            s.trim_start_matches("ppt/slides/slide")
                .trim_end_matches(".xml")
                .parse::<u32>()
                .unwrap_or(0)
        };
        num(a).cmp(&num(b))
    });

    let mut out = Vec::new();
    for (i, name) in slide_names.iter().enumerate() {
        let mut slide = archive.by_name(name).map_err(|e| e.to_string())?;
        let mut xml = String::new();
        slide.read_to_string(&mut xml).map_err(|e| e.to_string())?;
        let text = strip_xml_to_text(&xml);
        if text.trim().is_empty() {
            continue;
        }
        out.push(TextChunk {
            content: text,
            slide_number: Some((i + 1) as i64),
            ..TextChunk::default()
        });
    }
    if out.is_empty() {
        let name = Path::new(path)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(path);
        out.push(TextChunk {
            content: format!("{name} (presentation has little extractable text — open to view)"),
            slide_number: Some(1),
            ..TextChunk::default()
        });
    }
    Ok(out)
}

fn strip_xml_to_text(xml: &str) -> String {
    let mut out = String::with_capacity(xml.len());
    let mut in_tag = false;
    let mut last_space = true;
    for ch in xml.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => {
                in_tag = false;
                if !last_space {
                    out.push(' ');
                    last_space = true;
                }
            }
            _ if !in_tag => {
                if ch.is_whitespace() {
                    if !last_space {
                        out.push(' ');
                        last_space = true;
                    }
                } else {
                    out.push(ch);
                    last_space = false;
                }
            }
            _ => {}
        }
    }
    out.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
}
