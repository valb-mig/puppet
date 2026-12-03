use std::sync::Arc;
use std::time::UNIX_EPOCH;

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use serde::Serialize;

use crate::core::puppet::Puppet;
use crate::core::source::Source;

#[derive(Serialize)]
pub struct View {
    id: String,
    title: String,
    cwd: String,
    updated: u64,
}

impl From<Puppet> for View {
    fn from(puppet: Puppet) -> Self {
        let updated = puppet.updated.duration_since(UNIX_EPOCH).map_or(0, |since| since.as_millis() as u64);
        Self { id: puppet.id, title: puppet.title, cwd: puppet.cwd, updated }
    }
}

pub async fn list(State(source): State<Arc<dyn Source>>) -> Result<Json<Vec<View>>, StatusCode> {
    tokio::task::spawn_blocking(move || source.all())
        .await
        .map(|all| Json(all.into_iter().map(View::from).collect()))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}
