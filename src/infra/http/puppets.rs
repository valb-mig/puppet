use std::time::UNIX_EPOCH;

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use serde::Serialize;

use super::App;
use crate::core::puppet::{Puppet, State as Activity};

#[derive(Serialize)]
pub struct View {
    id: String,
    title: String,
    cwd: String,
    updated: u64,
    state: &'static str,
    ours: bool,
}

impl View {
    fn new(puppet: Puppet, ours: bool) -> Self {
        let updated = puppet.updated.duration_since(UNIX_EPOCH).map_or(0, |since| since.as_millis() as u64);
        let state = match puppet.state {
            Activity::Stopped => "stopped",
            Activity::Idle => "idle",
            Activity::Busy => "busy",
        };
        Self { id: puppet.id, title: puppet.title, cwd: puppet.cwd, updated, state, ours }
    }
}

pub async fn list(State(app): State<App>) -> Result<Json<Vec<View>>, StatusCode> {
    tokio::task::spawn_blocking(move || {
        app.source.all().into_iter().map(|puppet| {
            let ours = app.agent.owns(&puppet.id);
            View::new(puppet, ours)
        })
        .collect()
    })
    .await
    .map(Json)
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}
