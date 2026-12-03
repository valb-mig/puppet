use std::time::{Duration, Instant};

use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};

use super::App;
use crate::core::agent::Ask;
use crate::core::chat::Attachment;
use crate::core::control::{self, Refusal};

const MEMORY: Duration = Duration::from_secs(600);

#[derive(Deserialize)]
pub struct Upload {
    mime: String,
    data: String,
}

#[derive(Deserialize)]
pub struct Message {
    text: String,
    key: Option<String>,
    #[serde(default)]
    images: Vec<Upload>,
}

#[derive(Deserialize)]
pub struct Start {
    cwd: String,
    text: String,
}

#[derive(Serialize)]
pub struct Created {
    id: String,
}

#[derive(Deserialize)]
pub struct Answer {
    choice: String,
}

#[derive(Serialize)]
pub struct Choice {
    id: String,
    name: String,
    allow: bool,
}

#[derive(Serialize)]
pub struct View {
    key: String,
    title: String,
    choices: Vec<Choice>,
}

impl From<Ask> for View {
    fn from(ask: Ask) -> Self {
        let choices = ask
            .choices
            .into_iter()
            .map(|choice| Choice { id: choice.id, name: choice.name, allow: choice.allow })
            .collect();
        Self { key: ask.key, title: ask.title, choices }
    }
}

pub async fn create(State(app): State<App>, Json(start): Json<Start>) -> Result<Json<Created>, StatusCode> {
    tokio::task::spawn_blocking(move || app.agent.create(&start.cwd, start.text))
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .map(|id| Json(Created { id }))
        .ok_or(StatusCode::UNPROCESSABLE_ENTITY)
}

fn status(result: Result<Result<(), Refusal>, tokio::task::JoinError>, done: StatusCode) -> StatusCode {
    match result {
        Ok(Ok(())) => done,
        Ok(Err(Refusal::Unknown)) => StatusCode::NOT_FOUND,
        Ok(Err(Refusal::Elsewhere)) => StatusCode::CONFLICT,
        Ok(Err(Refusal::Down)) | Err(_) => StatusCode::SERVICE_UNAVAILABLE,
    }
}

fn seen(app: &App, key: &str) -> bool {
    let mut seen = app.seen.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    seen.retain(|_, at| at.elapsed() < MEMORY);
    seen.contains_key(key)
}

fn remember(app: &App, key: String) {
    app.seen.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).insert(key, Instant::now());
}

pub async fn prompt(State(app): State<App>, Path(id): Path<String>, Json(message): Json<Message>) -> StatusCode {
    if message.key.as_deref().is_some_and(|key| seen(&app, key)) {
        return StatusCode::ACCEPTED;
    }
    let attachments = message.images.into_iter().map(|image| Attachment { mime: image.mime, data: image.data }).collect();
    let shared = app.clone();
    let sent =
        tokio::task::spawn_blocking(move || control::prompt(&*app.source, &*app.agent, &id, message.text, attachments))
            .await;
    let ok = matches!(sent, Ok(Ok(())));
    if let (true, Some(key)) = (ok, message.key) {
        remember(&shared, key);
    }
    status(sent, StatusCode::ACCEPTED)
}

pub async fn delete(State(app): State<App>, Path(id): Path<String>) -> StatusCode {
    let deleted = tokio::task::spawn_blocking(move || control::delete(&*app.source, &*app.agent, &id)).await;
    status(deleted, StatusCode::NO_CONTENT)
}

pub async fn stop(State(app): State<App>, Path(id): Path<String>) -> StatusCode {
    app.agent.stop(&id);
    StatusCode::NO_CONTENT
}

pub async fn answer(
    State(app): State<App>,
    Path((id, key)): Path<(String, String)>,
    Json(answer): Json<Answer>,
) -> StatusCode {
    if app.agent.answer(&id, &key, &answer.choice) { StatusCode::NO_CONTENT } else { StatusCode::NOT_FOUND }
}
