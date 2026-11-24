//! End-to-end tests of the REST API: the real router, the real store (in memory),
//! requests sent with `oneshot` exactly as a browser or the desktop app would.

use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use axum::Router;
use expense_core::store;
use expense_server::auth::PasswordHashing;
use expense_server::state::{AppState, Config};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;

const PW: &str = "mat-khau-dung";

struct Harness {
    app: Router,
}

struct Reply {
    status: StatusCode,
    set_cookie: Option<String>,
    json: Value,
}

impl Harness {
    /// A server with an admin `admin` and a normal user `an`, both with password PW.
    fn new() -> Self {
        let conn = rusqlite::Connection::open_in_memory().unwrap();
        store::init_schema(&conn).unwrap();
        let hashing = PasswordHashing::fast_for_tests();
        store::create_user(&conn, "admin", &hashing.hash(PW).unwrap(), true).unwrap();
        store::create_user(&conn, "an", &hashing.hash(PW).unwrap(), false).unwrap();
        let state = AppState::new(
            conn,
            Config {
                downloads_dir: std::env::temp_dir().join("expense-server-test-no-downloads"),
                secure_cookie: false,
            },
            hashing,
        );
        Self {
            app: expense_server::app(state),
        }
    }

    async fn send(&self, method: Method, uri: &str, auth: Auth<'_>, body: Option<Value>) -> Reply {
        let mut req = Request::builder().method(method).uri(uri);
        match auth {
            Auth::None => {}
            Auth::Bearer(t) => req = req.header(header::AUTHORIZATION, format!("Bearer {t}")),
            Auth::Cookie(c) => req = req.header(header::COOKIE, c),
        }
        let req = match body {
            Some(b) => req
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(b.to_string())),
            None => req.body(Body::empty()),
        }
        .unwrap();
        let res = self.app.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let set_cookie = res
            .headers()
            .get(header::SET_COOKIE)
            .map(|v| v.to_str().unwrap().to_string());
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        let json = if bytes.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&bytes).unwrap_or(Value::Null)
        };
        Reply {
            status,
            set_cookie,
            json,
        }
    }

    /// Desktop-style login; returns the bearer token.
    async fn token(&self, username: &str, password: &str) -> String {
        let r = self
            .send(
                Method::POST,
                "/api/auth/login",
                Auth::None,
                Some(json!({ "username": username, "password": password, "client": "desktop" })),
            )
            .await;
        assert_eq!(r.status, StatusCode::OK, "login {username}: {:?}", r.json);
        r.json["token"].as_str().unwrap().to_string()
    }

    async fn first_category(&self, token: &str) -> i64 {
        let r = self
            .send(Method::GET, "/api/categories", Auth::Bearer(token), None)
            .await;
        r.json[0]["id"].as_i64().unwrap()
    }
}

#[derive(Clone, Copy)]
enum Auth<'a> {
    None,
    Bearer(&'a str),
    Cookie(&'a str),
}

fn error_text(r: &Reply) -> &str {
    r.json["error"].as_str().unwrap_or("")
}

#[tokio::test]
async fn health_is_public_and_data_needs_a_session() {
    let h = Harness::new();
    let r = h.send(Method::GET, "/api/health", Auth::None, None).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.json["ok"], true);

    for (method, uri) in [
        (Method::GET, "/api/months/2026/8"),
        (Method::GET, "/api/categories"),
        (Method::GET, "/api/settings"),
        (Method::GET, "/api/auth/me"),
        (Method::DELETE, "/api/expenses/1"),
    ] {
        let r = h.send(method.clone(), uri, Auth::None, None).await;
        assert_eq!(r.status, StatusCode::UNAUTHORIZED, "{method} {uri}");
        assert!(error_text(&r).contains("đăng nhập"), "{:?}", r.json);
    }
    let r = h
        .send(Method::GET, "/api/categories", Auth::Bearer("forged"), None)
        .await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn web_login_uses_an_httponly_cookie_and_logout_ends_it() {
    let h = Harness::new();
    let r = h
        .send(
            Method::POST,
            "/api/auth/login",
            Auth::None,
            Some(json!({ "username": "an", "password": PW })),
        )
        .await;
    assert_eq!(r.status, StatusCode::OK);
    assert!(
        r.json.get("token").is_none(),
        "web login must not expose the token"
    );
    assert_eq!(r.json["user"]["username"], "an");
    let set_cookie = r.set_cookie.expect("cookie set");
    assert!(set_cookie.contains("HttpOnly") && set_cookie.contains("SameSite=Strict"));
    let cookie = set_cookie.split(';').next().unwrap().to_string();

    let r = h
        .send(Method::GET, "/api/auth/me", Auth::Cookie(&cookie), None)
        .await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.json["isAdmin"], false);

    let r = h
        .send(
            Method::POST,
            "/api/auth/logout",
            Auth::Cookie(&cookie),
            None,
        )
        .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    assert!(r.set_cookie.unwrap().contains("Max-Age=0"));
    let r = h
        .send(Method::GET, "/api/auth/me", Auth::Cookie(&cookie), None)
        .await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn wrong_passwords_lock_the_username_for_a_minute() {
    let h = Harness::new();
    let bad = json!({ "username": "an", "password": "sai-mat-khau", "client": "desktop" });
    for _ in 0..5 {
        let r = h
            .send(
                Method::POST,
                "/api/auth/login",
                Auth::None,
                Some(bad.clone()),
            )
            .await;
        assert_eq!(r.status, StatusCode::UNAUTHORIZED);
        assert!(error_text(&r).contains("Sai tên tài khoản hoặc mật khẩu"));
    }
    // Even the right password is refused while locked.
    let good = json!({ "username": "AN", "password": PW, "client": "desktop" });
    let r = h
        .send(Method::POST, "/api/auth/login", Auth::None, Some(good))
        .await;
    assert_eq!(r.status, StatusCode::TOO_MANY_REQUESTS);
    assert!(error_text(&r).contains("thử lại sau"));

    // An unknown username answers exactly like a wrong password.
    let r = h
        .send(
            Method::POST,
            "/api/auth/login",
            Auth::None,
            Some(json!({ "username": "khong-co", "password": PW })),
        )
        .await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
    assert!(error_text(&r).contains("Sai tên tài khoản hoặc mật khẩu"));
    // Other accounts are unaffected.
    h.token("admin", PW).await;
}

#[tokio::test]
async fn expenses_round_trip_through_the_month_view() {
    let h = Harness::new();
    let t = h.token("an", PW).await;
    let cat = h.first_category(&t).await;

    let r = h
        .send(
            Method::POST,
            "/api/expenses",
            Auth::Bearer(&t),
            Some(json!({ "amount": 50000, "categoryId": cat, "spentOn": "2026-08-14", "note": " trưa " })),
        )
        .await;
    assert_eq!(r.status, StatusCode::CREATED);
    let id = r.json["id"].as_i64().unwrap();

    let r = h
        .send(Method::GET, "/api/months/2026/8", Auth::Bearer(&t), None)
        .await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.json["monthTotal"], 50000);
    assert_eq!(r.json["dayTotals"]["2026-08-14"], 50000);
    assert_eq!(r.json["expenses"][0]["note"], "trưa");
    assert_eq!(r.json["expenses"][0]["categoryId"], cat);

    let r = h
        .send(
            Method::GET,
            "/api/days/2026-08-14/total",
            Auth::Bearer(&t),
            None,
        )
        .await;
    assert_eq!(r.json["total"], 50000);

    // Validation errors come back as 400 with the Vietnamese message.
    let r = h
        .send(
            Method::POST,
            "/api/expenses",
            Auth::Bearer(&t),
            Some(json!({ "amount": 0, "categoryId": cat, "spentOn": "2026-08-14" })),
        )
        .await;
    assert_eq!(r.status, StatusCode::BAD_REQUEST);
    assert_eq!(error_text(&r), "Số tiền phải lớn hơn 0.");

    let r = h
        .send(
            Method::DELETE,
            &format!("/api/expenses/{id}"),
            Auth::Bearer(&t),
            None,
        )
        .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    let r = h
        .send(Method::GET, "/api/months/2026/8", Auth::Bearer(&t), None)
        .await;
    assert_eq!(r.json["monthTotal"], 0);
    let r = h
        .send(
            Method::DELETE,
            &format!("/api/expenses/{id}"),
            Auth::Bearer(&t),
            None,
        )
        .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn categories_and_settings_crud() {
    let h = Harness::new();
    let t = h.token("an", PW).await;

    let r = h
        .send(
            Method::POST,
            "/api/categories",
            Auth::Bearer(&t),
            Some(json!({ "name": "Cà phê", "icon": "☕" })),
        )
        .await;
    assert_eq!(r.status, StatusCode::CREATED);
    let id = r.json["id"].as_i64().unwrap();
    let r = h
        .send(
            Method::POST,
            "/api/categories",
            Auth::Bearer(&t),
            Some(json!({ "name": "Cà phê" })),
        )
        .await;
    assert_eq!(r.status, StatusCode::CONFLICT);

    let r = h
        .send(
            Method::PUT,
            &format!("/api/categories/{id}"),
            Auth::Bearer(&t),
            Some(json!({ "name": "Cafe sáng", "icon": "☕" })),
        )
        .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    let r = h
        .send(Method::GET, "/api/categories", Auth::Bearer(&t), None)
        .await;
    assert!(r
        .json
        .as_array()
        .unwrap()
        .iter()
        .any(|c| c["name"] == "Cafe sáng"));
    let r = h
        .send(
            Method::DELETE,
            &format!("/api/categories/{id}"),
            Auth::Bearer(&t),
            None,
        )
        .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);

    let r = h
        .send(
            Method::PUT,
            "/api/settings/reminder_time",
            Auth::Bearer(&t),
            Some(json!({ "value": "21:30" })),
        )
        .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    let r = h
        .send(Method::GET, "/api/settings", Auth::Bearer(&t), None)
        .await;
    assert_eq!(r.json["reminder_time"], "21:30");
}

#[tokio::test]
async fn another_users_rows_are_not_found() {
    let h = Harness::new();
    let admin = h.token("admin", PW).await;
    let an = h.token("an", PW).await;
    let admin_cat = h.first_category(&admin).await;
    let r = h
        .send(
            Method::POST,
            "/api/expenses",
            Auth::Bearer(&admin),
            Some(json!({ "amount": 70000, "categoryId": admin_cat, "spentOn": "2026-08-14" })),
        )
        .await;
    let admin_expense = r.json["id"].as_i64().unwrap();

    let r = h
        .send(Method::GET, "/api/months/2026/8", Auth::Bearer(&an), None)
        .await;
    assert_eq!(r.json["monthTotal"], 0);
    let r = h
        .send(
            Method::DELETE,
            &format!("/api/expenses/{admin_expense}"),
            Auth::Bearer(&an),
            None,
        )
        .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let r = h
        .send(
            Method::PUT,
            &format!("/api/categories/{admin_cat}"),
            Auth::Bearer(&an),
            Some(json!({ "name": "hijack" })),
        )
        .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let r = h
        .send(
            Method::POST,
            "/api/expenses",
            Auth::Bearer(&an),
            Some(json!({ "amount": 1000, "categoryId": admin_cat, "spentOn": "2026-08-14" })),
        )
        .await;
    assert_eq!(r.status, StatusCode::BAD_REQUEST);

    // The admin's data is untouched.
    let r = h
        .send(
            Method::GET,
            "/api/months/2026/8",
            Auth::Bearer(&admin),
            None,
        )
        .await;
    assert_eq!(r.json["monthTotal"], 70000);
}

#[tokio::test]
async fn only_admins_manage_accounts_and_a_reset_ends_sessions() {
    let h = Harness::new();
    let admin = h.token("admin", PW).await;
    let an = h.token("an", PW).await;

    let r = h
        .send(Method::GET, "/api/admin/users", Auth::Bearer(&an), None)
        .await;
    assert_eq!(r.status, StatusCode::FORBIDDEN);
    let r = h
        .send(
            Method::POST,
            "/api/admin/users",
            Auth::Bearer(&an),
            Some(json!({ "username": "x", "password": PW })),
        )
        .await;
    assert_eq!(r.status, StatusCode::FORBIDDEN);

    let r = h
        .send(
            Method::POST,
            "/api/admin/users",
            Auth::Bearer(&admin),
            Some(json!({ "username": "binh", "password": "ngan" })),
        )
        .await;
    assert_eq!(r.status, StatusCode::BAD_REQUEST, "short password refused");
    let r = h
        .send(
            Method::POST,
            "/api/admin/users",
            Auth::Bearer(&admin),
            Some(json!({ "username": "binh", "password": PW })),
        )
        .await;
    assert_eq!(r.status, StatusCode::CREATED);
    let r = h
        .send(
            Method::POST,
            "/api/admin/users",
            Auth::Bearer(&admin),
            Some(json!({ "username": "BINH", "password": PW })),
        )
        .await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    let binh = h.token("binh", PW).await;
    // A new account starts with the default categories and no expenses.
    let r = h
        .send(Method::GET, "/api/categories", Auth::Bearer(&binh), None)
        .await;
    assert_eq!(r.json.as_array().unwrap().len(), 8);

    let r = h
        .send(Method::GET, "/api/admin/users", Auth::Bearer(&admin), None)
        .await;
    let users = r.json.as_array().unwrap();
    assert_eq!(users.len(), 3);
    assert!(users.iter().all(|u| u.get("passwordHash").is_none()));
    let an_id = users.iter().find(|u| u["username"] == "an").unwrap()["id"]
        .as_i64()
        .unwrap();

    let r = h
        .send(
            Method::POST,
            &format!("/api/admin/users/{an_id}/password"),
            Auth::Bearer(&admin),
            Some(json!({ "password": "mat-khau-moi-1" })),
        )
        .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    let r = h
        .send(Method::GET, "/api/auth/me", Auth::Bearer(&an), None)
        .await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED, "old session ended");
    h.token("an", "mat-khau-moi-1").await;
}

#[tokio::test]
async fn changing_your_own_password_keeps_only_this_session() {
    let h = Harness::new();
    let here = h.token("an", PW).await;
    let elsewhere = h.token("an", PW).await;

    let r = h
        .send(
            Method::POST,
            "/api/auth/password",
            Auth::Bearer(&here),
            Some(json!({ "current": "sai", "new": "mat-khau-moi-2" })),
        )
        .await;
    assert_eq!(r.status, StatusCode::BAD_REQUEST);
    assert!(error_text(&r).contains("không đúng"));

    let r = h
        .send(
            Method::POST,
            "/api/auth/password",
            Auth::Bearer(&here),
            Some(json!({ "current": PW, "new": "mat-khau-moi-2" })),
        )
        .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    let r = h
        .send(Method::GET, "/api/auth/me", Auth::Bearer(&here), None)
        .await;
    assert_eq!(r.status, StatusCode::OK);
    let r = h
        .send(Method::GET, "/api/auth/me", Auth::Bearer(&elsewhere), None)
        .await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn unknown_api_routes_are_json_404s() {
    let h = Harness::new();
    let r = h.send(Method::GET, "/api/khong-co", Auth::None, None).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    assert!(!error_text(&r).is_empty());
}
