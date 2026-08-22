use serde::Serialize;

#[derive(Debug, Clone)]
pub struct NetworkInfo {
    pub mac: String,
    pub transmitted: u64,
    pub received: u64,
    pub timestamp: i64
}

#[derive(Debug, Clone, Serialize)]
pub struct UsageSummary {
    pub today_downloaded: i64,
    pub today_uploaded: i64,

    pub week_downloaded: i64,
    pub week_uploaded: i64,

    pub month_downloaded: i64,
    pub month_uploaded: i64,
}

/// Live transfer rate derived purely from OS cumulative counters.
/// `download_speed`/`upload_speed` are bytes per second (smoothed).
#[derive(Debug, Clone, Serialize)]
pub struct SpeedInfo {
    pub download_speed: f64,
    pub upload_speed: f64,
}