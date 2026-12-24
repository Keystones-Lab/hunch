//! The Activity page.

use crate::activity::{self, ActivityEvent};
use crate::database::Db;
use tauri::State;

#[tauri::command]
pub fn get_recent_activity(db: State<'_, Db>) -> Result<Vec<ActivityEvent>, String> {
    let conn = db.lock().map_err(|e| e.to_string())?;
    activity::recent_activity(&conn, 12).map_err(|e| e.to_string())
}
