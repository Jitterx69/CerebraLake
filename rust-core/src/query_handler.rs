use axum::{extract::Query, Json};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, OpenOptions},
    io::{BufRead, BufReader, Write},
};
use flate2::read::GzDecoder;
use chrono::DateTime;
use serde_json::Value;
use tracing::info;

// qry params
#[derive(Debug, Deserialize)]
pub struct QueryParams {
    pub src: Option<String>,
    pub since: Option<String>, // ISO8601
    pub until: Option<String>, // ISO8601
}

// qry resp
#[derive(Debug, Serialize)]
pub struct QueryResponse {
    pub records: Vec<Value>,
}

// main qry handler
pub async fn query_handler(Query(params): Query<QueryParams>) -> Json<QueryResponse> {
    let mut results: Vec<Value> = Vec::new();

    // scan cwd for .gz
    let read_dir = match fs::read_dir(".") {
        Ok(rd) => rd,
        Err(e) => {
            info!("dir read fail: {}", e);
            return Json(QueryResponse { records: results });
        }
    };

    for entry in read_dir.flatten() {
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("gz") {
            continue;
        }

        let file = match fs::File::open(&path) {
            Ok(f) => f,
            Err(_) => continue,
        };

        let dec = GzDecoder::new(file);
        let reader = BufReader::new(dec);

        for line in reader.lines().flatten() {
            let json: Value = match serde_json::from_str(&line) {
                Ok(v) => v,
                Err(_) => continue,
            };

            // src filter
            if let Some(src) = &params.src {
                if json.get("src").and_then(|s| s.as_str()) != Some(src.as_str()) {
                    continue;
                }
            }

            // time range filter
            if let (Some(since), Some(until)) = (&params.since, &params.until) {
                if let (Ok(since_dt), Ok(until_dt)) = (
                    DateTime::parse_from_rfc3339(since),
                    DateTime::parse_from_rfc3339(until),
                ) {
                    if let Some(ts_str) = json.get("received_at").and_then(|t| t.as_str()) {
                        if let Ok(rec_dt) = DateTime::parse_from_rfc3339(ts_str) {
                            if rec_dt < since_dt || rec_dt > until_dt {
                                continue;
                            }
                        }
                    }
                }
            }

            results.push(json);
        }
    }

    // log qry usage
    log_query(&params);

    info!("query result: {} records", results.len());
    Json(QueryResponse { records: results })
}

// log qry params -> query_log.jsonl
fn log_query(params: &QueryParams) {
    let file = OpenOptions::new().create(true).append(true).open("query_log.jsonl");
    if let Ok(mut f) = file {
        let record = serde_json::json!({
            "ts": chrono::Utc::now().to_rfc3339(),
            "src": params.src,
            "since": params.since,
            "until": params.until
        });
        let _ = writeln!(f, "{}", serde_json::to_string(&record).unwrap());
    }
}
