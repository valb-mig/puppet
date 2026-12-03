use std::hash::{DefaultHasher, Hash, Hasher};
use std::time::UNIX_EPOCH;

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde::Serialize;

use super::{App, activity};
use crate::core::puppet::Puppet;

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
        let state = activity::label(puppet.state);
        Self { id: puppet.id, title: puppet.title, cwd: puppet.cwd, updated, state, ours }
    }
}

pub async fn list(State(app): State<App>, headers: HeaderMap) -> Response {
    let built = tokio::task::spawn_blocking(move || {
        let mut views: Vec<View> = app
            .source
            .all()
            .into_iter()
            .map(|puppet| {
                let ours = app.agent.owns(&puppet.id);
                View::new(puppet, ours)
            })
            .collect();
        views.sort_by(|a, b| a.id.cmp(&b.id));
        serde_json::to_vec(&views)
    })
    .await;
    let Ok(Ok(body)) = built else { return StatusCode::INTERNAL_SERVER_ERROR.into_response() };
    let mut hasher = DefaultHasher::new();
    body.hash(&mut hasher);
    let tag = format!("\"{:x}\"", hasher.finish());
    let cache = [(header::ETAG, tag.as_str()), (header::CACHE_CONTROL, "no-cache")];
    if headers.get(header::IF_NONE_MATCH).is_some_and(|value| value.as_bytes() == tag.as_bytes()) {
        return (StatusCode::NOT_MODIFIED, cache).into_response();
    }
    (cache, [(header::CONTENT_TYPE, "application/json")], body).into_response()
}
