//! Plain text, code and data files, split by lines.

use super::TextChunk;

pub const LINES_PER_CHUNK: usize = 40;

pub fn chunk_plain_text(text: &str) -> Vec<TextChunk> {
    let lines: Vec<&str> = text.lines().collect();
    if lines.is_empty() {
        if text.trim().is_empty() {
            return Vec::new();
        }
        return vec![TextChunk {
            content: text.to_string(),
            line_start: Some(1),
            line_end: Some(1),
            ..TextChunk::default()
        }];
    }
    let mut chunks = Vec::new();
    let mut start = 0usize;
    while start < lines.len() {
        let end = (start + LINES_PER_CHUNK).min(lines.len());
        let content = lines[start..end].join("\n");
        if !content.trim().is_empty() {
            chunks.push(TextChunk {
                content,
                line_start: Some((start + 1) as i64),
                line_end: Some(end as i64),
                ..TextChunk::default()
            });
        }
        start = end;
    }
    chunks
}
