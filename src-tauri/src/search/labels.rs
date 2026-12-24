//! Saying where a match is: "Page 3", "Lines 1–40", "Photo".

use crate::indexer::media_kind;

pub fn hit_location(
    page: Option<i64>,
    slide: Option<i64>,
    start: Option<i64>,
    end: Option<i64>,
    sheet: Option<&str>,
) -> String {
    if let (Some(name), Some(a), Some(b)) = (sheet, start, end) {
        return if a == b {
            format!("{name} · Row {a}")
        } else {
            format!("{name} · Rows {a}–{b}")
        };
    }
    if let Some(p) = page {
        return format!("Page {p}");
    }
    if let Some(s) = slide {
        return format!("Slide {s}");
    }
    match (start, end) {
        (Some(a), Some(b)) if a == b => format!("Line {a}"),
        (Some(a), Some(b)) => format!("Lines {a}–{b}"),
        _ => "Match".into(),
    }
}

/// Photos, recordings and videos have no page or line. Say what kind of match it
/// was instead, and replace the "name (image)" placeholder that stands in for
/// their content. Returns (location, snippet), or None for other files.
pub fn media_labels(
    file_type: &str,
    name: &str,
    content: &str,
) -> Option<(&'static str, Option<&'static str>)> {
    let kind = media_kind(file_type)?;
    if content != format!("{name} ({kind})") {
        return Some(("Text in image", None));
    }
    Some(match kind {
        "image" => ("Photo", Some("Matched by what is in the picture")),
        "audio" => ("Recording", Some("Matched by what is in the recording")),
        _ => ("Video", Some("Matched by what is in the video")),
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn media_matches_say_what_matched() {
        assert_eq!(
            super::media_labels("jpg", "IMG_1.jpg", "IMG_1.jpg (image)"),
            Some(("Photo", Some("Matched by what is in the picture")))
        );
        assert_eq!(
            super::media_labels("png", "a.png", "TOTAL 17.82"),
            Some(("Text in image", None))
        );
        assert_eq!(
            super::media_labels("mp3", "a.mp3", "a.mp3 (audio)")
                .unwrap()
                .0,
            "Recording"
        );
        assert_eq!(super::media_labels("pdf", "a.pdf", "text"), None);
    }
}
