//! Starting, pausing and following indexing.

use crate::app::index_jobs::{
    emit_index_state, index_state_of, spawn_index, IndexState, IndexingFlag,
};
use crate::indexer;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use tauri::State;

/// Start machine indexing on a background thread — does not freeze the UI.
#[tauri::command]
pub fn index_files(
    app: tauri::AppHandle,
    flag: State<'_, Arc<IndexingFlag>>,
) -> Result<(), String> {
    spawn_index(app, flag.inner().clone())
}

#[tauri::command]
pub fn index_state(app: tauri::AppHandle) -> IndexState {
    index_state_of(&app)
}

#[tauri::command]
pub fn set_paused(app: tauri::AppHandle, paused: bool) -> IndexState {
    indexer::PAUSED.store(paused, Ordering::SeqCst);
    emit_index_state(&app);
    index_state_of(&app)
}
