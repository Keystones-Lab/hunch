//! The search bar's window, and pasting from it.

use crate::app::{paths::database_path, spotlight};
use crate::platform::paste;
use crate::{database, search};

#[tauri::command]
pub fn open_spotlight_window(app: tauri::AppHandle) {
    spotlight::show(&app, spotlight::SpotlightMode::Search);
}

/// Fits the search bar's window to its content.
#[tauri::command]
pub fn resize_spotlight(app: tauri::AppHandle, height: f64) {
    spotlight::resize(&app, height);
}

#[tauri::command]
pub fn hide_spotlight(app: tauri::AppHandle) {
    spotlight::hide(&app);
}

/// Paste a search result into the app that was in front when Spotlight opened:
/// the passage `chunk_id` as text, or the file at `path` as an attachment. Only
/// copies it when there is no such app.
#[tauri::command]
pub async fn paste_hit(
    app: tauri::AppHandle,
    kind: paste::Kind,
    chunk_id: Option<i64>,
    path: String,
) -> Result<paste::Outcome, String> {
    let content = match (kind, chunk_id) {
        (paste::Kind::Text, Some(id)) => {
            let path = database_path(&app);
            tauri::async_runtime::spawn_blocking(move || {
                let conn = database::open_connection(&path).map_err(|e| e.to_string())?;
                search::passage_text(&conn, id)
            })
            .await
            .map_err(|e| e.to_string())??
        }
        (paste::Kind::Text, None) => path,
        (paste::Kind::File, _) => {
            if !std::path::Path::new(&path).is_file() {
                return Err("That file was moved or deleted.".into());
            }
            path
        }
    };
    tauri::async_runtime::spawn_blocking(move || {
        paste::paste(kind, &content, || spotlight::hide(&app))
    })
    .await
    .map_err(|e| e.to_string())?
}
