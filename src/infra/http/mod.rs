mod assets;
mod chat;
mod puppets;

use std::sync::Arc;

use axum::Router;
use axum::routing::get;
use tokio::net::TcpListener;

use crate::core::source::Source;

pub async fn serve(source: Arc<dyn Source>, port: u16) -> std::io::Result<()> {
    let app = Router::new()
        .route("/api/puppets", get(puppets::list))
        .route("/api/puppets/{id}", get(chat::page))
        .fallback(assets::file)
        .with_state(source);
    let listener = TcpListener::bind(("127.0.0.1", port)).await?;
    axum::serve(listener, app).await
}
