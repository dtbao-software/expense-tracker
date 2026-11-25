//! The desktop installers, offered from the folder given to `serve --downloads`
//! (default: `downloads/` beside the server binary). Public: an installer is not a
//! secret, and a new user downloads the app before they can sign in to it.
//!
//! Only plain files directly inside that folder are served; a name with a path
//! separator, a leading dot or `..` is refused before the file system is touched.

use crate::error::{ApiError, ApiResult};
use crate::state::AppState;
use axum::body::Body;
use axum::extract::{Path, State};
use axum::http::header::{CONTENT_DISPOSITION, CONTENT_LENGTH, CONTENT_TYPE};
use axum::http::{HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Serialize;
use tokio_util::io::ReaderStream;

#[derive(Debug, Serialize, PartialEq)]
pub struct DownloadEntry {
    pub name: String,
    pub size: u64,
}

/// A file name that can only mean a file directly in the downloads folder.
fn safe_name(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('.')
        && !name.contains(['/', '\\', ':', '\0'])
        && name != ".."
}

pub async fn list(State(state): State<AppState>) -> ApiResult<Json<Vec<DownloadEntry>>> {
    let dir = state.config.downloads_dir.clone();
    let mut entries = Vec::new();
    let mut read = match tokio::fs::read_dir(&dir).await {
        Ok(r) => r,
        // No folder yet simply means nothing to offer.
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Json(entries)),
        Err(e) => {
            return Err(ApiError::internal(format!(
                "Không đọc được thư mục bộ cài: {e}"
            )))
        }
    };
    while let Some(entry) = read
        .next_entry()
        .await
        .map_err(|e| ApiError::internal(format!("Không đọc được thư mục bộ cài: {e}")))?
    {
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        if !safe_name(&name) {
            continue;
        }
        let Ok(meta) = entry.metadata().await else {
            continue;
        };
        if meta.is_file() {
            entries.push(DownloadEntry {
                name,
                size: meta.len(),
            });
        }
    }
    entries.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(Json(entries))
}

pub async fn file(State(state): State<AppState>, Path(name): Path<String>) -> Response {
    if !safe_name(&name) {
        return not_found();
    }
    let path = state.config.downloads_dir.join(&name);
    let Ok(meta) = tokio::fs::metadata(&path).await else {
        return not_found();
    };
    if !meta.is_file() {
        return not_found();
    }
    let Ok(file) = tokio::fs::File::open(&path).await else {
        return not_found();
    };

    let mut res = Response::new(Body::from_stream(ReaderStream::new(file)));
    let headers = res.headers_mut();
    headers.insert(
        CONTENT_TYPE,
        HeaderValue::from_static("application/octet-stream"),
    );
    headers.insert(CONTENT_LENGTH, HeaderValue::from(meta.len()));
    if let Ok(v) = HeaderValue::from_str(&content_disposition(&name)) {
        headers.insert(CONTENT_DISPOSITION, v);
    }
    res
}

fn not_found() -> Response {
    (StatusCode::NOT_FOUND, "Không tìm thấy tệp.").into_response()
}

/// `attachment` with an ASCII fallback name plus the exact UTF-8 name (RFC 6266 /
/// RFC 5987), so "Quản lý chi tiêu_0.2.0_x64-setup.exe" keeps its Vietnamese name.
fn content_disposition(name: &str) -> String {
    let ascii: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_graphic() && c != '"' && c != '\\' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let mut encoded = String::new();
    for b in name.bytes() {
        let keep = b.is_ascii_alphanumeric() || b"!#$&+-.^_`|~".contains(&b);
        if keep {
            encoded.push(b as char);
        } else {
            encoded.push_str(&format!("%{b:02X}"));
        }
    }
    format!("attachment; filename=\"{ascii}\"; filename*=UTF-8''{encoded}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_plain_names_pass() {
        assert!(safe_name("Quản lý chi tiêu_0.2.0_x64-setup.exe"));
        assert!(safe_name("app.AppImage"));
        for bad in [
            "",
            "..",
            ".env",
            "../secret",
            "a/b",
            "a\\b",
            "C:x",
            ".hidden",
        ] {
            assert!(!safe_name(bad), "{bad:?} must be refused");
        }
    }

    #[test]
    fn vietnamese_names_survive_the_header() {
        let v = content_disposition("Quản lý chi tiêu_0.2.0_x64-setup.exe");
        assert!(v.starts_with("attachment; filename=\""));
        assert!(v.contains(
            "filename*=UTF-8''Qu%E1%BA%A3n%20l%C3%BD%20chi%20ti%C3%AAu_0.2.0_x64-setup.exe"
        ));
        assert!(v.is_ascii(), "header values must be ASCII: {v}");
    }
}
