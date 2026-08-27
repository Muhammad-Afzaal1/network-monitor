mod commands;
mod database;
mod models;
mod monitor;
mod network;
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut builder = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            database::initialize_database(app)?;
            monitor::start_monitor(app.handle().clone());
            Ok(())
        });

    // The updater and process plugins are desktop-only (no mobile signing/restart flow).
    #[cfg(desktop)]
    {
        builder = builder
            .plugin(tauri_plugin_updater::Builder::new().build())
            .plugin(tauri_plugin_process::init());
    }

    builder
        .invoke_handler(
            tauri::generate_handler![
                commands::get_usage_summary,
                commands::get_daily_usage
            ]
        )
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
