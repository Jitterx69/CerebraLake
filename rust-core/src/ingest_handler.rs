// src/ingest_handler.rs
use std::sync::Mutex;
use lazy_static::lazy_static;
use std::fs::OpenOptions;
use std::io::{Write, BufWriter};
use chrono::Utc;
use flate2::write::GzEncoder;
use flate2::Compression;
use tracing::info;
use axum::Json;
use serde::Deserialize;

use crate::metrics;
use crate::config::AppConfig;

#[derive(Debug, Clone, Deserialize)]
pub struct IngestPayload {
    pub src: String,
    pub ts: Option<String>,
    pub dt: Option<String>,
}

lazy_static! {
    pub static ref CONFIG: Mutex<Option<AppConfig>> = Mutex::new(None);
    static ref BATCH: Mutex<Vec<IngestPayload>> = Mutex::new(Vec::new());
}

/// Set the shared configuration globally
pub fn set_config(cfg: AppConfig) {
    let mut c = CONFIG.lock().unwrap();
    *c = Some(cfg);
    info!("Config set: {:?}", c.as_ref().unwrap());
}

/// Flush pending batch to disk (non-async)
pub fn flush_pending_batch() {
    let mut batch = BATCH.lock().unwrap();
    if batch.is_empty() {
        return;
    }
    let records = batch.clone();
    batch.clear();

    if let Err(e) = write_batch(records) {
        eprintln!("Failed to flush batch: {}", e);
    }
}

/// Handle ingestion POST requests
pub async fn ingest_handler(Json(payload): Json<Vec<IngestPayload>>) -> &'static str {
    {
        let mut batch = BATCH.lock().unwrap();
        batch.extend(payload);
        if batch.len()
            >= CONFIG
            .lock()
            .unwrap()
            .as_ref()
            .unwrap()
            .storage
            .batch_size
        {
            let records = batch.clone();
            batch.clear();
            if let Err(e) = write_batch(records) {
                eprintln!("Batch write failed: {}", e);
            }
        }
    }
    "ok"
}

/// Write gzipped log files with records
fn write_batch(records: Vec<IngestPayload>) -> std::io::Result<()> {
    let cfg_guard = CONFIG.lock().unwrap();
    let cfg = cfg_guard.as_ref().expect("Config not set");

    let today = Utc::now().format("%Y%m%d").to_string();
    let filename = format!("{}/ingest_{}.jsonl.gz", cfg.storage.path, today);

    let file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&filename)?;
    let enc = GzEncoder::new(file, Compression::default());
    let mut writer = BufWriter::new(enc);

    let total = records.len();
    let mut bytes_written = 0;
    for record in &records {
        let json_record = serde_json::json!({
            "received_at": Utc::now().to_rfc3339(),
            "src": record.src,
            "ts": record.ts,
            "dt": record.dt
        });
        let line = serde_json::to_string(&json_record)?;
        bytes_written += line.len() as u64 + 1;
        writeln!(writer, "{}", line)?;
    }
    writer.flush()?;

    metrics::add_records(total as u64, bytes_written);
    info!("wrote {} records ({} bytes)", total, bytes_written);
    Ok(())
}
