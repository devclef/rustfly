use axum::{
    response::Json,
    routing::get,
    Router,
};
use serde_json::{json, Value};

/// Create a simple application for testing
pub async fn create_simple_app() -> Router {
    Router::new()
        .route("/", get(root))
        .route("/health", get(health))
}

async fn root() -> Json<Value> {
    Json(json!({
        "message": "Firefly III Reporting Application Backend",
        "version": "0.1.0",
        "status": "running"
    }))
}

async fn health() -> Json<Value> {
    Json(json!({
        "status": "healthy",
        "timestamp": chrono::Utc::now().to_rfc3339()
    }))
}