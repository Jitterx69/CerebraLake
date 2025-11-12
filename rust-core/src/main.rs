mod cache_manager;
mod config;

use axum::{routing::get, Router};
use std::net::SocketAddr;
use tokio::fs;

#[tokio::main]
async fn main() {
    // Pick an available port
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let port = addr.port();

    // Write to active_port.txt
    fs::write("active_port.txt", port.to_string())
        .await
        .expect("Failed to write port file");
    println!("Rust Service running on port {}", port);

    // Serve /active_port
    let app = Router::new().route("/active_port", get(move || async move { port.to_string() }));

    axum::serve(listener, app).await.unwrap();
}
