//! The React web app, embedded from `dist/` at build time (`pnpm build` first).
//!
//! Hashed assets under `/assets/` are cached for a year; `index.html` is never
//! cached, so a new server version reaches browsers on the next load. Any other
//! path without a file extension is a client-side route and gets `index.html`.

use axum::body::Body;
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::http::{HeaderValue, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use rust_embed::RustEmbed;

#[derive(RustEmbed)]
#[folder = "../../dist/"]
// A checkout without a frontend build still compiles (the API works); the page
// then explains what is missing instead of failing the Rust build.
#[allow_missing = true]
struct Assets;

const NOT_BUILT: &str = "Giao diện web chưa được build. Chạy `pnpm build` rồi build lại máy chủ.";

pub async fn serve(uri: Uri) -> Response {
    let path = uri.path().trim_start_matches('/');
    let path = if path.is_empty() { "index.html" } else { path };

    if let Some(file) = Assets::get(path) {
        return file_response(path, file);
    }
    // `/some/route` is the app's own navigation; `/missing.js` is a real 404.
    let last = path.rsplit('/').next().unwrap_or(path);
    if !last.contains('.') {
        if let Some(index) = Assets::get("index.html") {
            return file_response("index.html", index);
        }
        return (StatusCode::SERVICE_UNAVAILABLE, NOT_BUILT).into_response();
    }
    (StatusCode::NOT_FOUND, "Không tìm thấy.").into_response()
}

fn file_response(path: &str, file: rust_embed::EmbeddedFile) -> Response {
    let mime = file.metadata.mimetype().to_string();
    let cache = if path.starts_with("assets/") {
        "public, max-age=31536000, immutable"
    } else {
        "no-cache"
    };
    let mut res = Response::new(Body::from(file.data.into_owned()));
    if let Ok(v) = HeaderValue::from_str(&mime) {
        res.headers_mut().insert(CONTENT_TYPE, v);
    }
    res.headers_mut()
        .insert(CACHE_CONTROL, HeaderValue::from_static(cache));
    res
}
