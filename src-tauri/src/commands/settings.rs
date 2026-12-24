//! Reading and changing what Hunch indexes.

use crate::app::index_jobs::{restart_watcher, spawn_index, IndexingFlag};
use crate::app::paths::database_path;
use crate::database::{self, Db};
use crate::{indexer, settings};
use std::sync::Arc;
use tauri::{Emitter, Manager, State};

#[tauri::command]
pub fn get_settings(db: State<'_, Db>) -> Result<settings::Settings, String> {
    Ok(settings::load(&*db.lock().map_err(|e| e.to_string())?))
}

/// Save indexing settings and act on them: forget removed folders, rewatch, and
/// read what became searchable.
#[tauri::command]
pub async fn save_settings(
    app: tauri::AppHandle,
    settings: settings::Settings,
) -> Result<settings::Settings, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let conn = database::open_connection(&database_path(&app)).map_err(|e| e.to_string())?;
        let old = settings::load(&conn);
        let new = settings::save(&conn, settings)?;
        let same = |a: &str, b: &str| a.eq_ignore_ascii_case(b);
        for root in old
            .roots
            .iter()
            .filter(|r| !new.roots.iter().any(|n| same(n, r)))
        {
            let _ = indexer::remove_under(&conn, root);
        }
        let added_root = new
            .roots
            .iter()
            .any(|r| !old.roots.iter().any(|o| same(o, r)));
        let excludes_changed = old.excludes != new.excludes;
        if excludes_changed {
            let _ = indexer::forget_skipped(&conn, &new);
        }
        if old.roots != new.roots || old.watch != new.watch || excludes_changed {
            restart_watcher(&app, &new);
        }
        let read_more = added_root
            || old.excludes.iter().any(|e| !new.excludes.contains(e))
            || (new.ocr && !old.ocr);
        if read_more {
            let flag = app.state::<Arc<IndexingFlag>>().inner().clone();
            spawn_index(app.clone(), flag)?;
        }
        let _ = app.emit("settings-changed", &new);
        let _ = app.emit("index-updated", (0, 0));
        Ok(new)
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Ask for a folder or drive with the Windows folder picker.
#[tauri::command]
pub async fn pick_folder(app: tauri::AppHandle) -> Option<String> {
    use tauri_plugin_dialog::DialogExt;
    let (send, receive) = std::sync::mpsc::channel();
    app.dialog()
        .file()
        .set_title("Choose a folder for Hunch to read")
        .pick_folder(move |folder| {
            let _ = send.send(
                folder
                    .and_then(|f| f.into_path().ok())
                    .map(|p| p.to_string_lossy().into_owned()),
            );
        });
    tauri::async_runtime::spawn_blocking(move || receive.recv().ok().flatten())
        .await
        .ok()
        .flatten()
}
