use axum::http::{StatusCode, Uri, header};
use axum::response::{IntoResponse, Response};
use rust_embed::Embed;

#[derive(Embed)]
#[folder = "web/dist"]
#[allow_missing = true]
struct Assets;

pub async fn file(uri: Uri) -> Response {
    let path = uri.path().trim_start_matches('/');
    let cache = if path.starts_with("assets/") { "public, max-age=31536000, immutable" } else { "no-cache" };
    match Assets::get(path).or_else(|| Assets::get("index.html")) {
        Some(file) => {
            ([(header::CONTENT_TYPE, file.metadata.mimetype()), (header::CACHE_CONTROL, cache)], file.data).into_response()
        }
        None => StatusCode::NOT_FOUND.into_response(),
    }
}
