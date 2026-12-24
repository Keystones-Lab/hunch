//! Search: keyword and meaning results merged into one list.

mod labels;
mod preview;

pub use preview::{file_preview, passage_text, FilePreview};

use crate::embeddings;
use labels::{hit_location, media_labels};
use rusqlite::{params, Connection, OptionalExtension, Result as SqlResult};
use serde::Serialize;

/// One search result: a passage, or a whole file matched by its name.
#[derive(Debug, Serialize, Clone)]
pub struct SearchHit {
    pub chunk_id: Option<i64>,
    pub path: String,
    pub name: String,
    pub snippet: String,
    pub line_start: Option<i64>,
    pub line_end: Option<i64>,
    pub page_number: Option<i64>,
    pub slide_number: Option<i64>,
    pub file_type: String,
    pub location: String,
}

/// Hybrid search: exact filename matches first, then passages ranked by fusing
/// BM25 keyword ranks with EmbeddingGemma cosine ranks. Without a loaded model
/// it still answers from the keyword index, so search never waits for the model.
pub fn search(conn: &Connection, query: &str, limit: usize) -> Result<Vec<SearchHit>, String> {
    let query = query.trim();
    if query.is_empty() || limit == 0 {
        return Ok(Vec::new());
    }
    let has_vectors: bool = conn
        .query_row("SELECT EXISTS(SELECT 1 FROM gemma2_vectors)", [], |r| {
            r.get(0)
        })
        .map_err(|e| e.to_string())?;
    let vector = if has_vectors && embeddings::is_ready() {
        embeddings::encode_query(query).unwrap_or_else(|error| {
            eprintln!("Semantic search skipped: {error}");
            Vec::new()
        })
    } else {
        Vec::new()
    };
    ranked_hits(conn, query, &vector, limit).map_err(|e| e.to_string())
}

/// Turn free text into a forgiving FTS5 query: every word is quoted (so input
/// such as `C++` or `-v` cannot break the syntax) and any word may match. The
/// last word also matches as a prefix, for search-as-you-type.
fn build_fts_query(query: &str) -> Option<String> {
    let words: Vec<String> = query
        .split(|c: char| !c.is_alphanumeric() && c != '_')
        .filter(|w| !w.is_empty())
        .take(16)
        .map(|w| format!("\"{w}\""))
        .collect();
    let mut fts = words.join(" OR ");
    if fts.is_empty() {
        return None;
    }
    if query.ends_with(|c: char| c.is_alphanumeric() || c == '_') {
        fts.push('*');
    }
    Some(fts)
}

/// Reciprocal Rank Fusion constant from Cormack et al. (2009). It lets a passage
/// that both retrievers agree on beat one that tops only a single list.
const RRF_K: f32 = 60.0;

fn ranked_hits(
    conn: &Connection,
    query: &str,
    vector: &[f32],
    limit: usize,
) -> SqlResult<Vec<SearchHit>> {
    let tx = conn.unchecked_transaction()?;
    let mut hits = Vec::new();
    let mut names = tx.prepare(
        "SELECT path, name, COALESCE(type, '') FROM documents
         WHERE instr(lower(name), lower(?1)) > 0 OR instr(lower(path), lower(?1)) > 0
         ORDER BY (lower(name) = lower(?1)) DESC, name, path LIMIT ?2",
    )?;
    for row in names.query_map(params![query, limit as i64], |r| {
        Ok(SearchHit {
            chunk_id: None,
            path: r.get(0)?,
            name: r.get(1)?,
            file_type: r.get(2)?,
            snippet: "Matched by filename or path".into(),
            location: "Filename".into(),
            line_start: None,
            line_end: None,
            page_number: None,
            slide_number: None,
        })
    })? {
        hits.push(row?);
    }
    // Keep literal navigation available without letting a common folder name
    // consume every slot before a content match can be shown.
    let extra_names = hits.split_off(hits.len().min(3).min(limit));
    let remaining = limit - hits.len();
    if remaining == 0 {
        return Ok(hits);
    }
    let pool = (remaining * 2).max(50);
    let mut fused: std::collections::HashMap<i64, f32> = std::collections::HashMap::new();
    let mut snippets: std::collections::HashMap<i64, String> = std::collections::HashMap::new();

    if let Some(fts) = build_fts_query(query) {
        let mut stmt = tx.prepare(
            "SELECT rowid, snippet(chunks_fts, 0, '⟦', '⟧', '…', 24) FROM chunks_fts
             WHERE chunks_fts MATCH ?1 ORDER BY bm25(chunks_fts) LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![fts, pool as i64], |r| {
            Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))
        })?;
        for (rank, row) in rows.enumerate() {
            let (id, snippet) = row?;
            *fused.entry(id).or_default() += 1.0 / (RRF_K + rank as f32 + 1.0);
            snippets.insert(id, snippet);
        }
    }

    if !vector.is_empty() {
        // Both sides are unit vectors. Their dot product is cosine similarity.
        // Retain just the best K IDs while streaming the on-disk vectors.
        let mut ranked: Vec<(f32, i64)> = Vec::with_capacity(pool + 1);
        let mut scan = tx.prepare("SELECT chunk_id, embedding FROM gemma2_vectors")?;
        let mut rows = scan.query([])?;
        while let Some(row) = rows.next()? {
            let blob = row.get_ref(1)?.as_blob()?;
            if blob.len() != vector.len() * 4 {
                continue;
            }
            let score: f32 = blob
                .chunks_exact(4)
                .zip(vector)
                .map(|(b, q)| f32::from_le_bytes([b[0], b[1], b[2], b[3]]) * q)
                .sum();
            let pos = ranked.partition_point(|(other, _)| *other >= score);
            if pos < pool {
                ranked.insert(pos, (score, row.get(0)?));
                ranked.truncate(pool);
            }
        }
        for (rank, (_, id)) in ranked.into_iter().enumerate() {
            *fused.entry(id).or_default() += 1.0 / (RRF_K + rank as f32 + 1.0);
        }
    }

    let mut order: Vec<(i64, f32)> = fused.into_iter().collect();
    order.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    order.truncate(remaining);

    let mut select = tx.prepare(
        "SELECT d.path, d.name, d.type, substr(c.content,1,200), c.line_start, c.line_end, c.page_number, c.slide_number, c.sheet_name
         FROM chunks c JOIN documents d ON d.id = c.document_id WHERE c.id = ?1")?;
    for (id, _) in order {
        let hit = select
            .query_row([id], |r| {
                let (start, end, page, slide) = (r.get(4)?, r.get(5)?, r.get(6)?, r.get(7)?);
                let name: String = r.get(1)?;
                let file_type: String = r.get(2)?;
                let content: String = r.get(3)?;
                let media = media_labels(&file_type, &name, &content);
                Ok(SearchHit {
                    chunk_id: Some(id),
                    path: r.get(0)?,
                    snippet: media
                        .and_then(|(_, text)| text)
                        .map_or(content, str::to_string),
                    name,
                    file_type,
                    line_start: start,
                    line_end: end,
                    page_number: page,
                    slide_number: slide,
                    location: match media {
                        Some((location, _)) => location.into(),
                        None => hit_location(
                            page,
                            slide,
                            start,
                            end,
                            r.get::<_, Option<String>>(8)?.as_deref(),
                        ),
                    },
                })
            })
            .optional()?;
        if let Some(mut hit) = hit {
            if let Some(snippet) = snippets.remove(&id) {
                hit.snippet = snippet;
            }
            hits.push(hit);
        }
    }
    hits.extend(extra_names.into_iter().take(limit - hits.len()));
    Ok(hits)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{add_chunk, fixture};

    #[test]
    fn repeated_previews_find_the_selected_chunk_beyond_the_first_twelve() {
        let conn = fixture();
        for n in 1..=20 {
            conn.execute(
                "INSERT INTO chunks(document_id,content,line_start,line_end)
                 VALUES (1, ?1, ?2, ?3)",
                params![format!("passage {n}"), 40 * n - 39, 40 * n],
            )
            .unwrap();
        }
        for n in [1, 20, 2, 19] {
            let preview = file_preview(
                &conn,
                Some(n),
                "notes.rs",
                Some(40 * n - 39),
                Some(40 * n),
                None,
                None,
                "passage",
            )
            .unwrap();
            assert_eq!(preview.content, format!("passage {n}"));
        }
        let missing =
            file_preview(&conn, None, "notes.rs", None, None, Some(27), None, "").unwrap();
        assert!(missing.content.contains("no longer indexed"));
    }

    #[test]
    fn ranking_and_preview_use_the_same_passage_id() {
        let conn = fixture();
        let mut query = vec![0.0_f32; embeddings::DIM];
        query[0] = 1.0;
        for (i, score) in [0.1_f32, 0.9, 0.4].into_iter().enumerate() {
            conn.execute(
                "INSERT INTO chunks(document_id, content, page_number) VALUES (1, ?1, 2)",
                [format!("part {i}")],
            )
            .unwrap();
            let id = conn.last_insert_rowid();
            let mut v = vec![0.0_f32; embeddings::DIM];
            v[0] = score;
            v[1] = (1.0 - score * score).sqrt();
            let blob: Vec<u8> = v.iter().flat_map(|x| x.to_le_bytes()).collect();
            conn.execute(
                "INSERT INTO gemma2_vectors VALUES (?1, ?2)",
                params![id, blob],
            )
            .unwrap();
        }
        let hits = ranked_hits(&conn, "concept", &query, 2).unwrap();
        assert_eq!(
            hits.iter().map(|h| h.snippet.as_str()).collect::<Vec<_>>(),
            ["part 1", "part 2"]
        );
        let selected = &hits[0];
        assert_eq!(
            file_preview(
                &conn,
                selected.chunk_id,
                &selected.path,
                None,
                None,
                selected.page_number,
                None,
                ""
            )
            .unwrap()
            .content,
            selected.snippet
        );
    }

    #[test]
    fn keyword_search_works_without_the_model_and_highlights_exact_tokens() {
        let conn = fixture();
        add_chunk(
            &conn,
            "Deploy failed with ERR_4021 on the build server",
            None,
        );
        add_chunk(
            &conn,
            "Quarterly invoice summary for the finance team",
            None,
        );
        let hits = search(&conn, "err_4021", 5).unwrap();
        assert_eq!(hits.len(), 1);
        assert!(
            hits[0].snippet.contains("⟦ERR_4021⟧"),
            "{}",
            hits[0].snippet
        );
        // Prefix match on the word still being typed, and FTS syntax is inert.
        assert_eq!(search(&conn, "quarter", 5).unwrap().len(), 1);
        assert!(search(&conn, "\"\" OR -NEAR(", 5).is_ok());
    }

    #[test]
    fn fusion_ranks_a_passage_both_retrievers_agree_on_first() {
        let conn = fixture();
        let semantic_only = add_chunk(&conn, "how to fix a dripping tap", Some(0.95));
        let both = add_chunk(&conn, "replace the washer in the faucet", Some(0.9));
        let keyword_only = add_chunk(&conn, "washer and dryer manual", None);
        let mut query = vec![0.0_f32; embeddings::DIM];
        query[0] = 1.0;
        let hits = ranked_hits(&conn, "washer", &query, 3).unwrap();
        let ids: Vec<_> = hits.iter().map(|h| h.chunk_id.unwrap()).collect();
        assert_eq!(ids[0], both);
        assert!(ids.contains(&semantic_only) && ids.contains(&keyword_only));
    }

    #[test]
    fn keyword_index_follows_reindexing() {
        let conn = fixture();
        add_chunk(&conn, "alpha", None);
        assert_eq!(search(&conn, "alpha", 5).unwrap().len(), 1);
        conn.execute("DELETE FROM chunks WHERE document_id = 1", [])
            .unwrap();
        add_chunk(&conn, "beta", None);
        assert!(search(&conn, "alpha", 5).unwrap().is_empty());
        assert_eq!(search(&conn, "beta", 5).unwrap().len(), 1);
    }
}
