use std::sync::Arc;
use axum::{Extension, Router, extract::Path};
use axum::http::StatusCode;
use axum::routing::get;
use tower_http::cors::{Any, CorsLayer};
use crate::cache::Cache;
use crate::socket::ws_handler;

mod socket;
mod cache;
mod model;

#[tokio::main]
async fn main() {
    let cache = Cache::new();
    let app = Router::new()
        .route("/send", get(ws_handler))
        .route("/history/{id}",get(history_handler))
        .layer(Extension(Arc::new(cache)))
        .layer(CorsLayer::new().allow_origin(Any));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:4000").await.unwrap();

    axum::serve(listener,app).await.unwrap();
}

async fn history_handler(
    Path(id):Path<String>,
    Extension(cache):Extension<Arc<Cache>>
)->Result<String,StatusCode>{
    match cache.get_data(&id).await {
        Some(code) => Ok(code),
        None => Err(StatusCode::NOT_FOUND)
    }
}