use serde_json::Value;
use std::fs::File;
use std::io::{BufRead, BufReader};
use tracing::info;

// simple heuristic-based predictor
pub fn predict_next_src(log_path: &str) -> Option<String> {
    let file = File::open(log_path).ok()?;
    let reader = BufReader::new(file);
    let mut counts = std::collections::HashMap::new();

    for line in reader.lines().flatten() {
        if let Ok(v) = serde_json::from_str::<Value>(&line) {
            if let Some(src) = v.get("src").and_then(|s| s.as_str()) {
                *counts.entry(src.to_string()).or_insert(0) += 1;
            }
        }
    }

    if counts.is_empty() {
        info!("not enough logs for ML training");
        return None;
    }

    let (pred, _) = counts.iter().max_by_key(|e| e.1)?;
    Some(pred.clone())
}
