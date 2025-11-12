use std::{
    collections::HashMap,
    fs::File,
    io::{BufRead, BufReader},
};
use serde_json::Value;
use tracing::info;

use crate::predictor::predict_next_src;
use crate::cache_manager::sync_hot_src;

// main optimizer fn called from main.rs
pub async fn run_optimizer() -> std::io::Result<()> {
    let log_path = "query_log.jsonl";

    // try ML prediction first
    if let Some(predicted) = predict_next_src(log_path) {
        info!("ml predicted hot src: {}", predicted);
        if let Err(e) = sync_hot_src(&predicted).await {
            info!("S3 sync failed for {}: {}", predicted, e);
        }
        return Ok(());
    }

    // fallback to freq analysis
    let file = match File::open(log_path) {
        Ok(f) => f,
        Err(_) => {
            info!("no query log found for optimize");
            return Ok(());
        }
    };

    let mut counts: HashMap<String, usize> = HashMap::new();
    let reader = BufReader::new(file);

    for line in reader.lines().flatten() {
        if let Ok(v) = serde_json::from_str::<Value>(&line) {
            if let Some(src) = v.get("src").and_then(|s| s.as_str()) {
                *counts.entry(src.to_string()).or_insert(0) += 1;
            }
        }
    }

    let top_src = counts.iter().max_by_key(|&(_, c)| c);
    match top_src {
        Some((src, _count)) => {
            info!("fallback optimize: hot src {}", src);
            if let Err(e) = sync_hot_src(src).await {
                info!("S3 sync failed for {}: {}", src, e);
            }
        }
        None => info!("no frequent src found"),
    }

    Ok(())
}
