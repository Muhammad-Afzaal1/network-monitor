mod commands;
mod database;
mod models;
mod monitor;
mod network;

use std::sync::OnceLock;
use tauri::{plugin::PluginHandle, Wry};

/// Handle to the native Android plugin that reads device traffic counters via
/// `android.net.TrafficStats`. Only set on Android; used by `network.rs`.
#[allow(dead_code)]
pub(crate) static TRAFFIC_HANDLE: OnceLock<PluginHandle<Wry>> = OnceLock::new();

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Native plugin that, on Android, exposes `get_traffic_totals` (TrafficStats).
    // On desktop its setup is a no-op.
    let traffic_plugin = tauri::plugin::Builder::<Wry>::new("network-monitor-native")
        .setup(|_app, _api| {
            #[cfg(target_os = "android")]
            {
                let handle =
                    _api.register_android_plugin("com.afzaa.network_monitor", "NetworkMonitorPlugin")?;
                TRAFFIC_HANDLE.set(handle).ok();
            }
            Ok(())
        })
        .build();

    #[allow(unused_mut)]
    let mut builder = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(traffic_plugin)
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
        .invoke_handler(tauri::generate_handler![
            commands::get_usage_summary,
            commands::get_daily_usage
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
