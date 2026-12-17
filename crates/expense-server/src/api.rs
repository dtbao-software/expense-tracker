//! The REST API under `/api`. JSON in and out, camelCase, the same shapes the
//! desktop app's Tauri commands returned in v0.1.0.

use crate::auth::{self, AdminUser, AuthUser, SESSION_TTL_SECS};
use crate::error::{ApiError, ApiResult};
use crate::state::AppState;
use axum::extract::{Path, State};
use axum::http::header::SET_COOKIE;
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::IntoResponse;
use axum::routing::{get, post, put};
use axum::{Json, Router};
use expense_core::audit::{self, Actor};
use expense_core::model::{check_password_strength, normalize_username, Kind};
use expense_core::model::{AccessToken, AuditEntry, CategoryTotal, FrequentAmount, PeriodTotal};
use expense_core::store;
use expense_core::{Category, MonthData, User};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::BTreeMap;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/health", get(health))
        .route("/downloads", get(crate::downloads::list))
        .route("/auth/login", post(login))
        .route("/auth/logout", post(logout))
        .route("/auth/me", get(me))
        .route("/auth/password", post(change_password))
        .route("/months/{year}/{month}", get(month))
        .route("/days/{date}/total", get(day_total))
        .route("/suggestions", get(suggestions))
        .route("/stats/days/{from}/{to}", get(stats_days))
        .route("/stats/months/{from}/{to}", get(stats_months))
        .route("/stats/categories/{from}/{to}", get(stats_categories))
        .route("/stats/income/days/{from}/{to}", get(income_stats_days))
        .route("/stats/income/months/{from}/{to}", get(income_stats_months))
        .route(
            "/stats/income/categories/{from}/{to}",
            get(income_stats_categories),
        )
        .route("/expenses", post(add_expense))
        .route("/expenses/{id}", put(update_expense).delete(delete_expense))
        .route("/categories", get(list_categories).post(add_category))
        .route("/categories/income", get(list_income_categories))
        .route(
            "/categories/{id}",
            put(update_category).delete(delete_category),
        )
        .route("/account/tokens", get(list_tokens).post(create_token))
        .route("/account/tokens/{id}", axum::routing::delete(revoke_token))
        .route("/settings", get(get_settings))
        .route("/settings/{key}", put(set_setting))
        .route("/admin/users", get(list_users).post(create_user))
        .route("/admin/users/{id}/password", post(reset_password))
        .route("/admin/audit", get(audit_latest))
        .route("/admin/audit/before/{id}", get(audit_before))
        .fallback(|| async { ApiError::new(StatusCode::NOT_FOUND, "Không có API này.") })
        .layer(axum::middleware::map_response(json_errors))
}

/// Errors axum raises before a handler runs (a path segment that is not a
/// number, a body missing a field, a method the route does not take) come as
/// English text or an empty body. The clients show `{ "error" }`, so every non-JSON
/// error under /api is rewritten into that shape, in Vietnamese.
async fn json_errors(res: axum::response::Response) -> axum::response::Response {
    let status = res.status();
    if !(status.is_client_error() || status.is_server_error()) {
        return res;
    }
    let is_json = res
        .headers()
        .get(axum::http::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.contains("json"));
    if is_json {
        return res;
    }
    let message = match status {
        StatusCode::BAD_REQUEST => "Yêu cầu không hợp lệ.",
        StatusCode::NOT_FOUND => "Không có API này.",
        StatusCode::METHOD_NOT_ALLOWED => "Phương thức này không được hỗ trợ.",
        StatusCode::PAYLOAD_TOO_LARGE => "Dữ liệu gửi lên quá lớn.",
        StatusCode::UNSUPPORTED_MEDIA_TYPE => "Dữ liệu gửi lên phải ở dạng JSON.",
        StatusCode::UNPROCESSABLE_ENTITY => "Dữ liệu gửi lên thiếu hoặc sai trường.",
        s if s.is_server_error() => "Lỗi máy chủ. Hãy thử lại sau.",
        _ => "Yêu cầu không được chấp nhận.",
    };
    ApiError::new(status, message).into_response()
}

#[derive(Serialize)]
struct Id {
    id: i64,
}

async fn health() -> Json<serde_json::Value> {
    Json(json!({ "ok": true, "version": env!("CARGO_PKG_VERSION") }))
}

// --- auth -------------------------------------------------------------------

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LoginBody {
    username: String,
    password: String,
    /// `"desktop"`: return the token in the body (bearer use). Anything else: set
    /// the HttpOnly cookie and never expose the token to page script.
    #[serde(default)]
    client: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LoginReply {
    user: User,
    #[serde(skip_serializing_if = "Option::is_none")]
    token: Option<String>,
}

async fn login(
    State(state): State<AppState>,
    Json(body): Json<LoginBody>,
) -> ApiResult<impl IntoResponse> {
    let wrong = || ApiError::new(StatusCode::UNAUTHORIZED, "Sai tên tài khoản hoặc mật khẩu.");
    // A name no account can have is refused before it costs a hash or a limiter
    // entry; that reveals nothing, since such an account cannot exist.
    let Ok(username) = normalize_username(&body.username) else {
        return Err(wrong());
    };
    state.limiter.begin(&username)?;

    let name = username.clone();
    let record = state
        .db(move |conn| store::user_by_name(conn, &name))
        .await?;
    let ok = state
        .verify_password(
            body.password,
            record.as_ref().map(|r| r.password_hash.clone()),
        )
        .await;
    let Some(record) = record.filter(|_| ok) else {
        return Err(wrong());
    };
    state.limiter.succeed(&username);

    let token = auth::new_token();
    let hash = auth::token_hash(&token);
    let user_id = record.user.id;
    let expires = auth::now_secs() + SESSION_TTL_SECS;
    state
        .db(move |conn| store::insert_session(conn, &hash, user_id, expires))
        .await?;

    let desktop = body.client.as_deref() == Some("desktop");
    let mut headers = HeaderMap::new();
    if !desktop {
        let cookie = auth::session_cookie(&token, state.config.secure_cookie);
        headers.insert(
            SET_COOKIE,
            HeaderValue::from_str(&cookie).map_err(|e| ApiError::internal(e.to_string()))?,
        );
    }
    Ok((
        headers,
        Json(LoginReply {
            user: record.user,
            token: desktop.then_some(token),
        }),
    ))
}

async fn logout(State(state): State<AppState>, auth: AuthUser) -> ApiResult<impl IntoResponse> {
    let hash = auth.token_hash;
    state
        .db(move |conn| store::delete_session(conn, &hash))
        .await?;
    let mut headers = HeaderMap::new();
    headers.insert(
        SET_COOKIE,
        HeaderValue::from_str(&auth::clear_cookie(state.config.secure_cookie))
            .map_err(|e| ApiError::internal(e.to_string()))?,
    );
    Ok((headers, StatusCode::NO_CONTENT))
}

async fn me(auth: AuthUser) -> Json<User> {
    Json(auth.user)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PasswordChange {
    current: String,
    new: String,
}

/// Ends every other session of the user; the one making the change stays signed in.
async fn change_password(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(body): Json<PasswordChange>,
) -> ApiResult<StatusCode> {
    check_password_strength(&body.new).map_err(|m| ApiError::new(StatusCode::BAD_REQUEST, m))?;
    // Guessing the current password from a borrowed session is throttled exactly
    // like guessing it at the sign-in page (same counter).
    state.limiter.begin(&auth.user.username)?;
    let user_id = auth.user.id;
    let stored = state
        .db(move |conn| store::user_by_id(conn, user_id))
        .await?
        .map(|r| r.password_hash);
    if !state.verify_password(body.current, stored).await {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "Mật khẩu hiện tại không đúng.",
        ));
    }
    state.limiter.succeed(&auth.user.username);
    let hash = state.hash_password(body.new).await?;
    let actor = Actor::user(&auth.user);
    let keep = auth.token_hash;
    let expires = auth::now_secs() + SESSION_TTL_SECS;
    state
        .db(move |conn| {
            store::atomic(conn, |c| {
                audit::change_password(c, &actor, user_id, &hash)?;
                store::insert_session(c, &keep, user_id, expires)
            })
        })
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

// --- expenses ---------------------------------------------------------------

async fn month(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((year, month)): Path<(i32, u32)>,
) -> ApiResult<Json<MonthData>> {
    let u = auth.user.id;
    Ok(Json(
        state
            .db(move |conn| store::month_data(conn, u, year, month))
            .await?,
    ))
}

async fn day_total(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(date): Path<String>,
) -> ApiResult<Json<serde_json::Value>> {
    let u = auth.user.id;
    let total = state
        .db(move |conn| store::day_total(conn, u, &date))
        .await?;
    Ok(Json(json!({ "total": total })))
}

/// Amounts this account keeps logging in the same category, for one-click entry.
async fn suggestions(
    State(state): State<AppState>,
    auth: AuthUser,
) -> ApiResult<Json<Vec<FrequentAmount>>> {
    let u = auth.user.id;
    Ok(Json(
        state
            .db(move |conn| store::frequent_amounts_now(conn, u))
            .await?,
    ))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct NewExpense {
    amount: i64,
    category_id: i64,
    spent_on: String,
    #[serde(default)]
    note: Option<String>,
}

async fn add_expense(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(body): Json<NewExpense>,
) -> ApiResult<(StatusCode, Json<Id>)> {
    let u = auth.user.id;
    let actor = Actor::user(&auth.user);
    let id = state
        .db(move |conn| {
            audit::add_expense(
                conn,
                &actor,
                u,
                body.amount,
                body.category_id,
                &body.spent_on,
                body.note.as_deref().unwrap_or(""),
            )
        })
        .await?;
    Ok((StatusCode::CREATED, Json(Id { id })))
}

/// Replaces every field of an expense; the body is the same shape as a new one.
async fn update_expense(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i64>,
    Json(body): Json<NewExpense>,
) -> ApiResult<StatusCode> {
    let u = auth.user.id;
    let actor = Actor::user(&auth.user);
    state
        .db(move |conn| {
            audit::update_expense(
                conn,
                &actor,
                u,
                id,
                body.amount,
                body.category_id,
                &body.spent_on,
                body.note.as_deref().unwrap_or(""),
            )
        })
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn delete_expense(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i64>,
) -> ApiResult<StatusCode> {
    let u = auth.user.id;
    let actor = Actor::user(&auth.user);
    state
        .db(move |conn| audit::remove_expense(conn, &actor, u, id))
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

// --- categories -------------------------------------------------------------

/// The expense categories only: apps from before income existed offer every category
/// listed here for a new expense.
async fn list_categories(
    State(state): State<AppState>,
    auth: AuthUser,
) -> ApiResult<Json<Vec<Category>>> {
    let u = auth.user.id;
    Ok(Json(
        state
            .db(move |conn| store::categories(conn, u, Kind::Expense))
            .await?,
    ))
}

async fn list_income_categories(
    State(state): State<AppState>,
    auth: AuthUser,
) -> ApiResult<Json<Vec<Category>>> {
    let u = auth.user.id;
    Ok(Json(
        state
            .db(move |conn| store::categories(conn, u, Kind::Income))
            .await?,
    ))
}

// --- stats --------------------------------------------------------------------

/// Spending per day over `from..=to` (at most a year), for the chart.
async fn stats_days(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((from, to)): Path<(String, String)>,
) -> ApiResult<Json<Vec<PeriodTotal>>> {
    let u = auth.user.id;
    Ok(Json(
        state
            .db(move |conn| store::day_totals_between(conn, u, Kind::Expense, &from, &to))
            .await?,
    ))
}

/// Spending per month over `from..=to`.
async fn stats_months(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((from, to)): Path<(String, String)>,
) -> ApiResult<Json<Vec<PeriodTotal>>> {
    let u = auth.user.id;
    Ok(Json(
        state
            .db(move |conn| store::month_totals_between(conn, u, Kind::Expense, &from, &to))
            .await?,
    ))
}

/// Spending per category over `from..=to`, for the month comparison.
async fn stats_categories(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((from, to)): Path<(String, String)>,
) -> ApiResult<Json<Vec<CategoryTotal>>> {
    let u = auth.user.id;
    Ok(Json(
        state
            .db(move |conn| store::category_totals_between(conn, u, Kind::Expense, &from, &to))
            .await?,
    ))
}

/// [`stats_days`] for income.
async fn income_stats_days(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((from, to)): Path<(String, String)>,
) -> ApiResult<Json<Vec<PeriodTotal>>> {
    let u = auth.user.id;
    Ok(Json(
        state
            .db(move |conn| store::day_totals_between(conn, u, Kind::Income, &from, &to))
            .await?,
    ))
}

/// [`stats_months`] for income.
async fn income_stats_months(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((from, to)): Path<(String, String)>,
) -> ApiResult<Json<Vec<PeriodTotal>>> {
    let u = auth.user.id;
    Ok(Json(
        state
            .db(move |conn| store::month_totals_between(conn, u, Kind::Income, &from, &to))
            .await?,
    ))
}

/// [`stats_categories`] for income.
async fn income_stats_categories(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((from, to)): Path<(String, String)>,
) -> ApiResult<Json<Vec<CategoryTotal>>> {
    let u = auth.user.id;
    Ok(Json(
        state
            .db(move |conn| store::category_totals_between(conn, u, Kind::Income, &from, &to))
            .await?,
    ))
}

#[derive(Deserialize)]
struct CategoryBody {
    name: String,
    #[serde(default)]
    icon: Option<String>,
    /// The side; absent means expense for a new category and "keep" for an edit.
    #[serde(default)]
    kind: Option<Kind>,
}

async fn add_category(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(body): Json<CategoryBody>,
) -> ApiResult<(StatusCode, Json<Id>)> {
    let u = auth.user.id;
    let actor = Actor::user(&auth.user);
    let id = state
        .db(move |conn| {
            audit::add_category(
                conn,
                &actor,
                u,
                &body.name,
                body.icon.as_deref().unwrap_or(""),
                body.kind.unwrap_or(Kind::Expense),
            )
        })
        .await?;
    Ok((StatusCode::CREATED, Json(Id { id })))
}

async fn update_category(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i64>,
    Json(body): Json<CategoryBody>,
) -> ApiResult<StatusCode> {
    let u = auth.user.id;
    let actor = Actor::user(&auth.user);
    state
        .db(move |conn| {
            audit::update_category(
                conn,
                &actor,
                u,
                id,
                &body.name,
                body.icon.as_deref().unwrap_or(""),
                body.kind,
            )
        })
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn delete_category(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i64>,
) -> ApiResult<StatusCode> {
    let u = auth.user.id;
    let actor = Actor::user(&auth.user);
    state
        .db(move |conn| audit::remove_category(conn, &actor, u, id))
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

// --- access tokens (for /mcp) ----------------------------------------------

async fn list_tokens(
    State(state): State<AppState>,
    auth: AuthUser,
) -> ApiResult<Json<Vec<AccessToken>>> {
    let u = auth.user.id;
    Ok(Json(
        state
            .db(move |conn| store::list_access_tokens(conn, u))
            .await?,
    ))
}

#[derive(Deserialize)]
struct TokenBody {
    label: String,
}

#[derive(Serialize)]
struct NewToken {
    id: i64,
    label: String,
    /// The secret, shown this once; the server keeps only its digest.
    token: String,
}

async fn create_token(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(body): Json<TokenBody>,
) -> ApiResult<Json<NewToken>> {
    let u = auth.user.id;
    let actor = Actor::user(&auth.user);
    let token = auth::new_access_token();
    let hash = auth::token_hash(&token);
    let label = body.label.trim().to_string();
    let stored = label.clone();
    let id = state
        .db(move |conn| audit::create_access_token(conn, &actor, u, &hash, &stored))
        .await?;
    Ok(Json(NewToken { id, label, token }))
}

async fn revoke_token(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<i64>,
) -> ApiResult<StatusCode> {
    let u = auth.user.id;
    let actor = Actor::user(&auth.user);
    state
        .db(move |conn| audit::revoke_access_token(conn, &actor, u, id))
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

// --- settings ---------------------------------------------------------------

async fn get_settings(
    State(state): State<AppState>,
    auth: AuthUser,
) -> ApiResult<Json<BTreeMap<String, String>>> {
    let u = auth.user.id;
    Ok(Json(
        state.db(move |conn| store::all_settings(conn, u)).await?,
    ))
}

#[derive(Deserialize)]
struct SettingBody {
    value: String,
}

async fn set_setting(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(key): Path<String>,
    Json(body): Json<SettingBody>,
) -> ApiResult<StatusCode> {
    let u = auth.user.id;
    let actor = Actor::user(&auth.user);
    state
        .db(move |conn| audit::put_setting(conn, &actor, u, &key, &body.value))
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

// --- admin ------------------------------------------------------------------

async fn list_users(
    State(state): State<AppState>,
    _admin: AdminUser,
) -> ApiResult<Json<Vec<User>>> {
    Ok(Json(state.db(store::list_users).await?))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct NewUser {
    username: String,
    password: String,
    #[serde(default)]
    is_admin: bool,
}

async fn create_user(
    State(state): State<AppState>,
    admin: AdminUser,
    Json(body): Json<NewUser>,
) -> ApiResult<(StatusCode, Json<Id>)> {
    let username = normalize_username(&body.username)
        .map_err(|m| ApiError::new(StatusCode::BAD_REQUEST, m))?;
    check_password_strength(&body.password)
        .map_err(|m| ApiError::new(StatusCode::BAD_REQUEST, m))?;
    let hash = state.hash_password(body.password).await?;
    let is_admin = body.is_admin;
    let actor = Actor::user(&admin.0.user);
    let id = state
        .db(move |conn| audit::create_user(conn, &actor, &username, &hash, is_admin))
        .await?;
    Ok((StatusCode::CREATED, Json(Id { id })))
}

#[derive(Deserialize)]
struct NewPassword {
    password: String,
}

/// Sets a user's password and ends all of that user's sessions.
async fn reset_password(
    State(state): State<AppState>,
    admin: AdminUser,
    Path(id): Path<i64>,
    Json(body): Json<NewPassword>,
) -> ApiResult<StatusCode> {
    check_password_strength(&body.password)
        .map_err(|m| ApiError::new(StatusCode::BAD_REQUEST, m))?;
    let hash = state.hash_password(body.password).await?;
    let actor = Actor::user(&admin.0.user);
    state
        .db(move |conn| audit::reset_password(conn, &actor, id, &hash))
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// The newest page of the change log, every account. Read-only: no route edits or
/// deletes it, and the table itself refuses both.
async fn audit_latest(
    State(state): State<AppState>,
    _admin: AdminUser,
) -> ApiResult<Json<Vec<AuditEntry>>> {
    Ok(Json(
        state
            .db(|conn| audit::list(conn, None, audit::PAGE_SIZE))
            .await?,
    ))
}

/// The page of rows older than `id` ("Xem thêm").
async fn audit_before(
    State(state): State<AppState>,
    _admin: AdminUser,
    Path(id): Path<i64>,
) -> ApiResult<Json<Vec<AuditEntry>>> {
    Ok(Json(
        state
            .db(move |conn| audit::list(conn, Some(id), audit::PAGE_SIZE))
            .await?,
    ))
}
