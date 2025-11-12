use axum::{
    extract::ws::{WebSocket, WebSocketUpgrade, Message},
    response::IntoResponse,
    routing::get,
    Router,
};
use tokio::sync::broadcast;
use tracing::info;
use futures_util::{SinkExt, StreamExt};
use serde_json::json;

use crate::metrics;

// setup router
pub fn router(tx: broadcast::Sender<String>) -> Router {
    Router::new().route("/ws", get(move |ws: WebSocketUpgrade| ws_handler(ws, tx.clone())))
}

// ws handler
async fn ws_handler(ws: WebSocketUpgrade, tx: broadcast::Sender<String>) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, tx))
}

async fn handle_socket(mut socket: WebSocket, tx: broadcast::Sender<String>) {
    let mut rx = tx.subscribe();
    info!("dashboard client connected");

    while let Ok(msg) = rx.recv().await {
        if socket.send(Message::Text(msg)).await.is_err() {
            break;
        }
    }
}

// periodic publisher
pub async fn start_metrics_publisher(tx: broadcast::Sender<String>) {
    loop {
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
        let stats = json!({
            "ingested": metrics::get_total_records(),
            "bytes": metrics::get_total_bytes(),
            "last_optimize": metrics::get_last_prediction(),
            "health": "ok"
        });
        let _ = tx.send(stats.to_string());
    }
}
