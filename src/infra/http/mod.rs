mod assets;
mod chat;
mod control;
mod puppets;

use std::sync::Arc;

use axum::Router;
use axum::routing::{get, post};
use tokio::net::TcpListener;

use crate::core::agent::Agent;
use crate::core::source::Source;

#[derive(Clone)]
pub struct App {
    source: Arc<dyn Source>,
    agent: Arc<dyn Agent>,
}

pub async fn serve(source: Arc<dyn Source>, agent: Arc<dyn Agent>, port: u16) -> std::io::Result<()> {
    let app = Router::new()
        .route("/api/puppets", get(puppets::list).post(control::create))
        .route("/api/puppets/{id}", get(chat::page))
        .route("/api/puppets/{id}/prompt", post(control::prompt))
        .route("/api/puppets/{id}/stop", post(control::stop))
        .route("/api/puppets/{id}/asks", get(control::asks))
        .route("/api/puppets/{id}/asks/{key}", post(control::answer))
        .fallback(assets::file)
        .with_state(App { source, agent });
    let listener = TcpListener::bind(("127.0.0.1", port)).await?;
    axum::serve(listener, app).await
}
