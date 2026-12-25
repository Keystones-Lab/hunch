//! Where Hunch keeps its data.

use std::path::PathBuf;
use tauri::Manager;

/// Where this copy keeps its index, settings and focus history.
///
/// `HUNCH_DATA_DIR` overrides it. Development builds use a `dev` folder of their
/// own, so `npm run tauri dev` starts with an empty index and never reads or
/// changes the data of an installed Hunch.
pub fn data_dir(app: &tauri::App) -> Result<PathBuf, tauri::Error> {
    if let Some(dir) = std::env::var_os("HUNCH_DATA_DIR") {
        return Ok(PathBuf::from(dir));
    }
    let dir = app.path().app_local_data_dir()?;
    Ok(if cfg!(debug_assertions) {
        dir.join("dev")
    } else {
        dir
    })
}

/// The index's path, for work that opens its own connection.
pub fn database_path(app: &tauri::AppHandle) -> PathBuf {
    app.state::<PathBuf>().inner().clone()
}
