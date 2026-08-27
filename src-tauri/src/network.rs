use sysinfo::Networks;
use mac_address::get_mac_address;
use crate::models::NetworkInfo;
use tauri::{AppHandle, Wry};
use std::time::{SystemTime, UNIX_EPOCH};

pub fn get_network_info(app: &AppHandle<Wry>) -> Result<NetworkInfo, Box<dyn std::error::Error>> {
    let (received, transmitted) = get_totals(app)?;

    let mac = get_mac_address()?
        .map(|mac| mac.to_string())
        .unwrap_or_else(|| "Unknown".to_string());

    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)?
        .as_secs() as i64;

    Ok(NetworkInfo {
        mac,
        transmitted,
        received,
        timestamp,
    })
}

/// Sums `sysinfo` network counters. On desktop this is accurate; on Android
/// unprivileged apps cannot read `/proc/net/dev`, so it returns 0 (used only
/// as a graceful fallback there).
fn sysinfo_totals() -> (u64, u64) {
    let networks = Networks::new_with_refreshed_list();
    let mut transmitted = 0;
    let mut received = 0;

    for (_interface_name, network) in &networks {
        transmitted += network.total_transmitted();
        received += network.total_received();
    }

    (received, transmitted)
}

#[cfg(target_os = "android")]
fn get_totals(_app: &AppHandle<Wry>) -> Result<(u64, u64), Box<dyn std::error::Error>> {
    if let Some(handle) = crate::TRAFFIC_HANDLE.get() {
        #[derive(serde::Deserialize)]
        struct Totals {
            rx: u64,
            tx: u64,
        }

        if let Ok(t) = handle.run_mobile_plugin::<Totals>("get_traffic_totals", ()) {
            return Ok((t.rx, t.tx));
        }
    }

    // Plugin not ready yet (e.g. webview still loading) — fall back to sysinfo.
    Ok(sysinfo_totals())
}

#[cfg(not(target_os = "android"))]
fn get_totals(_app: &AppHandle<Wry>) -> Result<(u64, u64), Box<dyn std::error::Error>> {
    Ok(sysinfo_totals())
}
