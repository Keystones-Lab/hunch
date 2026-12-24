//! What is in the index.

use crate::database::Db;
use crate::indexer::{self, DocumentsType};
use crate::settings;
use tauri::State;

#[tauri::command]
pub fn list_documents(db: State<'_, Db>, limit: Option<u32>) -> Result<Vec<DocumentsType>, String> {
    let conn = db.lock().map_err(|e| e.to_string())?;
    indexer::list_documents(&conn, i64::from(limit.unwrap_or(400))).map_err(|e| e.to_string())
}

/// How many files are in the index, for the dashboard's welcome screen.
#[tauri::command]
pub fn document_count(db: State<'_, Db>) -> Result<i64, String> {
    let conn = db.lock().map_err(|e| e.to_string())?;
    conn.query_row("SELECT COUNT(*) FROM documents", [], |r| r.get(0))
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_index_roots(db: State<'_, Db>) -> Result<Vec<String>, String> {
    let conn = db.lock().map_err(|e| e.to_string())?;
    Ok(settings::load(&conn).roots)
}

#[tauri::command]
pub fn debug_list_files(db: State<'_, Db>) -> Result<Vec<String>, String> {
    let settings = settings::load(&*db.lock().map_err(|e| e.to_string())?);
    let filter = settings::Filter::new(&settings);
    let mut all = Vec::new();
    for root in settings.roots {
        let mut paths = indexer::list_text_files(&root, &filter)?;
        all.append(&mut paths);
        if all.len() > 200 {
            all.truncate(200);
            break;
        }
    }
    for p in &all {
        println!("file: {p}");
    }
    Ok(all)
}
