//! Turning on AI search and following its progress.

use crate::embeddings;

/// Meaning-search readiness, polled by the UI while the model loads.
#[tauri::command]
pub fn semantic_status() -> embeddings::Status {
    embeddings::status()
}

/// Start loading the AI model again, for example after it failed to load.
#[tauri::command]
pub fn start_semantic() {
    embeddings::start_in_background();
}

/// Turn on AI search: download the model (about 990 MB, once), then load it.
/// The UI follows progress through semantic_status.
#[tauri::command]
pub fn setup_ai() {
    std::thread::spawn(|| {
        if let Err(error) = embeddings::install() {
            eprintln!("AI search setup stopped: {error}");
        }
    });
}

/// Stop the model download. What arrived is kept, so the next try resumes.
#[tauri::command]
pub fn cancel_ai_setup() {
    embeddings::cancel_install();
}
