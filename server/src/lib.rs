use axum::{routing::get, Json, Router};
use serde_json::json;
use std::path::Path;
use tower_http::services::{ServeDir, ServeFile};

pub fn app(static_dir: impl AsRef<Path>) -> Router {
    let static_dir = static_dir.as_ref().to_path_buf();
    let index = static_dir.join("index.html");
    Router::new()
        .route(
            "/health",
            get(|| async { Json(json!({"status":"ok","engine":"micro-ue"})) }),
        )
        .fallback_service(ServeDir::new(static_dir).not_found_service(ServeFile::new(index)))
}
