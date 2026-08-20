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

