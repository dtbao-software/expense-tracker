//! Regression tests for the security review of the first server version:
//! concurrent password guessing, oversized usernames, the sliding web cookie,
//! password-change guessing and the JSON shape of framework-level errors.

use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use axum::Router;
use expense_core::store;
use expense_server::auth::{PasswordHashing, MAX_FAILURES};
use expense_server::state::{AppState, Config};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;

const PW: &str = "mat-khau-dung";

fn app() -> (Router, AppState) {
    let conn = rusqlite::Connection::open_in_memory().unwrap();
    store::init_schema(&conn).unwrap();
    let hashing = PasswordHashing::fast_for_tests();
    store::create_user(&conn, "an", &hashing.hash(PW).unwrap(), false).unwrap();
    let state = AppState::new(
        conn,
        Config {
            downloads_dir: std::env::temp_dir().join("expense-server-hardening-none"),
            secure_cookie: false,
        },
        hashing,
    );
    (expense_server::app(state.clone()), state)
}

async fn send(app: &Router, req: Request<Body>) -> (StatusCode, header::HeaderMap, Value) {
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let headers = res.headers().clone();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let json = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, headers, json)
}

fn login_req(username: &str, password: &str, desktop: bool) -> Request<Body> {
    let mut body = json!({ "username": username, "password": password });
    if desktop {
        body["client"] = json!("desktop");
    }
    Request::post("/api/auth/login")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .unwrap()
}

#[tokio::test]
async fn concurrent_guesses_cannot_exceed_the_lockout() {
    let (app, _) = app();
    // Twenty guesses at once: before the fix every one of them was admitted,
    // because the counter was only read before the (slow) password check.
    let guesses = (0..20).map(|i| {
        let app = app.clone();
        async move {
            send(&app, login_req("an", &format!("sai-{i}"), true))
                .await
                .0
        }
    });
    let statuses = futures_join_all(guesses).await;
    let verified = statuses
        .iter()
        .filter(|s| **s == StatusCode::UNAUTHORIZED)
        .count();
    let refused = statuses
        .iter()
        .filter(|s| **s == StatusCode::TOO_MANY_REQUESTS)
        .count();
    assert!(
        verified <= MAX_FAILURES as usize,
        "{verified} guesses were checked, at most {MAX_FAILURES} may be"
    );
    assert_eq!(verified + refused, 20);
    // And the right password is refused while locked.
    let (status, _, _) = send(&app, login_req("an", PW, true)).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
}

/// Runs futures concurrently without pulling in the `futures` crate.
async fn futures_join_all<F, T>(futures: impl IntoIterator<Item = F>) -> Vec<T>
where
    F: std::future::Future<Output = T> + Send + 'static,
    T: Send + 'static,
{
    let handles: Vec<_> = futures.into_iter().map(tokio::spawn).collect();
    let mut out = Vec::new();
    for h in handles {
        out.push(h.await.unwrap());
    }
    out
}

#[tokio::test]
async fn oversized_usernames_are_refused_without_being_tracked() {
    let (app, state) = app();
    let huge = "x".repeat(100_000);
    let (status, _, body) = send(&app, login_req(&huge, PW, true)).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body["error"], "Sai tên tài khoản hoặc mật khẩu.");
    assert_eq!(
        state.limiter.tracked(),
        0,
        "the limiter must not keep such a key"
    );
}

#[tokio::test]
async fn an_active_web_session_keeps_its_cookie_alive() {
    let (app, _) = app();
    let (_, headers, _) = send(&app, login_req("an", PW, false)).await;
    let cookie = headers[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_string();

    let req = Request::get("/api/auth/me")
        .header(header::COOKIE, &cookie)
        .body(Body::empty())
        .unwrap();
    let (status, headers, _) = send(&app, req).await;
    assert_eq!(status, StatusCode::OK);
    let refreshed = headers
        .get(header::SET_COOKIE)
        .expect("an authenticated cookie request renews the cookie")
        .to_str()
        .unwrap();
    assert!(refreshed.starts_with(&cookie), "{refreshed}");
    assert!(refreshed.contains("Max-Age=2592000") && refreshed.contains("HttpOnly"));

    // A bearer request (desktop) gets no cookie, and a dead cookie is not renewed.
    let token = send(&app, login_req("an", PW, true)).await.2["token"]
        .as_str()
        .unwrap()
        .to_string();
    let req = Request::get("/api/auth/me")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::empty())
        .unwrap();
    assert!(send(&app, req).await.1.get(header::SET_COOKIE).is_none());
    let req = Request::get("/api/auth/me")
        .header(header::COOKIE, "qlct_session=forged")
        .body(Body::empty())
        .unwrap();
    let (status, headers, _) = send(&app, req).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert!(headers.get(header::SET_COOKIE).is_none());
}

#[tokio::test]
async fn guessing_the_current_password_is_throttled_too() {
    let (app, _) = app();
    let token = send(&app, login_req("an", PW, true)).await.2["token"]
        .as_str()
        .unwrap()
        .to_string();
    let change = |current: &str| {
        Request::post("/api/auth/password")
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({ "current": current, "new": "mat-khau-moi-9" }).to_string(),
            ))
            .unwrap()
    };
    for i in 0..MAX_FAILURES {
        let (status, _, _) = send(&app, change(&format!("sai-{i}"))).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }
    let (status, _, _) = send(&app, change(PW)).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn framework_errors_are_json_in_vietnamese() {
    let (app, _) = app();
    let token = send(&app, login_req("an", PW, true)).await.2["token"]
        .as_str()
        .unwrap()
        .to_string();
    let bearer = format!("Bearer {token}");
    let cases = [
        (
            Method::GET,
            "/api/months/abc/8",
            None,
            StatusCode::BAD_REQUEST,
        ),
        (
            Method::DELETE,
            "/api/expenses/abc",
            None,
            StatusCode::BAD_REQUEST,
        ),
        (
            Method::POST,
            "/api/expenses",
            Some(json!({ "amount": 1000 })),
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
        (
            Method::PATCH,
            "/api/expenses/1",
            None,
            StatusCode::METHOD_NOT_ALLOWED,
        ),
    ];
    for (method, uri, body, expected) in cases {
        let mut req = Request::builder()
            .method(method.clone())
            .uri(uri)
            .header(header::AUTHORIZATION, &bearer);
        let req = match body {
            Some(b) => req
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(b.to_string())),
            None => {
                req = req.header(header::CONTENT_LENGTH, "0");
                req.body(Body::empty())
            }
        }
        .unwrap();
        let (status, headers, json) = send(&app, req).await;
        assert_eq!(status, expected, "{method} {uri}");
        assert!(
            headers[header::CONTENT_TYPE]
                .to_str()
                .unwrap()
                .contains("json"),
            "{method} {uri} must answer JSON"
        );
        let msg = json["error"].as_str().unwrap_or("");
        assert!(
            !msg.is_empty() && !msg.is_ascii(),
            "{method} {uri}: {msg:?}"
        );
    }
}

#[tokio::test]
async fn amounts_past_the_app_limit_are_refused() {
    let (app, _) = app();
    let token = send(&app, login_req("an", PW, true)).await.2["token"]
        .as_str()
        .unwrap()
        .to_string();
    let req = Request::get("/api/categories")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::empty())
        .unwrap();
    let cat = send(&app, req).await.2[0]["id"].as_i64().unwrap();
    let req = Request::post("/api/expenses")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({ "amount": 5_000_000_000_000_000_000i64, "categoryId": cat, "spentOn": "2026-11-24" })
                .to_string(),
        ))
        .unwrap();
    let (status, _, body) = send(&app, req).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(body["error"].as_str().unwrap().contains("Số tiền"));
}
