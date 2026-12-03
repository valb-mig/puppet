use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};

use super::App;
use super::activity;
use super::control::View as AskView;
use crate::core::chat::Entry;

#[derive(Deserialize)]
pub struct Params {
    from: Option<usize>,
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum View {
    Prompt { text: String },
    Reply { text: String },
    Tool { name: String, detail: String },
}

#[derive(Serialize)]
pub struct Body {
    start: usize,
    entries: Vec<View>,
    state: &'static str,
    ours: bool,
    asks: Vec<AskView>,
}

impl From<Entry> for View {
    fn from(entry: Entry) -> Self {
        match entry {
            Entry::Prompt(text) => Self::Prompt { text },
            Entry::Reply(text) => Self::Reply { text },
            Entry::Tool { name, detail } => Self::Tool { name, detail },
        }
    }
}

pub async fn page(
    State(app): State<App>,
    Path(id): Path<String>,
    Query(params): Query<Params>,
) -> Result<Json<Body>, StatusCode> {
    tokio::task::spawn_blocking(move || {
        let page = app.source.page(&id, params.from)?;
        Some(Body {
            start: page.start,
            entries: page.entries.into_iter().map(View::from).collect(),
            state: activity::label(app.source.state(&id)),
            ours: app.agent.owns(&id),
            asks: app.agent.asks(&id).into_iter().map(AskView::from).collect(),
        })
    })
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    .map(Json)
    .ok_or(StatusCode::NOT_FOUND)
}
