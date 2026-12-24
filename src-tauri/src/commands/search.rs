//! Searching, previewing and opening files.

use crate::app::paths::database_path;
use crate::database;
use crate::platform::open::open_document;
use crate::search::{self, FilePreview, SearchHit};
use tauri_plugin_opener::OpenerExt;

#[tauri::command]
pub async fn search_files(app: tauri::AppHandle, query: String) -> Result<Vec<SearchHit>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let conn = database::open_connection(&database_path(&app)).map_err(|e| e.to_string())?;
        search::search(&conn, &query, 40)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn preview_file(
    app: tauri::AppHandle,
    chunk_id: Option<i64>,
    path: String,
    line_start: Option<i64>,
    line_end: Option<i64>,
    page_number: Option<i64>,
    slide_number: Option<i64>,
    query: Option<String>,
) -> Result<FilePreview, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let conn = database::open_connection(&database_path(&app)).map_err(|e| e.to_string())?;
        search::file_preview(
            &conn,
            chunk_id,
            &path,
            line_start,
            line_end,
            page_number,
            slide_number,
            query.as_deref().unwrap_or(""),
        )
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn open_path(
    app: tauri::AppHandle,
    path: String,
    page_number: Option<i64>,
) -> Result<(), String> {
    if page_number.is_some() {
        if open_document(&path, page_number).is_ok() {
            return Ok(());
        }
    }
    app.opener()
        .open_path(path, None::<&str>)
        .map_err(|e| e.to_string())
}
