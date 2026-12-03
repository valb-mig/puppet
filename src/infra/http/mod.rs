mod activity;
mod assets;
mod chat;
mod control;
mod images;
mod puppets;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::routing::{get, post};
use tokio::net::TcpListener;
use tower_http::compression::CompressionLayer;

use crate::core::agent::Agent;
use crate::core::source::Source;

const UPLOAD: usize = 24 * 1024 * 1024;

#[derive(Clone)]
pub struct App {
    source: Arc<dyn Source>,
    agent: Arc<dyn Agent>,
    seen: Arc<Mutex<HashMap<String, Instant>>>,
}

pub async fn serve(source: Arc<dyn Source>, agent: Arc<dyn Agent>, port: u16) -> std::io::Result<()> {
    let app = Router::new()
        .route("/api/puppets", get(puppets::list).post(control::create))
        .route("/api/puppets/{id}", get(chat::page).delete(control::delete))
        .route("/api/puppets/{id}/prompt", post(control::prompt).layer(DefaultBodyLimit::max(UPLOAD)))
        .route("/api/puppets/{id}/stop", post(control::stop))
        .route("/api/puppets/{id}/asks/{key}", post(control::answer))
        .route("/api/puppets/{id}/images/{key}", get(images::image))
        .fallback(assets::file)
        .layer(CompressionLayer::new())
        .with_state(App { source, agent, seen: Arc::default() });
    let listener = TcpListener::bind(("127.0.0.1", port)).await?;
    axum::serve(listener, app).await
}
