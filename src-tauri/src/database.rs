use rusqlite::{params, Connection, Result};
use tauri::Manager;

use crate::models::{NetworkInfo, UsageSummary};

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
    let conn = Connection::open(&db_path)?;

    // Create tables
    conn.execute_batch(
        r#"
        CREATE TABLE IF NOT EXISTS records (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            transmitted INTEGER NOT NULL,
            received INTEGER NOT NULL,
            mac TEXT NOT NULL,
            timestamp TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS usages (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            downloaded INTEGER NOT NULL,
            uploaded INTEGER NOT NULL,
            timestamp TEXT NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_records_timestamp
        ON records(timestamp);

        CREATE INDEX IF NOT EXISTS idx_usages_timestamp
        ON usages(timestamp);
        "#,
    )?;

    println!("SQLite database initialized successfully.");

    Ok(())
}

pub fn process_network_info(
    app: &tauri::AppHandle,
    current: &NetworkInfo,
) -> Result<(), Box<dyn std::error::Error>> {
    let app_data_dir = app.path().app_data_dir()?;
    let db_path = app_data_dir.join("network_monitor.db");

    let conn = Connection::open(db_path)?;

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

    app.emit("usage-updated", &summary)?;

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
