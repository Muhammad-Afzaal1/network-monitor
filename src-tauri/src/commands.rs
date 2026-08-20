use rusqlite::Connection;
use tauri::Manager;

use crate::database;
use crate::models::UsageSummary;

#[tauri::command]
pub fn get_usage_summary(
    app: tauri::AppHandle,
) -> Result<UsageSummary, String> {
    let app_data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?;

    let db_path = app_data_dir.join("network_monitor.db");

    let conn = Connection::open(db_path)
        .map_err(|e| e.to_string())?;

    database::get_usage_summary_from_connection(&conn)
        .map_err(|e| e.to_string())
}