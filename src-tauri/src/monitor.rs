use std::thread;
use std::time::{Duration, Instant};

use tauri::{AppHandle, Emitter};

use crate::database;
use crate::models::SpeedInfo;
use crate::network;

/// How often the live speed is sampled and pushed to the UI.
const SPEED_INTERVAL: Duration = Duration::from_millis(1000);
/// Smoothing factor for the live speed (0..1). Lower = smoother/slower to react.
const SPEED_ALPHA: f64 = 0.35;
/// Id of the tray icon whose tooltip shows the live speed.
const TRAY_ID: &str = "speed-tray";

pub fn start_monitor(app: AppHandle) {
    let speed_app = app.clone();

    // Periodic usage accounting (cumulative totals -> daily/weekly/monthly).
    thread::spawn(move || {
        loop {
            println!("Collecting network information...");

            match network::get_network_info() {
                Ok(network_info) => {
                    println!(
                        "MAC: {} | RX: {} | TX: {}",
                        network_info.mac,
                        network_info.received,
                        network_info.transmitted
                    );

                    if let Err(error) = database::process_network_info(&app, &network_info) {
                        eprintln!("Database processing error: {}", error);
                    }
                }

                Err(error) => {
                    eprintln!("Network monitoring error: {}", error);
                }
            }

            thread::sleep(Duration::from_secs(60));
        }
    });

    // Live speed: sample the OS cumulative counters and emit the delta/sec.
    // This only reads system counters, it never sends or receives any traffic.
    thread::spawn(move || {
        let mut last: Option<(u64, u64, Instant)> = None;
        let mut smooth_down = 0.0f64;
        let mut smooth_up = 0.0f64;

        loop {
            if let Ok(info) = network::get_network_info() {
                let now = Instant::now();

                if let Some((prev_rx, prev_tx, prev_time)) = last {
                    let dt = now.duration_since(prev_time).as_secs_f64();
                    if dt > 0.0 {
                        let down = (info.received.saturating_sub(prev_rx) as f64) / dt;
                        let up = (info.transmitted.saturating_sub(prev_tx) as f64) / dt;

                        smooth_down = SPEED_ALPHA * down + (1.0 - SPEED_ALPHA) * smooth_down;
                        smooth_up = SPEED_ALPHA * up + (1.0 - SPEED_ALPHA) * smooth_up;

                        let speed = SpeedInfo {
                            download_speed: smooth_down.max(0.0),
                            upload_speed: smooth_up.max(0.0),
                        };
                        let _ = speed_app.emit("speed-update", speed);

                        // Mirror the speed into the taskbar tray tooltip so it is
                        // visible at a glance next to the system network icons.
                        if let Some(tray) = speed_app.tray_by_id(TRAY_ID) {
                            let tip = format!(
                                "↓ {}  ↑ {}",
                                human_bytes(smooth_down),
                                human_bytes(smooth_up)
                            );
                            let _ = tray.set_tooltip(Some(&tip));
                        }
                    }
                }

                last = Some((info.received, info.transmitted, now));
            }

            thread::sleep(SPEED_INTERVAL);
        }
    });
}

/// Format a byte count (can be fractional, e.g. bytes/sec) as a short
/// human-readable string like "12.3 MB" or "840 B". Mirrors the JS helper.
fn human_bytes(bytes: f64) -> String {
    if !bytes.is_finite() || bytes <= 0.0 {
        return "0 B".to_string();
    }
    let units = ["B", "KB", "MB", "GB", "TB"];
    let exp = (bytes.ln() / 1024.0_f64.ln()).floor() as i32;
    let exp = exp.clamp(0, units.len() as i32 - 1);
    let value = bytes / 1024.0_f64.powi(exp);
    let decimals = if value < 10.0 && exp > 0 { 1 } else { 0 };
    format!("{:.*} {}", decimals, value, units[exp as usize])
}
