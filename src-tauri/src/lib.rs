//! Hunch's backend. `run` starts the app; the work is in the modules:
//!
//! - `commands`   what the UI can ask for (the only entry points from React)
//! - `app`        windows, tray, shortcuts and background jobs
//! - `indexer`    files on disk → passages in the database
//! - `search`     a query → ranked results and previews
//! - `embeddings` the AI model
//! - `platform`   what Hunch asks of Windows: OCR, video frames, pasting
//! - `database`, `settings`, `activity`   what is stored
//!
//! `docs/ARCHITECTURE.md` follows a file and a search through them.

mod activity;
mod app;
mod commands;
mod database;
mod embeddings;
mod indexer;
mod platform;
mod search;
mod settings;
#[cfg(test)]
mod test_support;

use app::index_jobs::{self, IndexingFlag};
use app::{paths, shortcuts, tray};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tauri::Manager;

pub use platform::winmedia::run_pdf_helper;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default();
    // Starting Hunch again shows the running one instead of a second copy.
    // Development builds skip this, so they run next to an installed Hunch.
    #[cfg(not(debug_assertions))]
    let builder = builder.plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
        tray::show_main(app)
    }));
    builder
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(Arc::new(IndexingFlag::default()))
        .setup(setup)
        .on_window_event(on_window_event)
        .invoke_handler(tauri::generate_handler![
            commands::system::get_system_info,
            commands::system::get_processes_info,
            commands::activity::get_recent_activity,
            commands::library::get_index_roots,
            commands::library::debug_list_files,
            commands::library::list_documents,
            commands::library::document_count,
            commands::indexing::index_files,
            commands::indexing::index_state,
            commands::indexing::set_paused,
            commands::search::search_files,
            commands::search::preview_file,
            commands::search::open_path,
            commands::spotlight::open_spotlight_window,
            commands::spotlight::hide_spotlight,
            commands::spotlight::resize_spotlight,
            commands::spotlight::paste_hit,
            commands::ai::semantic_status,
            commands::ai::start_semantic,
            commands::ai::setup_ai,
            commands::ai::cancel_ai_setup,
            commands::settings::get_settings,
            commands::settings::save_settings,
            commands::settings::pick_folder,
            commands::app::app_info,
            commands::app::set_autostart,
            commands::app::quit_app
        ])
        .run(tauri::generate_context!())
        .expect("Error while running tauri application")
}

fn setup(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let path = paths::data_dir(app)?.join("hunch.db");
    let conn = database::init(&path, &earlier_databases(app)?)?;
    let settings = settings::load(&conn);
    let documents: i64 = conn
        .query_row("SELECT COUNT(*) FROM documents", [], |r| r.get(0))
        .unwrap_or(0);
    app.manage(path);

    // Load EmbeddingGemma as soon as Hunch starts, so it is ready by the
    // first search. Until then, search answers from the keyword index.
    // The model is shared by installed and development builds; it holds no
    // personal data. A model downloaded under the old folder is reused.
    embeddings::set_data_dir(
        &app.path().app_local_data_dir()?,
        &[app.path().local_data_dir()?.join("com.hp.files")],
    );
    embeddings::start_in_background();

    // Started by Windows at sign-in: wait in the tray until needed.
    if !std::env::args().any(|arg| arg == "--minimized") {
        if let Some(window) = app.get_webview_window("main") {
            let _ = window.show();
            let _ = window.set_focus();
        }
    }
    tray::create(app.handle())?;

    let db: database::Db = Arc::new(Mutex::new(conn));
    app.manage(db.clone());
    activity::start_tracker(app.handle().clone(), db);

    // Once there is an index, keep it current: watch the folders, and
    // catch up on what changed while Hunch was closed. The first index
    // waits for the user to start it.
    if documents > 0 && settings.watch {
        index_jobs::restart_watcher(app.handle(), &settings);
        let handle = app.handle().clone();
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_secs(20));
            let flag = handle.state::<Arc<IndexingFlag>>().inner().clone();
            let _ = index_jobs::spawn_index(handle, flag);
        });
    }

    #[cfg(desktop)]
    shortcuts::register(app.handle())?;
    Ok(())
}

/// Where earlier installs kept their index, to import on first launch: before
/// 0.1.4 the app's folder was com.hp.files, and before that it was Atlas.
/// Development builds always start empty.
fn earlier_databases(app: &tauri::App) -> tauri::Result<Vec<PathBuf>> {
    if cfg!(debug_assertions) || std::env::var_os("HUNCH_DATA_DIR").is_some() {
        return Ok(Vec::new());
    }
    let local = app.path().local_data_dir()?;
    Ok(vec![
        local.join("com.hp.files").join("hunch.db"),
        app.path().app_local_data_dir()?.join("atlas.db"),
        local.join("com.hp.files").join("atlas.db"),
    ])
}

fn on_window_event(window: &tauri::Window, event: &tauri::WindowEvent) {
    // Closing hides to the tray, so the shortcut and watcher keep working.
    // Quit is in the tray menu.
    if let tauri::WindowEvent::CloseRequested { api, .. } = event {
        if matches!(window.label(), "main" | "spotlight") && window.hide().is_ok() {
            api.prevent_close();
        }
    }
    // Clicking anywhere else puts the search bar away.
    if matches!(event, tauri::WindowEvent::Focused(false)) && window.label() == "spotlight" {
        let _ = window.hide();
    }
}
