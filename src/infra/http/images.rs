use axum::extract::{Path, Query, State};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use serde::Deserialize;

use super::App;
use crate::core::chat::Picture;

const WIDTHS: [u32; 3] = [360, 720, 1280];
const THUMB: u32 = 360;

#[derive(Deserialize)]
pub struct Size {
    w: Option<u32>,
}

fn shrink(picture: Picture, width: u32) -> (String, Vec<u8>) {
    let Ok(image) = image::load_from_memory(&picture.bytes) else { return (picture.mime, picture.bytes) };
    let image = if image.width() > width { image.resize(width, u32::MAX, FilterType::Triangle) } else { image };
    let quality = if width <= THUMB { 68 } else { 80 };
    let mut out = Vec::new();
    match JpegEncoder::new_with_quality(&mut out, quality).encode_image(&image.to_rgb8()) {
        Ok(()) if out.len() < picture.bytes.len() => ("image/jpeg".to_owned(), out),
        _ => (picture.mime, picture.bytes),
    }
}

pub async fn image(
    State(app): State<App>,
    Path((id, key)): Path<(String, String)>,
    Query(size): Query<Size>,
) -> Response {
    let wanted = size.w.unwrap_or(THUMB);
    let width = WIDTHS.into_iter().find(|width| *width >= wanted).unwrap_or(WIDTHS[WIDTHS.len() - 1]);
    let shrunk = tokio::task::spawn_blocking(move || app.source.picture(&id, &key).map(|picture| shrink(picture, width)));
    match shrunk.await {
        Ok(Some((mime, bytes))) => {
            ([(header::CONTENT_TYPE, mime.as_str()), (header::CACHE_CONTROL, "private, max-age=31536000, immutable")], bytes)
                .into_response()
        }
        _ => StatusCode::NOT_FOUND.into_response(),
    }
}
