//! The non-API half of the server: the embedded web app and the installer
//! downloads. Needs the frontend built (`pnpm build`), exactly like a release.

use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use axum::Router;
use expense_core::store;
use expense_server::auth::PasswordHashing;
use expense_server::state::{AppState, Config};
use http_body_util::BodyExt;
use std::path::PathBuf;
use tower::ServiceExt;

fn app_with_downloads(dir: PathBuf) -> Router {
    let conn = rusqlite::Connection::open_in_memory().unwrap();
    store::init_schema(&conn).unwrap();
    expense_server::app(AppState::new(
        conn,
        Config {
            downloads_dir: dir,
            secure_cookie: false,
        },
        PasswordHashing::fast_for_tests(),
    ))
}

async fn get(app: &Router, uri: &str) -> (StatusCode, header::HeaderMap, Vec<u8>) {
    let res = app
        .clone()
        .oneshot(Request::get(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = res.status();
    let headers = res.headers().clone();
    let body = res.into_body().collect().await.unwrap().to_bytes().to_vec();
    (status, headers, body)
}

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("expense-server-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[tokio::test]
async fn the_web_app_is_served_with_client_side_routes() {
    let app = app_with_downloads(temp_dir("web"));

    let (status, headers, body) = get(&app, "/").await;
    assert_eq!(status, StatusCode::OK, "is dist/ built? run `pnpm build`");
    assert!(headers[header::CONTENT_TYPE]
        .to_str()
        .unwrap()
        .starts_with("text/html"));
    assert_eq!(headers[header::CACHE_CONTROL], "no-cache");
    let html = String::from_utf8(body).unwrap();
    assert!(html.contains("<div id=\"root\">"));

    // Every response carries the security headers.
    assert!(headers[header::CONTENT_SECURITY_POLICY]
        .to_str()
        .unwrap()
        .contains("default-src 'self'"));
    assert_eq!(headers[header::X_FRAME_OPTIONS], "DENY");
    assert_eq!(headers[header::X_CONTENT_TYPE_OPTIONS], "nosniff");

    // A client-side route gets the app; a missing file does not.
    let (status, _, body) = get(&app, "/cai-dat/tai-khoan").await;
    assert_eq!(status, StatusCode::OK);
    assert!(String::from_utf8(body)
        .unwrap()
        .contains("<div id=\"root\">"));
    let (status, _, _) = get(&app, "/assets/khong-co.js").await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // The hashed bundle the page references is served and cached long.
    let script = html
        .split("src=\"")
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .expect("index.html references its bundle");
    let (status, headers, _) = get(&app, script).await;
    assert_eq!(status, StatusCode::OK, "{script}");
    assert!(headers[header::CACHE_CONTROL]
        .to_str()
        .unwrap()
        .contains("immutable"));

    // API misses stay JSON 404s, never the web app.
    let (status, headers, _) = get(&app, "/api/khong-co").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(headers[header::CONTENT_TYPE]
        .to_str()
        .unwrap()
        .contains("json"));
}

#[tokio::test]
async fn installers_are_listed_and_served_byte_for_byte() {
    let dir = temp_dir("downloads");
    let setup: Vec<u8> = (0..200_000u32).map(|i| (i % 251) as u8).collect();
    std::fs::write(dir.join("Quản lý chi tiêu_0.2.0_x64-setup.exe"), &setup).unwrap();
    std::fs::write(dir.join("quan-ly-chi-tieu_0.2.0_amd64.deb"), b"deb").unwrap();
    std::fs::write(dir.join(".env"), b"SECRET=1").unwrap();
    std::fs::create_dir(dir.join("nested")).unwrap();
    std::fs::write(dir.join("nested").join("inner.exe"), b"x").unwrap();
    std::fs::write(dir.parent().unwrap().join("outside-secret.txt"), b"nope").unwrap();
    let app = app_with_downloads(dir.clone());

    // Public list: plain files only, sorted, with sizes.
    let (status, _, body) = get(&app, "/api/downloads").await;
    assert_eq!(status, StatusCode::OK);
    let list: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(
        list,
        serde_json::json!([
            { "name": "Quản lý chi tiêu_0.2.0_x64-setup.exe", "size": 200_000 },
            { "name": "quan-ly-chi-tieu_0.2.0_amd64.deb", "size": 3 },
        ])
    );

    // The exact bytes, with a download disposition keeping the Vietnamese name.
    let (status, headers, body) = get(
        &app,
        "/downloads/Qu%E1%BA%A3n%20l%C3%BD%20chi%20ti%C3%AAu_0.2.0_x64-setup.exe",
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, setup);
    assert_eq!(headers[header::CONTENT_LENGTH], "200000");
    assert!(headers[header::CONTENT_DISPOSITION]
        .to_str()
        .unwrap()
        .starts_with("attachment;"));

    // Nothing outside the plain files of the folder is reachable.
    for uri in [
        "/downloads/.env",
        "/downloads/nested",
        "/downloads/..%2Foutside-secret.txt",
        "/downloads/..%5Coutside-secret.txt",
        "/downloads/khong-co.exe",
    ] {
        let (status, _, body) = get(&app, uri).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{uri}");
        assert!(!String::from_utf8_lossy(&body).contains("SECRET"), "{uri}");
        assert!(!String::from_utf8_lossy(&body).contains("nope"), "{uri}");
    }

    let _ = std::fs::remove_file(dir.parent().unwrap().join("outside-secret.txt"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn no_downloads_folder_means_an_empty_list() {
    let dir = std::env::temp_dir().join(format!("expense-server-none-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let app = app_with_downloads(dir);
    let (status, _, body) = get(&app, "/api/downloads").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, b"[]");
}
