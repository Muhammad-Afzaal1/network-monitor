use sysinfo::Networks;
use mac_address::get_mac_address;
use crate::models::NetworkInfo;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn get_network_info()-> Result<NetworkInfo, Box<dyn std::error::Error>>{
    let networks = Networks::new_with_refreshed_list();

    let mut transmitted = 0;
    let mut received = 0;

    for (_interface_name, network) in &networks {
        transmitted += network.total_transmitted();
        received += network.total_received();
    }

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
        timestamp
    })
}