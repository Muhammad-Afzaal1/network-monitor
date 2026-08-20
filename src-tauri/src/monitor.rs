use std::thread;
use std::time::Duration;

use tauri::AppHandle;

use crate::database;
use crate::network;

pub fn start_monitor(app: AppHandle) {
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

                    if let Err(error) =
                        database::process_network_info(
                            &app,
                            &network_info,
                        )
                    {
                        eprintln!(
                            "Database processing error: {}",
                            error
                        );
                    }
                }

                Err(error) => {
                    eprintln!(
                        "Network monitoring error: {}",
                        error
                    );
                }
            }

            thread::sleep(Duration::from_secs(60));
        }
    });
}