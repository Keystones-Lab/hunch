//! The preview of one result: its passage, and the picture itself for photos.

use super::labels::{hit_location, media_labels};
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;

#[derive(Debug, Serialize, Clone)]
pub struct FilePreview {
    pub path: String,
    pub name: String,
    pub file_type: String,
    pub size: i64,
    pub line_start: Option<i64>,
    pub line_end: Option<i64>,
    pub page_number: Option<i64>,
    pub slide_number: Option<i64>,
    pub location: String,
    pub content: String,
    pub query: String,
    /// A small JPEG of the picture as a data: URL, for image files.
    pub image: Option<String>,
}

/// The whole text of one passage, for pasting it somewhere.
pub fn passage_text(conn: &Connection, chunk_id: i64) -> Result<String, String> {
    conn.query_row(
        "SELECT content FROM chunks WHERE id = ?1",
        [chunk_id],
        |r| r.get::<_, String>(0),
    )
    .optional()
    .map_err(|e| e.to_string())?
    .map(|text| text.trim().to_string())
    .ok_or_else(|| "That passage is no longer in the index. Search again.".to_string())
}

/// The passage around a result. Without a location, the file's first passage.
pub fn file_preview(
    conn: &Connection,
    chunk_id: Option<i64>,
    path: &str,
    line_start: Option<i64>,
    line_end: Option<i64>,
    page_number: Option<i64>,
    slide_number: Option<i64>,
    query: &str,
) -> Result<FilePreview, String> {
    let (name, file_type, size): (String, String, i64) = conn
        .query_row(
            "SELECT name, COALESCE(type, ''), COALESCE(size, 0) FROM documents WHERE path = ?1",
            [path],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .map_err(|e| e.to_string())?;
    let filename_hit = [line_start, line_end, page_number, slide_number]
        .iter()
        .all(Option::is_none);
    let passage: Option<(String, Option<String>)> = conn.query_row(
        "SELECT c.content, c.sheet_name FROM chunks c JOIN documents d ON d.id = c.document_id
         WHERE d.path = ?1 AND (?7 IS NULL OR c.id = ?7) AND (?2 OR
            (c.line_start IS ?3 AND c.line_end IS ?4 AND c.page_number IS ?5 AND c.slide_number IS ?6))
         ORDER BY c.id LIMIT 1",
        params![path, filename_hit, line_start, line_end, page_number, slide_number, chunk_id],
        |row| Ok((row.get(0)?, row.get(1)?)),
    ).optional().map_err(|e| e.to_string())?;
    let (content, sheet) = passage.unwrap_or_else(|| {
        (
            "This passage is no longer indexed. Search again or open the file.".into(),
            None,
        )
    });
    let media = media_labels(&file_type, &name, &content);
    let content = media
        .and_then(|(_, text)| text)
        .map_or(content, str::to_string);
    let location = if let Some((location, _)) = media {
        location.into()
    } else if filename_hit {
        "File".into()
    } else {
        hit_location(
            page_number,
            slide_number,
            line_start,
            line_end,
            sheet.as_deref(),
        )
    };
    let image = image_preview(path, &file_type);
    Ok(FilePreview {
        path: path.to_string(),
        name,
        file_type,
        size,
        line_start,
        line_end,
        page_number,
        slide_number,
        location,
        content,
        query: query.to_string(),
        image,
    })
}

/// Downscale a picture to at most 900 px a side and return it as a JPEG data: URL,
/// so the preview can show the photo itself. None when it is not a picture or
/// cannot be read.
fn image_preview(path: &str, file_type: &str) -> Option<String> {
    if !matches!(
        file_type.to_ascii_lowercase().as_str(),
        "jpg" | "jpeg" | "png" | "webp" | "bmp" | "gif" | "tif" | "tiff"
    ) {
        return None;
    }
    let picture = image::open(path).ok()?.thumbnail(900, 900).into_rgb8();
    let mut jpeg = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 82)
        .encode_image(&picture)
        .ok()?;
    Some(format!("data:image/jpeg;base64,{}", base64(&jpeg)))
}

fn base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = (chunk[0] as u32) << 16
            | (*chunk.get(1).unwrap_or(&0) as u32) << 8
            | *chunk.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            out.push(if i <= chunk.len() {
                TABLE[(n >> (18 - 6 * i) & 63) as usize] as char
            } else {
                '='
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn base64_matches_the_standard_alphabet() {
        assert_eq!(super::base64(b""), "");
        assert_eq!(super::base64(b"f"), "Zg==");
        assert_eq!(super::base64(b"fo"), "Zm8=");
        assert_eq!(super::base64(b"foo"), "Zm9v");
        assert_eq!(super::base64(b"foobar"), "Zm9vYmFy");
    }
}
