//! The app itself: version, shortcuts, start at sign-in, quit.

use crate::app::{autostart, shortcuts};
use crate::embeddings;
use serde::Serialize;

#[derive(Serialize)]
pub struct AppInfo {
    version: String,
    /// Keys of the registered Spotlight shortcut, such as ["Ctrl", "Win", "Space"].
    shortcut: Option<Vec<String>>,
    /// Keys of the registered paste shortcut, such as ["Ctrl", "Shift", "Space"].
    paste_shortcut: Option<Vec<String>>,
    autostart: bool,
    /// Whether the AI model is downloaded.
    ai_installed: bool,
}

#[tauri::command]
pub fn app_info(app: tauri::AppHandle) -> AppInfo {
    AppInfo {
        version: app.package_info().version.to_string(),
        shortcut: shortcuts::search_keys(),
        paste_shortcut: shortcuts::paste_keys(),
        autostart: autostart::enabled(),
        ai_installed: embeddings::installed(),
    }
}

/// Start Hunch minimized when the user signs in to Windows, or stop doing so.
#[tauri::command]
pub fn set_autostart(enabled: bool) -> Result<bool, String> {
    autostart::set(enabled)
}

#[tauri::command]
pub fn quit_app(app: tauri::AppHandle) {
    app.exit(0);
}
