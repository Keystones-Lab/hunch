//! The `documents` table: what is indexed, and forgetting what is gone.

use super::files::{wanted_file, DocumentsType};
use crate::settings::{self, Filter, Settings};
use rusqlite::{params, Connection, OptionalExtension, Result as SqlResult};
use std::path::Path;

/// The indexed files, latest first.
pub fn list_documents(conn: &Connection, limit: i64) -> SqlResult<Vec<DocumentsType>> {
    let mut stmt = conn.prepare(
        "SELECT path, name, type, size, modified_at, indexed_at, hash
         FROM documents
         ORDER BY indexed_at DESC, id DESC
         LIMIT ?1",
    )?;
    let rows = stmt.query_map(params![limit], |row| {
        Ok(DocumentsType {
            path: row.get(0)?,
            name: row.get(1)?,
            file_type: row.get::<_, Option<String>>(2)?.unwrap_or_default(),
            size: row.get::<_, Option<i64>>(3)?.unwrap_or(0),
            modified_at: row.get::<_, Option<String>>(4)?.unwrap_or_default(),
            indexed_at: row.get::<_, Option<String>>(5)?.unwrap_or_default(),
            hash: row.get::<_, Option<String>>(6)?.unwrap_or_default(),
        })
    })?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

/// The fingerprint a file was indexed under, if it is in the index.
pub fn stored_hash(conn: &Connection, path: &str) -> SqlResult<Option<String>> {
    let value: Option<Option<String>> = conn
        .query_row(
            "SELECT hash FROM documents WHERE path = ?1",
            params![path],
            |row| row.get::<_, Option<String>>(0),
        )
        .optional()?;
    Ok(value.flatten().filter(|h| !h.is_empty()))
}

pub fn upsert_document(conn: &Connection, event: &DocumentsType) -> SqlResult<i64> {
    conn.execute(
        "INSERT INTO documents (path, name, type, size, modified_at, indexed_at, hash)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
         ON CONFLICT(path) DO UPDATE SET
           name = excluded.name,
           type = excluded.type,
           size = excluded.size,
           modified_at = excluded.modified_at,
           indexed_at = excluded.indexed_at,
           hash = excluded.hash",
        params![
            event.path,
            event.name,
            event.file_type,
            event.size,
            event.modified_at,
            event.indexed_at,
            event.hash,
        ],
    )?;
    conn.query_row(
        "SELECT id FROM documents WHERE path = ?1",
        params![event.path],
        |row| row.get(0),
    )
}

/// Remove documents at `path` or inside it. Returns how many were removed.
pub fn remove_under(conn: &Connection, path: &str) -> SqlResult<usize> {
    let prefix = format!("{}\\", path.trim_end_matches(['\\', '/']));
    let ids: Vec<i64> = {
        let mut stmt = conn.prepare(
            "SELECT id FROM documents WHERE path = ?1 COLLATE NOCASE OR substr(path, 1, length(?2)) = ?2 COLLATE NOCASE",
        )?;
        let rows = stmt.query_map(params![path, prefix], |r| r.get(0))?;
        rows.collect::<SqlResult<_>>()?
    };
    remove_documents(conn, &ids)?;
    Ok(ids.len())
}

fn remove_documents(conn: &Connection, ids: &[i64]) -> SqlResult<()> {
    if ids.is_empty() {
        return Ok(());
    }
    let tx = conn.unchecked_transaction()?;
    for id in ids {
        tx.execute("DELETE FROM chunks WHERE document_id = ?1", [id])?;
        tx.execute("DELETE FROM documents WHERE id = ?1", [id])?;
    }
    tx.commit()
}

/// Forget documents the scan did not find: deleted or moved files, files in
/// folders that are now skipped, and folders that were removed from the list.
/// A folder that is missing right now (an unplugged drive) keeps its files.
pub fn remove_missing(
    conn: &Connection,
    settings: &Settings,
    filter: &Filter,
    seen: &std::collections::HashSet<String>,
) -> SqlResult<usize> {
    let stored: Vec<(i64, String)> = {
        let mut stmt = conn.prepare("SELECT id, path FROM documents")?;
        let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
        rows.collect::<SqlResult<_>>()?
    };
    let gone: Vec<i64> = stored
        .into_iter()
        .filter(|(_, path)| !seen.contains(path))
        .filter(|(_, path)| {
            let file = Path::new(path);
            match settings::root_of(settings, file) {
                None => true,
                Some(root) if !Path::new(root).is_dir() => false,
                Some(_) => filter.skips_path(file) || !wanted_file(file),
            }
        })
        .map(|(id, _)| id)
        .collect();
    remove_documents(conn, &gone)?;
    Ok(gone.len())
}

/// Forget documents in folders that are now skipped or no longer chosen.
pub fn forget_skipped(conn: &Connection, settings: &Settings) -> SqlResult<usize> {
    let filter = Filter::new(settings);
    let stored: Vec<(i64, String)> = {
        let mut stmt = conn.prepare("SELECT id, path FROM documents")?;
        let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
        rows.collect::<SqlResult<_>>()?
    };
    let gone: Vec<i64> = stored
        .into_iter()
        .filter(|(_, path)| {
            settings::root_of(settings, Path::new(path)).is_none()
                || filter.skips_path(Path::new(path))
        })
        .map(|(id, _)| id)
        .collect();
    remove_documents(conn, &gone)?;
    Ok(gone.len())
}
