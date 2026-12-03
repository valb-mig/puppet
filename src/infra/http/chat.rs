use std::time::{Duration, Instant};

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};

use super::App;
use super::activity;
use super::control::View as AskView;
use crate::core::chat::Entry;

const WAIT: Duration = Duration::from_secs(25);
const STEP: Duration = Duration::from_millis(800);

#[derive(Deserialize)]
pub struct Params {
    from: Option<usize>,
    v: Option<String>,
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum View {
    Prompt { text: String, images: Vec<String> },
    Reply { text: String },
    Tool { name: String, detail: String },
    Media { images: Vec<String> },
}

#[derive(Serialize)]
pub struct Body {
    start: usize,
    entries: Vec<View>,
    state: &'static str,
    ours: bool,
    asks: Vec<AskView>,
    version: String,
}

impl From<Entry> for View {
    fn from(entry: Entry) -> Self {
        match entry {
            Entry::Prompt { text, images } => Self::Prompt { text, images },
            Entry::Reply(text) => Self::Reply { text },
            Entry::Tool { name, detail } => Self::Tool { name, detail },
            Entry::Media(images) => Self::Media { images },
        }
    }
}

async fn read(app: App, id: String, from: Option<usize>) -> Result<Body, StatusCode> {
    tokio::task::spawn_blocking(move || {
        let page = app.source.page(&id, from)?;
        let state = activity::label(app.source.state(&id));
        let ours = app.agent.owns(&id);
        let pending = app.agent.asks(&id);
        let keys: Vec<&str> = pending.iter().map(|ask| ask.key.as_str()).collect();
        let version = format!("{state}:{ours}:{}", keys.join(","));
        let asks = pending.into_iter().map(AskView::from).collect();
        let entries = page.entries.into_iter().map(View::from).collect();
        Some(Body { start: page.start, entries, state, ours, asks, version })
    })
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .ok_or(StatusCode::NOT_FOUND)
}

pub async fn page(
    State(app): State<App>,
    Path(id): Path<String>,
    Query(params): Query<Params>,
) -> Result<Json<Body>, StatusCode> {
    let deadline = Instant::now() + WAIT;
    loop {
        let body = read(app.clone(), id.clone(), params.from).await?;
        let quiet = body.entries.is_empty() && params.v.as_deref() == Some(body.version.as_str());
        if !quiet || Instant::now() >= deadline {
            return Ok(Json(body));
        }
        tokio::time::sleep(STEP).await;
    }
}
