//! Reading one file into the index: its passages, their AI vectors, and the
//! single transaction that replaces what was stored before.

use super::documents::{stored_hash, upsert_document};
use super::extract::{extract_chunks, ocr_enabled, TextChunk};
use super::files::{media_kind, DocumentsType};
use crate::embeddings;
use crate::platform::winmedia;
use rusqlite::{params, Connection, Result as SqlResult};
use std::path::Path;

/// Characters in one passage, at most.
pub const PASSAGE_CHARS: usize = 4000;

/// Passages of one file that get an AI vector. Later passages of a very long
/// file are still found by keyword. Each vector is one run of the AI model, so
/// without a cap one long file could keep the CPU busy for hours.
const MAX_AI_PASSAGES: usize = 64;

/// The fingerprint of a file indexed without the model, so it is embedded once
/// the model is available.
pub fn lexical_fingerprint(hash: &str) -> String {
    format!("lexical-{hash}")
}

/// Read a file and replace its passages. `semantic`: also give them AI vectors.
pub fn index_document_content(
    conn: &Connection,
    doc: &DocumentsType,
    semantic: bool,
) -> Result<(), String> {
    let media = media_kind(&doc.file_type);
    let stored_doc;
    let doc = if semantic {
        doc
    } else {
        stored_doc = DocumentsType {
            hash: lexical_fingerprint(&doc.hash),
            ..doc.clone()
        };
        &stored_doc
    };
    let to_bytes = |vector: Vec<f32>| {
        vector
            .iter()
            .flat_map(|x| x.to_le_bytes())
            .collect::<Vec<u8>>()
    };
    let mut passages: Vec<(TextChunk, String, Option<Vec<u8>>)> = Vec::new();
    let mut text_chunks = Vec::new();
    if let Some(kind) = media {
        // The file itself: one passage whose vector comes from the picture,
        // recording or video. Reuse the stored one if only the OCR text changed.
        let bytes = if semantic {
            match previous_media_vector(conn, doc) {
                Some(bytes) => Some(bytes),
                None => Some(to_bytes(encode_passage(media, &doc.path, &doc.name)?)),
            }
        } else {
            None
        };
        let chunk = TextChunk {
            content: format!("{} ({kind})", doc.name),
            ..TextChunk::default()
        };
        passages.push((chunk.clone(), chunk.content, bytes));
        // Words in screenshots, scans and photos of documents.
        if kind == "image" && ocr_enabled() {
            if let Ok(text) = embeddings::decode_image(Path::new(&doc.path))
                .and_then(|image| winmedia::ocr_image(&image))
            {
                if text.split_whitespace().count() >= 3 {
                    text_chunks.push(TextChunk {
                        content: text,
                        ..TextChunk::default()
                    });
                }
            }
        }
    } else {
        text_chunks = extract_chunks(&doc.path)?;
    }
    let mut embedded = 0usize;
    for chunk in text_chunks {
        // Bound individual inputs even for single-line code and very long PDF pages.
        let mut chars = chunk.content.chars().peekable();
        while chars.peek().is_some() {
            let content: String = chars.by_ref().take(PASSAGE_CHARS).collect();
            let bytes = if semantic && embedded < MAX_AI_PASSAGES {
                embedded += 1;
                Some(to_bytes(embeddings::encode_document(&doc.name, &content)?))
            } else {
                None
            };
            passages.push((chunk.clone(), content, bytes));
        }
    }
    // Do inference before taking the write lock. A failed replacement keeps the
    // previous fingerprint, chunks and vectors together for the next retry.
    let save = || -> SqlResult<()> {
        let tx = conn.unchecked_transaction()?;
        let id = upsert_document(&tx, doc)?;
        tx.execute("DELETE FROM chunks WHERE document_id = ?1", [id])?;
        for (chunk, content, bytes) in passages {
            tx.execute("INSERT INTO chunks(document_id, content, page_number, slide_number, line_start, line_end, sheet_name)
                        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![id, content, chunk.page_number, chunk.slide_number, chunk.line_start, chunk.line_end, chunk.sheet_name])?;
            if let Some(bytes) = bytes {
                tx.execute(
                    "INSERT INTO gemma2_vectors(chunk_id, embedding) VALUES (?1, ?2)",
                    params![tx.last_insert_rowid(), bytes],
                )?;
            }
        }
        tx.commit()
    };
    save().map_err(|e| e.to_string())
}

/// The stored vector of a media file's own passage, when the file itself has not
/// changed since (same size and modified time) and it was embedded.
fn previous_media_vector(conn: &Connection, doc: &DocumentsType) -> Option<Vec<u8>> {
    let stored = stored_hash(conn, &doc.path).ok().flatten()?;
    let base = |hash: &str| hash.trim_end_matches(":ocr1").to_string();
    if stored.starts_with("lexical-") || base(&stored) != base(&doc.hash) {
        return None;
    }
    conn.query_row(
        "SELECT v.embedding FROM documents d JOIN chunks c ON c.document_id = d.id
         JOIN gemma2_vectors v ON v.chunk_id = c.id WHERE d.path = ?1 ORDER BY c.id LIMIT 1",
        params![doc.path],
        |row| row.get(0),
    )
    .ok()
}

/// The vector for one passage, or for a picture, recording or video file.
fn encode_passage(media: Option<&str>, input: &str, title: &str) -> Result<Vec<f32>, String> {
    let path = Path::new(input);
    match media {
        Some("image") => embeddings::encode_image(&embeddings::decode_image(path)?),
        Some("audio") => embeddings::encode_audio(&embeddings::preprocess::load_audio(path)?),
        Some("video") => embeddings::encode_video(&winmedia::video_frames(path)?),
        _ => embeddings::encode_document(title, input),
    }
}
