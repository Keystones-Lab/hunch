//! Running the indexer in the background and telling the windows how it is going.

use crate::indexer::{self, watcher, IndexProgress, IndexReport};
use crate::{app::paths::database_path, app::tray, database, settings};
use serde::Serialize;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tauri::{Emitter, Manager};

#[derive(Default)]
pub struct IndexingFlag {
    running: AtomicBool,
    /// Another run was asked for while one was running: start it when that ends.
    again: AtomicBool,
}

#[derive(Serialize, Clone)]
pub struct IndexState {
    running: bool,
    paused: bool,
    watching: bool,
}

#[derive(Serialize, Clone)]
struct IndexDoneEvent {
    ok: bool,
    indexed: usize,
    skipped: usize,
    scanned: usize,
    roots: Vec<String>,
    error: Option<String>,
}

pub fn index_state_of(app: &tauri::AppHandle) -> IndexState {
    IndexState {
        running: app
            .state::<Arc<IndexingFlag>>()
            .running
            .load(Ordering::SeqCst),
        paused: indexer::PAUSED.load(Ordering::SeqCst),
        watching: watcher::is_watching(),
    }
}

/// Tell the windows and the tray that indexing started, stopped, paused or resumed.
pub fn emit_index_state(app: &tauri::AppHandle) {
    let state = index_state_of(app);
    tray::set_paused(app, state.paused);
    let _ = app.emit("index-state", state);
}

/// Watch the chosen folders (or stop, if watching is off) and report changes.
pub fn restart_watcher(app: &tauri::AppHandle, settings: &settings::Settings) {
    let handle = app.clone();
    let on_update: watcher::OnUpdate = Box::new(move |result| {
        let _ = handle.emit("index-updated", (result.indexed, result.removed));
    });
    if let Err(error) = watcher::restart(&database_path(app), settings, on_update) {
        eprintln!("Could not watch folders: {error}");
    }
    emit_index_state(app);
}

/// Index every chosen folder on a background thread. The windows follow along
/// through `index-state`, `index-progress` and `index-done`.
pub fn spawn_index(app: tauri::AppHandle, flag: Arc<IndexingFlag>) -> Result<(), String> {
    if flag
        .running
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        // Folders changed while indexing: read again once this run ends.
        flag.again.store(true, Ordering::SeqCst);
        return Ok(());
    }
    emit_index_state(&app);

    std::thread::spawn(move || loop {
        indexer::lower_thread_priority();
        let result = (|| -> Result<IndexReport, String> {
            let conn = database::open_connection(app.state::<PathBuf>().inner())
                .map_err(|e| e.to_string())?;
            indexer::index_machine_with_progress(&conn, |progress: IndexProgress| {
                let _ = app.emit("index-progress", progress);
            })
        })();

        let again = flag.again.swap(false, Ordering::SeqCst);
        if !again {
            flag.running.store(false, Ordering::SeqCst);
            emit_index_state(&app);
        }
        match result {
            Ok(report) => {
                println!(
                    "Index update: {} new/changed, {} unchanged, {} scanned across {} roots",
                    report.indexed,
                    report.skipped,
                    report.scanned,
                    report.roots.len()
                );
                let _ = app.emit(
                    "index-done",
                    IndexDoneEvent {
                        ok: true,
                        indexed: report.indexed,
                        skipped: report.skipped,
                        scanned: report.scanned,
                        roots: report.roots,
                        error: [
                            report.notice,
                            report.first_error.map(|e| {
                                format!("{} files failed. First error: {e}", report.failed)
                            }),
                        ]
                        .into_iter()
                        .flatten()
                        .reduce(|a, b| {
                            format!(
                                "{a}
{b}"
                            )
                        }),
                    },
                );
            }
            Err(err) => {
                eprintln!("Index failed: {err}");
                let _ = app.emit(
                    "index-done",
                    IndexDoneEvent {
                        ok: false,
                        indexed: 0,
                        skipped: 0,
                        scanned: 0,
                        roots: vec![],
                        error: Some(err),
                    },
                );
            }
        }
        if !again {
            // After the first index, start watching so the index stays current.
            if !watcher::is_watching() {
                if let Ok(conn) = database::open_connection(&database_path(&app)) {
                    let settings = settings::load(&conn);
                    if settings.watch {
                        restart_watcher(&app, &settings);
                    }
                }
            }
            break;
        }
    });

    Ok(())
}
