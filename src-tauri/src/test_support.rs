//! An in-memory index with one document, for tests.

use crate::embeddings;
use rusqlite::{params, Connection};

pub fn fixture() -> Connection {
    let conn = Connection::open_in_memory().unwrap();
    crate::database::migrate(&conn).unwrap();
    conn.execute(
        "INSERT INTO documents(id, path, name, type) VALUES (1,'notes.rs','notes.rs','rs')",
        [],
    )
    .unwrap();
    conn
}

/// Add a passage to that document. `vector` is its similarity to the first axis.
pub fn add_chunk(conn: &Connection, content: &str, vector: Option<f32>) -> i64 {
    conn.execute(
        "INSERT INTO chunks(document_id, content, line_start, line_end) VALUES (1, ?1, 1, 1)",
        [content],
    )
    .unwrap();
    let id = conn.last_insert_rowid();
    if let Some(score) = vector {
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
    id
}
