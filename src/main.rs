use axum::{
    routing::get,
    Router,
    Json,
};
use serde::Serialize;
use std::net::SocketAddr;

/// Health check response type

#[derive(Serialize)]
struct HealthResponse {
    status: String,
}

/// GET /health endpoint
async fn health_check() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "Ok".to_string(),
    })
}

/// Root endpoint 
async fn root() -> &'static str {
    "welcome to stage 1 of the Rust API"
}

#[tokio::main]
async fn main() {
    // Build routes
    let app = Router::new()
        .route("/", get(root))
        .route("/health", get(health_check));

    // Server address
    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));

    println!("server running at http://{}/", addr);

    // Run Server
    //tokio::net::windows::named_pipe::PipeEnd::bind(&addr)
    axum::Server::bind(&addr)
        .serve(app.into_make_service())
        .await
        .unwrap();
}

