use rusqlite::{params, Connection, Result};
use serde::Serialize;
use tauri::Manager;
use std::path::Path;

use crate::models::{NetworkInfo, UsageSummary};

const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS records (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    transmitted INTEGER NOT NULL,
    received INTEGER NOT NULL,
    mac TEXT NOT NULL,
    timestamp INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS usages (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    downloaded INTEGER NOT NULL,
    uploaded INTEGER NOT NULL,
    timestamp INTEGER NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_records_timestamp
ON records(timestamp);

CREATE INDEX IF NOT EXISTS idx_usages_timestamp
ON usages(timestamp);
"#;

/// Opens a connection with SQLite journaling tuned for a long-running app:
/// WAL allows writes to proceed even while other processes are reading the
/// database, and a busy timeout turns transient lock contention into a wait
/// instead of an immediate error.
pub fn open_connection(db_path: &Path) -> Result<Connection> {
    let conn = Connection::open(db_path)?;
    conn.pragma_update(None, "journal_mode", "WAL")?;
    conn.pragma_update(None, "synchronous", "NORMAL")?;
    conn.pragma_update(None, "busy_timeout", 5_000)?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    Ok(conn)
}

pub fn initialize_database(app: &tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    // Get the OS-specific application data directory
    let app_data_dir = app.path().app_data_dir()?;

    // Create the directory if it doesn't exist
    std::fs::create_dir_all(&app_data_dir)?;

    // Database path
    let db_path = app_data_dir.join("network_monitor.db");

    println!("Database path: {:?}", db_path);

    // Open database.
    // If it doesn't exist, SQLite automatically creates it.
    let conn = open_connection(&db_path)?;

    // Create tables
    conn.execute_batch(SCHEMA)?;

    println!("SQLite database initialized successfully.");

    Ok(())
}

pub fn process_network_info(
    app: &tauri::AppHandle,
    current: &NetworkInfo,
) -> Result<(), Box<dyn std::error::Error>> {
    let app_data_dir = app.path().app_data_dir()?;
    let db_path = app_data_dir.join("network_monitor.db");

    let conn = open_connection(&db_path)?;

    let previous = conn.query_row(
        r#" SELECT transmitted, received, timestamp
        FROM records
        WHERE mac = ?1
        ORDER BY timestamp DESC
        LIMIT 1
        "#,
        params![&current.mac],
        |row|{
            Ok((
                row.get::<_, i64>(0)? as u64,
                row.get::<_, i64>(1)? as u64,
                row.get::<_, i64>(2)?,
            ))
        },
    );

    match previous{
        Ok((previous_transmitted, previous_received, previous_timestamp))=>{
            let uploaded = current
                .transmitted
                .saturating_sub(previous_transmitted);

            let downloaded = current
                .received
                .saturating_sub(previous_received);

            println!(
                "Previous timestamp: {}",
                previous_timestamp
            );

            println!(
                "Downloaded: {} bytes",
                downloaded
            );

            println!(
                "Uploaded: {} bytes",
                uploaded
            );
            // Insert usage
            conn.execute(
                r#"
                INSERT INTO usages (
                    downloaded,
                    uploaded,
                    timestamp
                )
                VALUES (?1, ?2, ?3)
                "#,
                params![
                    downloaded as i64,
                    uploaded as i64,
                    current.timestamp
                ],
            )?;
        }
        Err(rusqlite::Error::QueryReturnedNoRows) => {
            println!(
                "No previous record found for MAC {}",
                current.mac
            );

            println!("First record - inserting only into records.");
        }

        Err(error) => {
            return Err(Box::new(error));
        }
    }
      // Always insert current record
    conn.execute(
        r#"
        INSERT INTO records (
            transmitted,
            received,
            mac,
            timestamp
        )
        VALUES (?1, ?2, ?3, ?4)
        "#,
        params![
            current.transmitted as i64,
            current.received as i64,
            &current.mac,
            current.timestamp
        ],
    )?;

    // Get updated summary
    let summary = get_usage_summary_from_connection(&conn)?;

    // Notify frontend
    use tauri::Emitter;

    if let Err(error) = app.emit("usage-updated", &summary) {
        eprintln!("Failed to emit usage-updated event: {error}");
    }

    Ok(())
}

pub fn get_usage_summary_from_connection(
    conn: &Connection,
) -> Result<UsageSummary> {
    let today_downloaded: i64 = conn.query_row(
        r#"
        SELECT COALESCE(SUM(downloaded), 0)
        FROM usages
        WHERE date(timestamp, 'unixepoch', 'localtime')
              = date('now', 'localtime')
        "#, 
        [],
        |row| row.get(0),
    )?;

    let today_uploaded: i64 = conn.query_row(
        r#"
        SELECT COALESCE(SUM(uploaded), 0)
        FROM usages
        WHERE date(timestamp, 'unixepoch', 'localtime')
              = date('now', 'localtime')
        "#,
        [],
        |row| row.get(0),
    )?;

    let week_downloaded: i64 = conn.query_row(
        r#"
        SELECT COALESCE(SUM(downloaded), 0)
        FROM usages
        WHERE timestamp >= strftime(
            '%s',
            'now',
            'localtime',
            'weekday 1',
            '-7 days'
        )
        "#,
        [],
        |row| row.get(0),
    )?;

    let week_uploaded: i64 = conn.query_row(
        r#"
        SELECT COALESCE(SUM(uploaded), 0)
        FROM usages
        WHERE timestamp >= strftime(
            '%s',
            'now',
            'localtime',
            'weekday 1',
            '-7 days'
        )
        "#,
        [],
        |row| row.get(0),
    )?;

    let month_downloaded: i64 = conn.query_row(
        r#"
        SELECT COALESCE(SUM(downloaded), 0)
        FROM usages
        WHERE strftime(
            '%Y-%m',
            timestamp,
            'unixepoch',
            'localtime'
        )
        =
        strftime('%Y-%m', 'now', 'localtime')
        "#,
        [],
        |row| row.get(0),
    )?;

    let month_uploaded: i64 = conn.query_row(
        r#"
        SELECT COALESCE(SUM(uploaded), 0)
        FROM usages
        WHERE strftime(
            '%Y-%m',
            timestamp,
            'unixepoch',
            'localtime'
        )
        =
        strftime('%Y-%m', 'now', 'localtime')
        "#,
        [],
        |row| row.get(0),
    )?;

    Ok(UsageSummary {
        today_downloaded,
        today_uploaded,
        week_downloaded,
        week_uploaded,
        month_downloaded,
        month_uploaded,
    })
}

#[derive(Debug, Clone, Serialize)]
pub struct DailyUsage {
    pub date: String,
    pub downloaded: i64,
    pub uploaded: i64,
    pub total: i64,
}

/// Daily download/upload totals for the trailing `days` days (including today).
/// Only days with at least one usage sample are returned; the UI can fill the
/// remaining days with zeroes for a contiguous chart.
pub fn get_daily_usage_from_connection(
    conn: &Connection,
    days: u32,
) -> Result<Vec<DailyUsage>> {
    // Window offset: days=8 means today plus the previous 7 days.
    let window_days = (days.max(1) - 1) as i64;

    let mut stmt = conn.prepare(
        r#"
        SELECT date(timestamp, 'unixepoch', 'localtime') AS day,
               COALESCE(SUM(downloaded), 0),
               COALESCE(SUM(uploaded), 0)
        FROM usages
        WHERE timestamp >= strftime(
            '%s', 'now', 'localtime', 'start of day', '-' || ?1 || ' days'
        )
        GROUP BY day
        ORDER BY day ASC
        "#,
    )?;

    let mut rows = stmt.query(params![window_days])?;
    let mut out = Vec::new();
    while let Some(row) = rows.next()? {
        let downloaded: i64 = row.get(1)?;
        let uploaded: i64 = row.get(2)?;
        out.push(DailyUsage {
            date: row.get(0)?,
            downloaded,
            uploaded,
            total: downloaded + uploaded,
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mem_conn() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(SCHEMA).unwrap();
        conn
    }

    /// Runs the exact sample flow: first sample inserts only a record, the
    /// second reads it back (INTEGER timestamp), records a usage delta and
    /// appends another record. This failed before the schema fix.
    #[test]
    fn consecutive_samples_produce_records_and_usages() {
        let conn = mem_conn();
        let mac = "02:1F:05:87:F3:47";

        // First sample: no previous record, only baseline.
        conn.execute(
            "INSERT INTO records (transmitted, received, mac, timestamp) VALUES (?1, ?2, ?3, ?4)",
            params![1_000i64, 2_000i64, mac, 1_750_000_000i64],
        )
        .unwrap();

        // Second sample: previous exists -> prior timestamp must read back as i64.
        let (prev_tx, prev_rx, prev_ts): (i64, i64, i64) = conn
            .query_row(
                "SELECT transmitted, received, timestamp FROM records
                 WHERE mac = ?1 ORDER BY timestamp DESC LIMIT 1",
                params![mac],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .unwrap();
        assert_eq!(prev_ts, 1_750_000_000);

        let uploaded = 2_000u64.saturating_sub(prev_tx as u64) as i64;
        let downloaded = 4_000u64.saturating_sub(prev_rx as u64) as i64;
        conn.execute(
            "INSERT INTO usages (downloaded, uploaded, timestamp) VALUES (?1, ?2, ?3)",
            params![downloaded, uploaded, 1_750_000_060i64],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO records (transmitted, received, mac, timestamp) VALUES (?1, ?2, ?3, ?4)",
            params![2_000i64, 4_000i64, mac, 1_750_000_060i64],
        )
        .unwrap();

        assert_eq!(timestamp_scale(&conn), 1);

        let records: i64 = conn
            .query_row("SELECT COUNT(*) FROM records", [], |row| row.get(0))
            .unwrap();
        let usages: i64 = conn
            .query_row("SELECT COUNT(*) FROM usages", [], |row| row.get(0))
            .unwrap();
        assert_eq!(records, 2);
        assert_eq!(usages, 1);

        let downloaded: i64 = conn
            .query_row("SELECT downloaded FROM usages LIMIT 1", [], |row| row.get(0))
            .unwrap();
        assert_eq!(downloaded, 2_000);
    }

    #[track_caller]
    fn timestamp_scale(conn: &Connection) -> i64 {
        conn.query_row(
            "SELECT COUNT(*) FROM pragma_table_info('records')
             WHERE name = 'timestamp' AND lower(type) = 'integer'",
            [],
            |row| row.get(0),
        )
        .unwrap()
    }
}
