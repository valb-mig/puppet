use std::sync::Arc;

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};

use crate::core::chat::{Entry, Page};
use crate::core::source::Source;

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

impl From<Page> for Body {
    fn from(page: Page) -> Self {
        Self { start: page.start, entries: page.entries.into_iter().map(View::from).collect() }
    }
}

pub async fn page(
    State(source): State<Arc<dyn Source>>,
    Path(id): Path<String>,
    Query(params): Query<Params>,
) -> Result<Json<Body>, StatusCode> {
    tokio::task::spawn_blocking(move || source.page(&id, params.from))
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .map(|page| Json(Body::from(page)))
        .ok_or(StatusCode::NOT_FOUND)
}
