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
async fn an_expense_is_edited_in_place_and_only_by_its_owner() {
    let h = Harness::new();
    let t = h.token("an", PW).await;
    let other = h.token("admin", PW).await;
    let cat = h.first_category(&t).await;
    let r = h
        .send(
            Method::POST,
            "/api/expenses",
            Auth::Bearer(&t),
            Some(json!({ "amount": 20000, "categoryId": cat, "spentOn": "2026-11-24", "note": "xe ôm" })),
        )
        .await;
    let id = r.json["id"].as_i64().unwrap();
    let uri = format!("/api/expenses/{id}");

    let r = h
        .send(
            Method::PUT,
            &uri,
            Auth::Bearer(&t),
            Some(json!({ "amount": 25000, "categoryId": cat, "spentOn": "2026-11-25", "note": " grab " })),
        )
        .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT, "{:?}", r.json);
    let r = h
        .send(Method::GET, "/api/months/2026/11", Auth::Bearer(&t), None)
        .await;
    assert_eq!(
        r.json["expenses"].as_array().unwrap().len(),
        1,
        "edited, not duplicated"
    );
    assert_eq!(r.json["expenses"][0]["id"], id);
    assert_eq!(r.json["expenses"][0]["amount"], 25000);
    assert_eq!(r.json["expenses"][0]["note"], "grab");
    assert_eq!(r.json["dayTotals"]["2026-11-25"], 25000);
    assert!(r.json["dayTotals"].get("2026-11-24").is_none());

    let r = h
        .send(
            Method::PUT,
            &uri,
            Auth::Bearer(&t),
            Some(json!({ "amount": 0, "categoryId": cat, "spentOn": "2026-11-25" })),
        )
        .await;
    assert_eq!(r.status, StatusCode::BAD_REQUEST);
    assert_eq!(error_text(&r), "Số tiền phải lớn hơn 0.");

    let other_cat = h.first_category(&other).await;
    let r = h
        .send(
            Method::PUT,
            &uri,
            Auth::Bearer(&other),
            Some(json!({ "amount": 1000, "categoryId": other_cat, "spentOn": "2026-11-25" })),
        )
        .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    assert_eq!(error_text(&r), "Không tìm thấy khoản chi cần sửa.");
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

// --- audit log ---------------------------------------------------------------

/// The log as the admin sees it, newest first.
async fn audit_log(h: &Harness, admin: &str) -> Vec<Value> {
    let r = h
        .send(Method::GET, "/api/admin/audit", Auth::Bearer(admin), None)
        .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.json);
    r.json.as_array().unwrap().clone()
}

fn line(e: &Value) -> (String, String, String, String) {
    (
        e["actorName"].as_str().unwrap_or("").to_string(),
        e["ownerName"].as_str().unwrap_or("").to_string(),
        e["action"].as_str().unwrap_or("").to_string(),
        e["via"].as_str().unwrap_or("").to_string(),
    )
}

#[tokio::test]
async fn every_change_through_the_api_is_logged_with_who_and_whose() {
    let h = Harness::new();
    let admin = h.token("admin", PW).await;
    let an = h.token("an", PW).await;
    let food = h.first_category(&an).await;

    let r = h
        .send(
            Method::POST,
            "/api/expenses",
            Auth::Bearer(&an),
            Some(json!({ "amount": 23000, "categoryId": food, "spentOn": "2026-11-24" })),
        )
        .await;
    let expense = r.json["id"].as_i64().unwrap();
    h.send(
        Method::DELETE,
        &format!("/api/expenses/{expense}"),
        Auth::Bearer(&an),
        None,
    )
    .await;
    let r = h
        .send(
            Method::POST,
            "/api/categories",
            Auth::Bearer(&an),
            Some(json!({ "name": "Cà phê", "icon": "☕" })),
        )
        .await;
    let coffee = r.json["id"].as_i64().unwrap();
    h.send(
        Method::PUT,
        &format!("/api/categories/{coffee}"),
        Auth::Bearer(&an),
        Some(json!({ "name": "Cafe", "icon": "☕" })),
    )
    .await;
    h.send(
        Method::DELETE,
        &format!("/api/categories/{coffee}"),
        Auth::Bearer(&an),
        None,
    )
    .await;
    h.send(
        Method::PUT,
        "/api/settings/reminder_time",
        Auth::Bearer(&an),
        Some(json!({ "value": "21:30" })),
    )
    .await;
    // The remembered category changes on every save; it stays out of the log.
    h.send(
        Method::PUT,
        "/api/settings/last_category_id",
        Auth::Bearer(&an),
        Some(json!({ "value": "1" })),
    )
    .await;
    let r = h
        .send(
            Method::POST,
            "/api/auth/password",
            Auth::Bearer(&an),
            Some(json!({ "current": PW, "new": "mat-khau-moi-1" })),
        )
        .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    let r = h
        .send(
            Method::POST,
            "/api/admin/users",
            Auth::Bearer(&admin),
            Some(json!({ "username": "binh", "password": PW })),
        )
        .await;
    let binh = r.json["id"].as_i64().unwrap();
    let r = h
        .send(
            Method::POST,
            &format!("/api/admin/users/{binh}/password"),
            Auth::Bearer(&admin),
            Some(json!({ "password": "mat-khau-khac-1" })),
        )
        .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);

    let log = audit_log(&h, &admin).await;
    let got: Vec<_> = log.iter().rev().map(line).collect();
    let want = [
        ("an", "an", "expense.add"),
        ("an", "an", "expense.delete"),
        ("an", "an", "category.add"),
        ("an", "an", "category.update"),
        ("an", "an", "category.delete"),
        ("an", "an", "setting.set"),
        ("an", "an", "password.change"),
        ("admin", "binh", "user.create"),
        ("admin", "binh", "user.password_reset"),
    ];
    assert_eq!(got.len(), want.len(), "{got:?}");
    for (g, (actor, owner, action)) in got.iter().zip(want) {
        assert_eq!(
            (g.0.as_str(), g.1.as_str(), g.2.as_str(), g.3.as_str()),
            (actor, owner, action, "api")
        );
    }
    assert_eq!(
        log.last().unwrap()["summary"],
        "Thêm khoản chi 23.000 ₫ · 🍜 Ăn uống · 24/11/2026"
    );
}

#[tokio::test]
async fn a_refused_change_leaves_no_log_row() {
    let h = Harness::new();
    let admin = h.token("admin", PW).await;
    let an = h.token("an", PW).await;
    let food = h.first_category(&an).await;
    for (method, uri, body) in [
        (
            Method::POST,
            "/api/expenses".to_string(),
            json!({ "amount": 0, "categoryId": food, "spentOn": "2026-11-24" }),
        ),
        (
            Method::DELETE,
            "/api/expenses/9999".to_string(),
            Value::Null,
        ),
        (
            Method::POST,
            "/api/categories".to_string(),
            json!({ "name": "Ăn uống" }),
        ),
        (
            Method::DELETE,
            format!("/api/categories/{}", food + 1000),
            Value::Null,
        ),
        (
            Method::PUT,
            "/api/settings/x".to_string(),
            json!({ "value": "x".repeat(2000) }),
        ),
    ] {
        let body = (!body.is_null()).then_some(body);
        let r = h.send(method.clone(), &uri, Auth::Bearer(&an), body).await;
        assert!(r.status.is_client_error(), "{method} {uri}: {}", r.status);
    }
    let r = h
        .send(
            Method::POST,
            "/api/admin/users/9999/password",
            Auth::Bearer(&admin),
            Some(json!({ "password": "mat-khau-khac-1" })),
        )
        .await;
    assert!(r.status.is_client_error());
    assert!(audit_log(&h, &admin).await.is_empty());
}

#[tokio::test]
async fn only_admins_read_the_log_and_it_pages_backwards() {
    let h = Harness::new();
    let admin = h.token("admin", PW).await;
    let an = h.token("an", PW).await;

    for uri in ["/api/admin/audit", "/api/admin/audit/before/10"] {
        let r = h.send(Method::GET, uri, Auth::Bearer(&an), None).await;
        assert_eq!(r.status, StatusCode::FORBIDDEN, "{uri}");
        let r = h.send(Method::GET, uri, Auth::None, None).await;
        assert_eq!(r.status, StatusCode::UNAUTHORIZED, "{uri}");
    }
    // Nothing deletes the log: no such route exists, for anyone.
    for method in [Method::DELETE, Method::PUT, Method::POST] {
        let r = h
            .send(
                method.clone(),
                "/api/admin/audit",
                Auth::Bearer(&admin),
                None,
            )
            .await;
        assert!(r.status.is_client_error(), "{method}: {}", r.status);
    }

    for i in 0..3 {
        h.send(
            Method::PUT,
            "/api/settings/reminder_time",
            Auth::Bearer(&an),
            Some(json!({ "value": format!("2{i}:00") })),
        )
        .await;
    }
    let all = audit_log(&h, &admin).await;
    let ids: Vec<i64> = all.iter().map(|e| e["id"].as_i64().unwrap()).collect();
    assert_eq!(ids.len(), 3);
    assert!(ids.windows(2).all(|w| w[0] > w[1]), "newest first: {ids:?}");
    let r = h
        .send(
            Method::GET,
            &format!("/api/admin/audit/before/{}", ids[0]),
            Auth::Bearer(&admin),
            None,
        )
        .await;
    assert_eq!(r.status, StatusCode::OK);
    let older: Vec<i64> = r
        .json
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["id"].as_i64().unwrap())
        .collect();
    assert_eq!(older, ids[1..]);
}

// --- suggestions ---------------------------------------------------------------

#[tokio::test]
async fn amounts_logged_three_times_come_back_as_suggestions() {
    let h = Harness::new();
    let an = h.token("an", PW).await;
    let admin = h.token("admin", PW).await;
    let food = h.first_category(&an).await;
    // The server's local day, as SQLite computes it there.
    let today: String = rusqlite::Connection::open_in_memory()
        .unwrap()
        .query_row("SELECT date('now','localtime')", [], |r| r.get(0))
        .unwrap();

    let r = h
        .send(Method::GET, "/api/suggestions", Auth::None, None)
        .await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);

    for i in 0..3 {
        let r = h
            .send(Method::GET, "/api/suggestions", Auth::Bearer(&an), None)
            .await;
        assert_eq!(r.status, StatusCode::OK);
        assert_eq!(r.json, json!([]), "not yet frequent after {i}");
        h.send(
            Method::POST,
            "/api/expenses",
            Auth::Bearer(&an),
            Some(json!({ "amount": 23000, "categoryId": food, "spentOn": today })),
        )
        .await;
    }
    let r = h
        .send(Method::GET, "/api/suggestions", Auth::Bearer(&an), None)
        .await;
    assert_eq!(
        r.json,
        json!([{ "amount": 23000, "categoryId": food, "count": 3 }])
    );
    // Habits are per account.
    let r = h
        .send(Method::GET, "/api/suggestions", Auth::Bearer(&admin), None)
        .await;
    assert_eq!(r.json, json!([]));
}

#[tokio::test]
async fn stats_total_a_range_per_day_month_and_category() {
    let h = Harness::new();
    let an = h.token("an", PW).await;
    let admin = h.token("admin", PW).await;
    let cat = h.first_category(&an).await;
    for (amount, day) in [
        (30_000, "2026-10-31"),
        (20_000, "2026-11-01"),
        (5_000, "2026-11-01"),
    ] {
        let r = h
            .send(
                Method::POST,
                "/api/expenses",
                Auth::Bearer(&an),
                Some(json!({ "amount": amount, "categoryId": cat, "spentOn": day })),
            )
            .await;
        assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.json);
    }

    let r = h
        .send(
            Method::GET,
            "/api/stats/days/2026-10-01/2026-11-30",
            Auth::Bearer(&an),
            None,
        )
        .await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(
        r.json,
        json!([
            { "period": "2026-10-31", "total": 30_000 },
            { "period": "2026-11-01", "total": 25_000 }
        ])
    );

    let r = h
        .send(
            Method::GET,
            "/api/stats/months/2026-01-01/2026-12-31",
            Auth::Bearer(&an),
            None,
        )
        .await;
    assert_eq!(
        r.json,
        json!([
            { "period": "2026-10", "total": 30_000 },
            { "period": "2026-11", "total": 25_000 }
        ])
    );

    let r = h
        .send(
            Method::GET,
            "/api/stats/categories/2026-11-01/2026-11-30",
            Auth::Bearer(&an),
            None,
        )
        .await;
    assert_eq!(r.json[0]["categoryId"], cat);
    assert_eq!(r.json[0]["total"], 25_000);

    // Another account sees none of it.
    let r = h
        .send(
            Method::GET,
            "/api/stats/days/2026-10-01/2026-11-30",
            Auth::Bearer(&admin),
            None,
        )
        .await;
    assert_eq!(r.json, json!([]));

    // Bad ranges are 400s in Vietnamese; no session is a 401.
    for uri in [
        "/api/stats/days/2026-11-30/2026-10-01",
        "/api/stats/days/2025-01-01/2026-12-31",
        "/api/stats/months/2026-13-01/2026-12-31",
    ] {
        let r = h.send(Method::GET, uri, Auth::Bearer(&an), None).await;
        assert_eq!(r.status, StatusCode::BAD_REQUEST, "{uri}");
        assert!(!error_text(&r).is_empty());
    }
    let r = h
        .send(
            Method::GET,
            "/api/stats/days/2026-10-01/2026-11-30",
            Auth::None,
            None,
        )
        .await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
}

// --- income ------------------------------------------------------------------

/// `GET uri` as `token`, which must succeed.
async fn get(h: &Harness, token: &str, uri: &str) -> Value {
    let r = h.send(Method::GET, uri, Auth::Bearer(token), None).await;
    assert_eq!(r.status, StatusCode::OK, "{uri}: {:?}", r.json);
    r.json
}

/// Adds a record and returns its id.
async fn record(h: &Harness, token: &str, amount: i64, category: i64, day: &str) -> i64 {
    let body = json!({ "amount": amount, "categoryId": category, "spentOn": day });
    let r = h
        .send(
            Method::POST,
            "/api/expenses",
            Auth::Bearer(token),
            Some(body),
        )
        .await;
    assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.json);
    r.json["id"].as_i64().unwrap()
}

async fn first_income_category(h: &Harness, token: &str) -> i64 {
    get(h, token, "/api/categories/income").await[0]["id"]
        .as_i64()
        .unwrap()
}

/// What a client from before income existed reads: none of it may move when income
/// is recorded.
async fn expense_figures(h: &Harness, token: &str) -> Vec<Value> {
    let month = get(h, token, "/api/months/2026/12").await;
    let mut out = vec![
        month["expenses"].clone(),
        month["dayTotals"].clone(),
        month["monthTotal"].clone(),
    ];
    for uri in [
        "/api/days/2026-12-05/total",
        "/api/suggestions",
        "/api/categories",
        "/api/stats/days/2026-12-01/2026-12-31",
        "/api/stats/months/2026-12-01/2026-12-31",
        "/api/stats/categories/2026-12-01/2026-12-31",
    ] {
        out.push(get(h, token, uri).await);
    }
    out
}

#[tokio::test]
async fn income_is_recorded_edited_and_deleted_beside_the_expense_figures() {
    let h = Harness::new();
    let an = h.token("an", PW).await;
    let food = h.first_category(&an).await;
    let pay = first_income_category(&h, &an).await;
    record(&h, &an, 50_000, food, "2026-12-05").await;
    let before = expense_figures(&h, &an).await;

    let id = record(&h, &an, 15_000_000, pay, "2026-12-05").await;
    record(&h, &an, 500_000, pay, "2026-12-06").await;
    // Three equal incomes would be a suggestion if they were expenses.
    record(&h, &an, 500_000, pay, "2026-12-06").await;
    record(&h, &an, 500_000, pay, "2026-12-06").await;
    assert_eq!(expense_figures(&h, &an).await, before);

    let m = get(&h, &an, "/api/months/2026/12").await;
    assert_eq!(m["incomeTotal"], 16_500_000);
    assert_eq!(
        m["incomeDayTotals"],
        json!({ "2026-12-05": 15_000_000, "2026-12-06": 1_500_000 })
    );
    assert_eq!(m["incomes"].as_array().unwrap().len(), 4);
    assert_eq!(m["incomes"][3]["id"], id);
    assert_eq!(m["incomes"][3]["kind"], "income");
    assert_eq!(m["incomes"][3]["categoryName"], "Lương");
    assert_eq!(m["expenses"][0]["kind"], "expense");

    let r = h
        .send(
            Method::PUT,
            &format!("/api/expenses/{id}"),
            Auth::Bearer(&an),
            Some(json!({ "amount": 16_000_000, "categoryId": pay, "spentOn": "2026-12-05", "note": "tháng 11" })),
        )
        .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT, "{:?}", r.json);
    let m = get(&h, &an, "/api/months/2026/12").await;
    assert_eq!(m["incomeTotal"], 17_500_000);
    assert_eq!(m["incomes"][3]["note"], "tháng 11");

    let r = h
        .send(
            Method::DELETE,
            &format!("/api/expenses/{id}"),
            Auth::Bearer(&an),
            None,
        )
        .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    let m = get(&h, &an, "/api/months/2026/12").await;
    assert_eq!(m["incomeTotal"], 1_500_000);
    assert_eq!(expense_figures(&h, &an).await, before);
}

#[tokio::test]
async fn income_stats_have_their_own_routes() {
    let h = Harness::new();
    let an = h.token("an", PW).await;
    let admin = h.token("admin", PW).await;
    let food = h.first_category(&an).await;
    let pay = first_income_category(&h, &an).await;
    record(&h, &an, 50_000, food, "2026-12-05").await;
    record(&h, &an, 15_000_000, pay, "2026-11-05").await;
    record(&h, &an, 16_000_000, pay, "2026-12-05").await;

    assert_eq!(
        get(&h, &an, "/api/stats/income/days/2026-12-01/2026-12-31").await,
        json!([{ "period": "2026-12-05", "total": 16_000_000 }])
    );
    assert_eq!(
        get(&h, &an, "/api/stats/income/months/2026-01-01/2026-12-31").await,
        json!([
            { "period": "2026-11", "total": 15_000_000 },
            { "period": "2026-12", "total": 16_000_000 }
        ])
    );
    let cats = get(
        &h,
        &an,
        "/api/stats/income/categories/2026-11-01/2026-12-31",
    )
    .await;
    assert_eq!(cats.as_array().unwrap().len(), 1);
    assert_eq!(cats[0]["categoryId"], pay);
    assert_eq!(cats[0]["total"], 31_000_000);
    assert_eq!(
        get(&h, &admin, "/api/stats/income/days/2026-12-01/2026-12-31").await,
        json!([])
    );
    for uri in [
        "/api/categories/income",
        "/api/stats/income/days/2026-12-01/2026-12-31",
    ] {
        let r = h.send(Method::GET, uri, Auth::None, None).await;
        assert_eq!(r.status, StatusCode::UNAUTHORIZED, "{uri}");
    }
}

#[tokio::test]
async fn another_users_income_category_is_refused() {
    let h = Harness::new();
    let an = h.token("an", PW).await;
    let admin = h.token("admin", PW).await;
    let theirs = first_income_category(&h, &admin).await;
    let r = h
        .send(
            Method::POST,
            "/api/expenses",
            Auth::Bearer(&an),
            Some(json!({ "amount": 1000, "categoryId": theirs, "spentOn": "2026-12-05" })),
        )
        .await;
    assert_eq!(r.status, StatusCode::BAD_REQUEST);
    let r = h
        .send(
            Method::PUT,
            &format!("/api/categories/{theirs}"),
            Auth::Bearer(&an),
            Some(json!({ "name": "Lương", "kind": "expense" })),
        )
        .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let mine = get(&h, &admin, "/api/categories/income").await;
    assert_eq!(mine[0]["id"], theirs);
}

#[tokio::test]
async fn a_category_moves_to_the_income_side_and_back_with_its_records() {
    let h = Harness::new();
    let an = h.token("an", PW).await;
    let admin = h.token("admin", PW).await;
    let food = h.first_category(&an).await;
    let put = |id: i64, body: Value| {
        let (h, an) = (&h, &an);
        async move {
            let uri = format!("/api/categories/{id}");
            h.send(Method::PUT, &uri, Auth::Bearer(an), Some(body))
                .await
        }
    };
    // Pay logged as an expense category before income existed.
    let r = h
        .send(
            Method::POST,
            "/api/categories",
            Auth::Bearer(&an),
            Some(json!({ "name": "Lương cty", "icon": "🤑" })),
        )
        .await;
    let pay = r.json["id"].as_i64().unwrap();
    record(&h, &an, 50_000, food, "2026-12-05").await;
    record(&h, &an, 15_000_000, pay, "2026-12-05").await;
    record(&h, &an, 1_000_000, pay, "2026-12-20").await;
    let before = get(&h, &an, "/api/months/2026/12").await;
    assert_eq!(before["monthTotal"], 16_050_000);
    let figures = expense_figures(&h, &an).await;

    let r = put(
        pay,
        json!({ "name": "Lương cty", "icon": "🤑", "kind": "income" }),
    )
    .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT, "{:?}", r.json);
    let m = get(&h, &an, "/api/months/2026/12").await;
    assert_eq!(m["monthTotal"], 50_000);
    assert_eq!(m["incomeTotal"], 16_000_000);
    let log = audit_log(&h, &admin).await;
    assert_eq!(
        log[0]["summary"],
        "Chuyển loại 🤑 Lương cty từ Chi sang Thu (2 khoản)"
    );
    assert_eq!(log[0]["action"], "category.update");

    // An edit that names no side, as an older app sends it, leaves the side alone.
    let r = put(pay, json!({ "name": "Lương công ty", "icon": "🤑" })).await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    let incomes = get(&h, &an, "/api/categories/income").await;
    assert!(incomes
        .as_array()
        .unwrap()
        .iter()
        .any(|c| c["name"] == "Lương công ty"));

    // Back, renamed in the same request: every figure and record is as it was.
    let r = put(
        pay,
        json!({ "name": "Lương cty", "icon": "🤑", "kind": "expense" }),
    )
    .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    assert_eq!(get(&h, &an, "/api/months/2026/12").await, before);
    assert_eq!(expense_figures(&h, &an).await, figures);
    let log = audit_log(&h, &admin).await;
    assert_eq!(
        log[0]["summary"],
        "Chuyển loại 🤑 Lương cty từ Thu sang Chi (2 khoản)"
    );
    assert_eq!(
        log[1]["summary"],
        "Sửa loại 🤑 Lương công ty → 🤑 Lương cty"
    );
}

#[tokio::test]
async fn the_log_and_the_refusals_name_the_income_side() {
    let h = Harness::new();
    let an = h.token("an", PW).await;
    let admin = h.token("admin", PW).await;
    let food = h.first_category(&an).await;
    let r = h
        .send(
            Method::POST,
            "/api/categories",
            Auth::Bearer(&an),
            Some(json!({ "name": "Cho thuê", "icon": "🏘️", "kind": "income" })),
        )
        .await;
    assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.json);
    let rent = r.json["id"].as_i64().unwrap();
    let id = record(&h, &an, 3_000_000, rent, "2026-12-05").await;
    let uri = format!("/api/expenses/{id}");
    let r = h
        .send(
            Method::DELETE,
            &format!("/api/categories/{rent}"),
            Auth::Bearer(&an),
            None,
        )
        .await;
    assert_eq!(r.status, StatusCode::BAD_REQUEST);
    assert!(error_text(&r).contains("còn 1 khoản thu"), "{:?}", r.json);
    // A mis-filed record moves to the other side by changing its category.
    h.send(
        Method::PUT,
        &uri,
        Auth::Bearer(&an),
        Some(json!({ "amount": 3_000_000, "categoryId": food, "spentOn": "2026-12-05" })),
    )
    .await;
    h.send(
        Method::PUT,
        &uri,
        Auth::Bearer(&an),
        Some(json!({ "amount": 3_000_000, "categoryId": rent, "spentOn": "2026-12-05" })),
    )
    .await;
    h.send(Method::DELETE, &uri, Auth::Bearer(&an), None).await;
    // The income form remembers its own category; like the other one, unlogged.
    h.send(
        Method::PUT,
        "/api/settings/last_income_category_id",
        Auth::Bearer(&an),
        Some(json!({ "value": "9" })),
    )
    .await;

    let log = audit_log(&h, &admin).await;
    let got: Vec<&str> = log
        .iter()
        .rev()
        .map(|e| e["summary"].as_str().unwrap())
        .collect();
    let rent = "3.000.000 ₫ · 🏘️ Cho thuê · 05/12/2026";
    let food = "3.000.000 ₫ · 🍜 Ăn uống · 05/12/2026";
    assert_eq!(
        got,
        [
            "Thêm loại thu 🏘️ Cho thuê".to_string(),
            format!("Thêm khoản thu {rent}"),
            format!("Sửa khoản thu {rent} → khoản chi {food}"),
            format!("Sửa khoản chi {food} → khoản thu {rent}"),
            format!("Xóa khoản thu {rent}"),
        ]
    );
}
