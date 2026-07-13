use axum::response::IntoResponse;
use axum::Router;
use axum::routing::get;
use crate::template::{HtmlTemplate, IndexTemplate};

mod template;

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/",get(index_handler));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();

    axum::serve(listener,app).await.unwrap()

}

async fn index_handler() -> impl IntoResponse {
    HtmlTemplate(IndexTemplate{})
}


