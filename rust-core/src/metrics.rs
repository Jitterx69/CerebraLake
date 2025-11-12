// src/metrics.rs
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use once_cell::sync::Lazy;
use axum::{response::Json};
use serde_json::json;
use tracing::info;
use serde_json::Value;
use chrono::Utc;
use std::io::Write;

/// Atomic counters for totals
static TOTAL_RECORDS: AtomicU64 = AtomicU64::new(0);
static TOTAL_BYTES: AtomicU64 = AtomicU64::new(0);

// Last prediction / last optimize time as an optional string
static LAST_PREDICTION: Lazy<Mutex<Option<String>>> = Lazy::new(|| Mutex::new(None));

/// Increment counters (called from ingest write_batch)
pub fn add_records(records: u64, bytes: u64) {
    TOTAL_RECORDS.fetch_add(records, Ordering::SeqCst);
    TOTAL_BYTES.fetch_add(bytes, Ordering::SeqCst);
}
/// Setters used by control-plane push if needed
pub fn set_records(n: u64) {
    TOTAL_RECORDS.store(n, Ordering::SeqCst);
}

pub fn set_last_optimize(s: String){
    if let Ok(mut guard)=LAST_PREDICTION.lock() {
        *guard = Some(s);
    }
}
pub fn set_bytes(b: u64) {
    TOTAL_BYTES.store(b, Ordering::SeqCst);
}

pub fn set_last_prediction(s: String) {
    if let Ok(mut guard) = LAST_PREDICTION.lock() {
        *guard = Some(s);
    }
}

/// Getters
pub fn get_total_records() -> u64 {
    TOTAL_RECORDS.load(Ordering::SeqCst)
}
pub fn get_total_bytes() -> u64 {
    TOTAL_BYTES.load(Ordering::SeqCst)
}
pub fn get_last_prediction() -> Option<String> {
    LAST_PREDICTION.lock().ok().and_then(|g| g.clone())
}

/// Persist incoming control-plane state (optional audit)
pub fn persist_cp_state(v: &Value) -> std::io::Result<()> {
    let filename = "controlplane_state_log.jsonl";
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(filename)?;
    writeln!(f, "{}", serde_json::to_string(v).unwrap())?;
    Ok(())
}

/// HTTP handler for /metrics (Prometheus-ish JSON)
pub async fn metrics_handler() -> Json<Value> {
    let recs = get_total_records();
    let bytes = get_total_bytes();
    let last = get_last_prediction();
    info!("metrics requested -> {} recs, {} bytes", recs, bytes);

    Json(json!({
        "ingested": recs,
        "bytes": bytes,
        "last_optimize": last,
        "timestamp": Utc::now().to_rfc3339()
    }))
}
