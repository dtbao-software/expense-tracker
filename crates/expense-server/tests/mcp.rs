//! End-to-end tests of the `/mcp` endpoint and the personal access tokens that open
//! it: the real router and store (in memory), JSON-RPC posted the way an MCP client
//! such as Claude Code posts it over Streamable HTTP.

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
    json: Value,
}

impl Harness {
    /// A server with two normal users, `an` and `binh`, and an administrator
    /// `admin`, all with password PW.
    fn new() -> Self {
        let conn = rusqlite::Connection::open_in_memory().unwrap();
        store::init_schema(&conn).unwrap();
        let hashing = PasswordHashing::fast_for_tests();
        store::create_user(&conn, "an", &hashing.hash(PW).unwrap(), false).unwrap();
        store::create_user(&conn, "binh", &hashing.hash(PW).unwrap(), false).unwrap();
        store::create_user(&conn, "admin", &hashing.hash(PW).unwrap(), true).unwrap();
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

    async fn raw(&self, req: Request<Body>) -> Reply {
        let res = self.app.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        let text = String::from_utf8_lossy(&bytes).to_string();
        // A JSON body, or an SSE body whose `data:` line carries the JSON.
        let json = serde_json::from_str(&text).unwrap_or_else(|_| {
            text.lines()
                .rev()
                .filter_map(|l| l.strip_prefix("data:"))
                .find_map(|d| serde_json::from_str(d.trim()).ok())
                .unwrap_or(Value::Null)
        });
        Reply { status, json }
    }

    async fn send(&self, method: Method, uri: &str, bearer: &str, body: Option<Value>) -> Reply {
        let req = Request::builder()
            .method(method)
            .uri(uri)
            .header(header::AUTHORIZATION, format!("Bearer {bearer}"));
        let req = match body {
            Some(b) => req
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(b.to_string())),
            None => req.body(Body::empty()),
        }
        .unwrap();
        self.raw(req).await
    }

    /// Desktop-style login; returns the session token.
    async fn session(&self, username: &str) -> String {
        let r = self
            .raw(
                Request::builder()
                    .method(Method::POST)
                    .uri("/api/auth/login")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        json!({ "username": username, "password": PW, "client": "desktop" })
                            .to_string(),
                    ))
                    .unwrap(),
            )
            .await;
        assert_eq!(r.status, StatusCode::OK, "login {username}: {:?}", r.json);
        r.json["token"].as_str().unwrap().to_string()
    }

    /// Create an access token through the REST API; returns `(id, secret)`.
    async fn access_token(&self, session: &str, label: &str) -> (i64, String) {
        let r = self
            .send(
                Method::POST,
                "/api/account/tokens",
                session,
                Some(json!({ "label": label })),
            )
            .await;
        assert_eq!(r.status, StatusCode::OK, "{:?}", r.json);
        (
            r.json["id"].as_i64().unwrap(),
            r.json["token"].as_str().unwrap().to_string(),
        )
    }

    /// One JSON-RPC request to `/mcp`. `bearer` None sends no Authorization header.
    async fn mcp(&self, bearer: Option<&str>, method: &str, params: Value) -> Reply {
        let mut req = Request::builder()
            .method(Method::POST)
            .uri("/mcp")
            .header(header::HOST, "localhost")
            .header(header::CONTENT_TYPE, "application/json")
            .header(header::ACCEPT, "application/json, text/event-stream")
            .header("mcp-protocol-version", "2025-06-18");
        if let Some(t) = bearer {
            req = req.header(header::AUTHORIZATION, format!("Bearer {t}"));
        }
        let body = json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params });
        self.raw(req.body(Body::from(body.to_string())).unwrap())
            .await
    }

    /// Call a tool; returns the JSON its text content carries, or panics with the
    /// whole reply.
    async fn tool(&self, bearer: &str, name: &str, args: Value) -> Value {
        let r = self
            .mcp(
                Some(bearer),
                "tools/call",
                json!({ "name": name, "arguments": args }),
            )
            .await;
        assert_eq!(r.status, StatusCode::OK, "{name}: {:?}", r.json);
        let result = &r.json["result"];
        assert_ne!(result["isError"], true, "{name}: {result:?}");
        let text = result["content"][0]["text"].as_str().unwrap_or_else(|| {
            panic!("{name}: no text content in {:?}", r.json);
        });
        serde_json::from_str(text).unwrap_or(Value::String(text.to_string()))
    }
}

#[tokio::test]
async fn mcp_needs_an_access_token_not_a_session() {
    let h = Harness::new();
    let session = h.session("an").await;

    let r = h.mcp(None, "tools/list", json!({})).await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
    let r = h.mcp(Some("forged"), "tools/list", json!({})).await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
    // A login session opens /api, never /mcp.
    let r = h.mcp(Some(&session), "tools/list", json!({})).await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);

    // And an access token opens /mcp, never /api.
    let (_, token) = h.access_token(&session, "Claude Code").await;
    let r = h.send(Method::GET, "/api/categories", &token, None).await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
    let r = h.mcp(Some(&token), "tools/list", json!({})).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.json);
    let names: Vec<&str> = r.json["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|t| t["name"].as_str())
        .collect();
    assert!(names.contains(&"list_categories"), "{names:?}");
}

#[tokio::test]
async fn a_token_reads_only_its_owners_categories() {
    let h = Harness::new();
    let an = h.session("an").await;
    let binh = h.session("binh").await;
    let r = h
        .send(
            Method::POST,
            "/api/categories",
            &binh,
            Some(json!({ "name": "Chỉ của Bình", "icon": "" })),
        )
        .await;
    assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.json);

    let (_, token) = h.access_token(&an, "Claude").await;
    let cats = h.tool(&token, "list_categories", json!({})).await;
    let names: Vec<&str> = cats
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|c| c["name"].as_str())
        .collect();
    assert!(names.contains(&"Ăn uống"), "{names:?}");
    assert!(!names.contains(&"Chỉ của Bình"), "{names:?}");
}

#[tokio::test]
async fn tokens_are_listed_revoked_only_by_their_owner_and_die_with_the_password() {
    let h = Harness::new();
    let an = h.session("an").await;
    let binh = h.session("binh").await;
    let (id, token) = h.access_token(&an, "Laptop").await;
    assert!(token.starts_with("qlct_"), "{token}");

    // Listed without the secret.
    let r = h.send(Method::GET, "/api/account/tokens", &an, None).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.json.as_array().unwrap().len(), 1);
    assert_eq!(r.json[0]["label"], "Laptop");
    assert!(r.json[0].get("token").is_none());
    let r = h
        .send(Method::GET, "/api/account/tokens", &binh, None)
        .await;
    assert_eq!(r.json.as_array().unwrap().len(), 0);

    // Someone else's token is not found.
    let r = h
        .send(
            Method::DELETE,
            &format!("/api/account/tokens/{id}"),
            &binh,
            None,
        )
        .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    assert_eq!(
        h.mcp(Some(&token), "tools/list", json!({})).await.status,
        StatusCode::OK
    );

    // A password change ends it.
    let r = h
        .send(
            Method::POST,
            "/api/auth/password",
            &an,
            Some(json!({ "current": PW, "new": "mat-khau-moi-9" })),
        )
        .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT, "{:?}", r.json);
    assert_eq!(
        h.mcp(Some(&token), "tools/list", json!({})).await.status,
        StatusCode::UNAUTHORIZED
    );

    // Revoking ends it too.
    let (id, token) = h.access_token(&an, "Again").await;
    let r = h
        .send(
            Method::DELETE,
            &format!("/api/account/tokens/{id}"),
            &an,
            None,
        )
        .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    assert_eq!(
        h.mcp(Some(&token), "tools/list", json!({})).await.status,
        StatusCode::UNAUTHORIZED
    );

    // A blank label is refused in Vietnamese.
    let r = h
        .send(
            Method::POST,
            "/api/account/tokens",
            &an,
            Some(json!({ "label": "  " })),
        )
        .await;
    assert_eq!(r.status, StatusCode::BAD_REQUEST);
    assert!(r.json["error"].as_str().unwrap().contains("Tên token"));
}

/// Log one expense through the REST API as `session`.
async fn add(h: &Harness, session: &str, amount: i64, day: &str) -> i64 {
    let cat = h
        .send(Method::GET, "/api/categories", session, None)
        .await
        .json[0]["id"]
        .as_i64()
        .unwrap();
    let r = h
        .send(
            Method::POST,
            "/api/expenses",
            session,
            Some(json!({ "amount": amount, "categoryId": cat, "spentOn": day })),
        )
        .await;
    assert_eq!(r.status, StatusCode::CREATED, "{:?}", r.json);
    r.json["id"].as_i64().unwrap()
}

#[tokio::test]
async fn read_tools_return_the_owners_expenses_and_totals() {
    let h = Harness::new();
    let an = h.session("an").await;
    let binh = h.session("binh").await;
    add(&h, &an, 50_000, "2026-11-24").await;
    add(&h, &an, 20_000, "2026-11-24").await;
    add(&h, &an, 70_000, "2026-12-01").await;
    add(&h, &binh, 1, "2026-11-24").await;
    let (_, token) = h.access_token(&an, "Claude").await;

    let list = h
        .tool(
            &token,
            "list_expenses",
            json!({ "from": "2026-11-01", "to": "2026-11-30" }),
        )
        .await;
    let amounts: Vec<i64> = list
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["amount"].as_i64().unwrap())
        .collect();
    assert_eq!(amounts.iter().sum::<i64>(), 70_000, "{list:?}");
    assert_eq!(amounts.len(), 2);

    let days = h
        .tool(
            &token,
            "daily_totals",
            json!({ "from": "2026-11-01", "to": "2026-12-31" }),
        )
        .await;
    assert_eq!(
        days,
        json!([
            { "period": "2026-11-24", "total": 70_000 },
            { "period": "2026-12-01", "total": 70_000 }
        ])
    );
    let months = h
        .tool(
            &token,
            "monthly_totals",
            json!({ "from": "2026-01-01", "to": "2026-12-31" }),
        )
        .await;
    assert_eq!(months[1], json!({ "period": "2026-12", "total": 70_000 }));

    // A refused range is a tool error the assistant can read, not a crash.
    let r = h
        .mcp(
            Some(&token),
            "tools/call",
            json!({ "name": "list_expenses", "arguments": { "from": "2026-12-01", "to": "2026-11-01" } }),
        )
        .await;
    assert_eq!(r.json["result"]["isError"], true, "{:?}", r.json);
    assert!(r.json["result"]["content"][0]["text"]
        .as_str()
        .unwrap()
        .contains("ở sau"));
}

#[tokio::test]
async fn reconcile_statement_reports_what_the_book_and_the_bank_disagree_on() {
    let h = Harness::new();
    let an = h.session("an").await;
    let card = add(&h, &an, 132_000, "2026-11-24").await;
    let late = add(&h, &an, 33_000, "2026-11-24").await; // booked by the bank on the 25th
    let cash = add(&h, &an, 15_000, "2026-11-25").await;
    let (_, token) = h.access_token(&an, "Claude").await;

    let report = h
        .tool(
            &token,
            "reconcile_statement",
            json!({ "lines": [
                { "date": "2026-11-24", "amount": 132_000, "description": "GD THE QUA POS" },
                { "date": "2026-11-25", "amount": 33_000, "description": "GD THE QUA POS" },
                { "date": "2026-11-25", "amount": 120_000, "description": "chuyen tien" }
            ] }),
        )
        .await;
    assert_eq!(report["from"], "2026-11-24");
    assert_eq!(report["to"], "2026-11-25");
    assert_eq!(report["bankTotal"], 285_000);
    assert_eq!(report["ledgerTotal"], 180_000);
    let matched: Vec<(i64, i64)> = report["matched"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| {
            (
                m["expense"]["id"].as_i64().unwrap(),
                m["dayOffset"].as_i64().unwrap(),
            )
        })
        .collect();
    assert_eq!(matched, [(card, 0), (late, -1)]);
    assert_eq!(report["missingInLedger"][0]["amount"], 120_000);
    assert_eq!(report["missingInStatement"][0]["id"], cash);
    assert_eq!(report["missingInStatement"].as_array().unwrap().len(), 1);
}

/// The text of a tool call that failed as a tool error (`isError`).
async fn tool_error(h: &Harness, token: &str, name: &str, args: Value) -> String {
    let r = h
        .mcp(
            Some(token),
            "tools/call",
            json!({ "name": name, "arguments": args }),
        )
        .await;
    assert_eq!(r.json["result"]["isError"], true, "{name}: {:?}", r.json);
    r.json["result"]["content"][0]["text"]
        .as_str()
        .unwrap()
        .to_string()
}

#[tokio::test]
async fn write_tools_add_edit_and_delete_through_the_change_log() {
    let h = Harness::new();
    let an = h.session("an").await;
    let binh = h.session("binh").await;
    let admin = h.session("admin").await;
    let (_, token) = h.access_token(&an, "Claude").await;
    let cats = h.send(Method::GET, "/api/categories", &an, None).await.json;
    let food = cats[0]["id"].as_i64().unwrap();
    let travel = cats[1]["id"].as_i64().unwrap();

    // Add: visible in the app's month view.
    let added = h
        .tool(
            &token,
            "add_expense",
            json!({ "amount": 120_000, "category_id": food, "spent_on": "2026-11-25",
                    "note": "Từ sao kê" }),
        )
        .await;
    let id = added["id"].as_i64().unwrap();
    let month = h
        .send(Method::GET, "/api/months/2026/11", &an, None)
        .await
        .json;
    assert_eq!(month["monthTotal"], 120_000);
    assert_eq!(month["expenses"][0]["note"], "Từ sao kê");

    // Edit only what is given; the rest stays.
    h.tool(
        &token,
        "update_expense",
        json!({ "id": id, "amount": 125_000, "spent_on": "2026-11-24" }),
    )
    .await;
    let month = h
        .send(Method::GET, "/api/months/2026/11", &an, None)
        .await
        .json;
    let e = &month["expenses"][0];
    assert_eq!(
        (e["amount"].as_i64(), e["spentOn"].as_str()),
        (Some(125_000), Some("2026-11-24"))
    );
    assert_eq!(
        (e["categoryId"].as_i64(), e["note"].as_str()),
        (Some(food), Some("Từ sao kê"))
    );
    h.tool(
        &token,
        "update_expense",
        json!({ "id": id, "category_id": travel }),
    )
    .await;

    // The same rules as the app.
    let msg = tool_error(
        &h,
        &token,
        "add_expense",
        json!({ "amount": 0, "category_id": food, "spent_on": "2026-11-25" }),
    )
    .await;
    assert!(msg.contains("lớn hơn 0"), "{msg}");
    let msg = tool_error(
        &h,
        &token,
        "add_expense",
        json!({ "amount": 1, "category_id": food, "spent_on": "2026-02-30" }),
    )
    .await;
    assert!(msg.contains("không hợp lệ"), "{msg}");
    let binh_cat = h
        .send(Method::GET, "/api/categories", &binh, None)
        .await
        .json[0]["id"]
        .as_i64()
        .unwrap();
    let msg = tool_error(
        &h,
        &token,
        "add_expense",
        json!({ "amount": 1, "category_id": binh_cat, "spent_on": "2026-11-25" }),
    )
    .await;
    assert!(msg.contains("không tồn tại"), "{msg}");

    // Another account's expense is not found, for edit and delete alike.
    let theirs = add(&h, &binh, 9_000, "2026-11-25").await;
    let msg = tool_error(&h, &token, "delete_expense", json!({ "id": theirs })).await;
    assert!(msg.contains("Không tìm thấy"), "{msg}");
    let msg = tool_error(
        &h,
        &token,
        "update_expense",
        json!({ "id": theirs, "amount": 1 }),
    )
    .await;
    assert!(msg.contains("Không tìm thấy"), "{msg}");

    // Delete.
    h.tool(&token, "delete_expense", json!({ "id": id })).await;
    let month = h
        .send(Method::GET, "/api/months/2026/11", &an, None)
        .await
        .json;
    assert_eq!(month["monthTotal"], 0);

    // Every change is logged as made by `an` through MCP.
    let log = h
        .send(Method::GET, "/api/admin/audit", &admin, None)
        .await
        .json;
    let mcp_rows: Vec<&str> = log
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["via"] == "mcp")
        .map(|r| r["action"].as_str().unwrap())
        .collect();
    assert_eq!(
        mcp_rows,
        [
            "expense.delete",
            "expense.update",
            "expense.update",
            "expense.add"
        ]
    );
    assert!(log
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["via"] == "mcp")
        .all(|r| r["actorName"] == "an" && r["ownerName"] == "an"));
}

#[tokio::test]
async fn income_is_read_and_written_on_its_own_side() {
    let h = Harness::new();
    let an = h.session("an").await;
    let (_, token) = h.access_token(&an, "Claude").await;
    add(&h, &an, 70_000, "2026-11-24").await;

    // Both sides are listed, each category saying which one it is on.
    let cats = h.tool(&token, "list_categories", json!({})).await;
    let on = |kind: &str| {
        cats.as_array()
            .unwrap()
            .iter()
            .filter(|c| c["kind"] == kind)
            .count()
    };
    assert!(on("expense") > 0 && on("income") > 0, "{cats:?}");
    let id_of = |name: &str| {
        cats.as_array()
            .unwrap()
            .iter()
            .find(|c| c["name"] == name)
            .unwrap()["id"]
            .as_i64()
            .unwrap()
    };

    // An income category makes the new record an income.
    let saved = h
        .tool(
            &token,
            "add_expense",
            json!({ "amount": 15_000_000, "category_id": id_of("Lương"), "spent_on": "2026-11-24" }),
        )
        .await;
    assert_eq!(saved["kind"], "income", "{saved:?}");

    let november = json!({ "from": "2026-11-01", "to": "2026-11-30" });
    let amounts = |v: Value| -> Vec<i64> {
        v.as_array()
            .unwrap()
            .iter()
            .map(|e| e["amount"].as_i64().unwrap())
            .collect()
    };
    let spent = h.tool(&token, "list_expenses", november.clone()).await;
    assert_eq!(amounts(spent), [70_000]);
    let earned = h.tool(&token, "list_incomes", november.clone()).await;
    assert_eq!(amounts(earned), [15_000_000]);

    // The totals keep meaning spending.
    for tool in ["daily_totals", "monthly_totals"] {
        let totals = h.tool(&token, tool, november.clone()).await;
        assert_eq!(totals.as_array().unwrap().len(), 1, "{tool}: {totals:?}");
        assert_eq!(totals[0]["total"], 70_000, "{tool}: {totals:?}");
    }

    h.tool(&token, "delete_expense", json!({ "id": saved["id"] }))
        .await;
    let earned = h.tool(&token, "list_incomes", november).await;
    assert_eq!(earned, json!([]));
}

#[tokio::test]
async fn an_income_never_matches_a_bank_debit() {
    let h = Harness::new();
    let an = h.session("an").await;
    let (_, token) = h.access_token(&an, "Claude").await;
    let income = h
        .send(Method::GET, "/api/categories/income", &an, None)
        .await
        .json[0]["id"]
        .as_i64()
        .unwrap();
    h.tool(
        &token,
        "add_expense",
        json!({ "amount": 500_000, "category_id": income, "spent_on": "2026-11-24" }),
    )
    .await;

    // Same amount, same day, opposite direction: the payment is still unrecorded.
    let report = h
        .tool(
            &token,
            "reconcile_statement",
            json!({ "lines": [{ "date": "2026-11-24", "amount": 500_000 }] }),
        )
        .await;
    assert_eq!(report["matched"], json!([]));
    assert_eq!(report["missingInLedger"][0]["amount"], 500_000);
    assert_eq!(report["missingInStatement"], json!([]));
    assert_eq!(report["ledgerTotal"], 0);
}
