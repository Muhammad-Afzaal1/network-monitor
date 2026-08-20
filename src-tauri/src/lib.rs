mod commands;
mod database;
mod models;
mod monitor;
mod network;

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
fn my_custom_command()->String{
    "I was invoked from javaScript.".to_string()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            database::initialize_database(app)?;
            monitor::start_monitor(app.handle().clone());
            Ok(())
        })
        .invoke_handler(
            tauri::generate_handler![
                commands::get_usage_summary
            ]
        )
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
