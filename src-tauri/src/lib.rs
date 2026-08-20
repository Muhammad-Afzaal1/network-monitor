use rusqlite::Connection;
use tauri::Manager;

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
fn my_custom_command()->String{
    "I was invoked from javaScript.".to_string()
}


fn initialize_database(app: &tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    // Get the OS-specific application data directory
    let app_data_dir = app.path().app_data_dir()?;

    // Create the directory if it doesn't exist
    std::fs::create_dir_all(&app_data_dir)?;

    // Database path
    let db_path = app_data_dir.join("network_monitor.db");

    println!("Database path: {:?}", db_path);

    // Open database.
    // If it doesn't exist, SQLite automatically creates it.
    let conn = Connection::open(&db_path)?;

    // Create tables
    conn.execute_batch(
        r#"
        CREATE TABLE IF NOT EXISTS records (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            transmitted INTEGER NOT NULL,
            received INTEGER NOT NULL,
            mac TEXT NOT NULL,
            timestamp TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS usages (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            downloaded INTEGER NOT NULL,
            uploaded INTEGER NOT NULL,
            timestamp TEXT NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_records_timestamp
        ON records(timestamp);

        CREATE INDEX IF NOT EXISTS idx_usages_timestamp
        ON usages(timestamp);
        "#,
    )?;

    println!("SQLite database initialized successfully.");

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            initialize_database(app)?;

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![greet, my_custom_command])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
