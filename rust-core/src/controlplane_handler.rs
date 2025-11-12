use axum::{Json};
use serde::Deserialize;
use serde_json::Value;
use tracing::info;

#[derive(Debug, Deserialize)]
pub struct CPState {
    pub ingested: Option<u64>,
    pub bytes: Option<u64>,
    pub last_optimize: Option<String>,
    pub rust_port: Option<u16>,
    pub java_port: Option<u16>,
    pub pushed_at: Option<String>,
}

pub async fn receive_state(Json(payload): Json<Value>) -> &'static str {
    // parse if needed
    if let Ok(cp) = serde_json::from_value::<CPState>(payload.clone()) {
        if let Some(r) = cp.ingested { crate::metrics::set_records(r); }
        if let Some(b) = cp.bytes { crate::metrics::set_bytes(b); }
        if let Some(lo) = cp.last_optimize { crate::metrics::set_last_optimize(lo); }

        // persist raw payload for audit
        if let Err(e) = crate::metrics::persist_cp_state(&payload) {
            info!("persist cp state failed: {}", e);
        }

        info!("Accepted control-plane state push: ingested={:?} bytes={:?}", cp.ingested, cp.bytes);
        "ok"
    } else {
        info!("Malformed control-plane payload");
        "bad"
    }
}
