#[derive(Debug, Clone)]
pub struct NetworkInfo {
    pub mac: String,
    pub transmitted: u64,
    pub received: u64,
    pub timestamp: i64
}
#[derive(Debug, Clone)]
pub struct Usage {
    pub downloaded: u64,
    pub uploaded: u64,
    pub timestamp: i64,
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