//! `/mcp`: the account's expense book as an MCP server (Streamable HTTP), so an AI
//! assistant such as Claude can read it, compare it with a bank statement and fix
//! it on the owner's behalf.
//!
//! - Auth: `Authorization: Bearer <personal access token>` (created in the app's
//!   Settings). A login session does not open `/mcp`, and an access token does not
//!   open `/api`: the two live in different tables.
//! - Stateless: every POST stands alone, so nothing is kept between requests and a
//!   server restart drops no client.
//! - Every tool acts as the token's owner, through the same store and change-log
//!   functions as the REST API.

use crate::auth;
use crate::error::ApiError;
use crate::state::AppState;
use axum::extract::{Request, State};
use axum::http::header::WWW_AUTHENTICATE;
use axum::http::HeaderValue;
use axum::middleware::{from_fn_with_state, Next};
use axum::response::{IntoResponse, Response};
use axum::Router;
use expense_core::audit::{self, Actor};
use expense_core::model::Kind;
use expense_core::reconcile::{self, StatementLine};
use expense_core::store;
use expense_core::User;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{Implementation, ServerCapabilities, ServerConfig};
use rmcp::schemars::{self, JsonSchema};
use rmcp::service::{RequestContext, RoleServer};
use rmcp::transport::streamable_http_server::session::never::NeverSessionManager;
use rmcp::transport::streamable_http_server::{StreamableHttpServerConfig, StreamableHttpService};
use rmcp::{tool, tool_handler, tool_router, ServerHandler};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// The account a request acts for, put into the request by [`require_token`].
#[derive(Debug, Clone)]
struct McpUser(User);

const INSTRUCTIONS: &str = "Sổ chi tiêu cá nhân (Quản lý chi tiêu). Số tiền là số nguyên VND \
dương, ngày dạng YYYY-MM-DD. Mọi công cụ chỉ thấy và sửa dữ liệu của chủ token. \
Sổ có hai phía, chi và thu; một khoản thuộc phía nào là do danh mục của nó (kind: expense = \
chi, income = thu). list_expenses và các công cụ tính tổng chỉ gồm khoản chi; khoản thu đọc \
bằng list_incomes. \
Đối chiếu sao kê ngân hàng: đọc file sao kê, lấy các dòng tiền RA (cột Nợ/Debit), đổi ngày \
sang YYYY-MM-DD và số tiền sang số nguyên (bỏ dấu phẩy/chấm ngăn cách), rồi gọi \
reconcile_statement. Bỏ qua tiền vào (Có/Credit) và lãi: đối chiếu chỉ xét khoản chi. \
Trình bày kết quả, hỏi chủ tài khoản trước khi thêm, sửa hay xóa khoản nào.";

/// A date range, both ends included.
#[derive(Debug, Deserialize, JsonSchema)]
struct Range {
    /// First day, YYYY-MM-DD.
    from: String,
    /// Last day, YYYY-MM-DD (included).
    to: String,
}

/// One debit (money out) of the bank statement.
#[derive(Debug, Deserialize, JsonSchema)]
struct Line {
    /// Booking day, YYYY-MM-DD.
    date: String,
    /// Amount in whole VND, positive (e.g. "132,000" -> 132000).
    amount: i64,
    /// The bank's description of the transaction.
    #[serde(default)]
    description: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
struct ReconcileArgs {
    /// The statement's debit lines (money out only).
    lines: Vec<Line>,
    /// How many days apart a bank line and an expense of the same amount may be and
    /// still match (0-7). Default 1: card payments are often booked a day late.
    #[serde(default = "default_window")]
    day_window: i64,
}

fn default_window() -> i64 {
    1
}

#[derive(Debug, Deserialize, JsonSchema)]
struct NewExpense {
    /// Whole VND, greater than 0.
    amount: i64,
    /// A category id from list_categories. Its kind decides the side: an income
    /// category makes this an income.
    category_id: i64,
    /// YYYY-MM-DD.
    spent_on: String,
    /// Optional note.
    #[serde(default)]
    note: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
struct ExpenseEdit {
    /// The expense or income to change.
    id: i64,
    /// New amount (whole VND); omit to keep.
    amount: Option<i64>,
    /// New category id; omit to keep. One of the other kind moves the record to
    /// that side.
    category_id: Option<i64>,
    /// New day, YYYY-MM-DD; omit to keep.
    spent_on: Option<String>,
    /// New note; omit to keep, "" to clear.
    note: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
struct ExpenseId {
    /// The expense or income to delete.
    id: i64,
}

#[derive(Clone)]
pub struct ExpenseMcp {
    state: AppState,
    tool_router: rmcp::handler::server::router::tool::ToolRouter<Self>,
}

/// Tool results are JSON text, so the assistant reads exact numbers.
fn json<T: Serialize>(value: &T) -> Result<String, String> {
    serde_json::to_string(value).map_err(|e| format!("Lỗi máy chủ: {e}"))
}

impl ExpenseMcp {
    fn new(state: AppState) -> Self {
        Self {
            state,
            tool_router: Self::tool_router(),
        }
    }

    /// The token's owner. [`require_token`] guarantees one on every request that
    /// reaches a tool.
    fn user(ctx: &RequestContext<RoleServer>) -> Result<User, String> {
        ctx.extensions
            .get::<axum::http::request::Parts>()
            .and_then(|p| p.extensions.get::<McpUser>())
            .map(|u| u.0.clone())
            .ok_or_else(|| "Chưa xác thực.".to_string())
    }

    /// Run a store call on the blocking pool; a refusal comes back as the store's
    /// Vietnamese sentence, which the assistant shows or acts on.
    async fn db<T, F>(&self, f: F) -> Result<T, String>
    where
        T: Send + 'static,
        F: FnOnce(&rusqlite::Connection) -> Result<T, String> + Send + 'static,
    {
        self.state.db(f).await.map_err(|e| e.message)
    }
}

#[tool_router]
impl ExpenseMcp {
    #[tool(
        description = "Danh sách danh mục của tài khoản: id, name, icon, kind (expense = chi, \
                       income = thu). Danh mục chi đứng trước."
    )]
    async fn list_categories(&self, ctx: RequestContext<RoleServer>) -> Result<String, String> {
        let u = Self::user(&ctx)?.id;
        json(
            &self
                .db(move |c| {
                    let mut all = store::categories(c, u, Kind::Expense)?;
                    all.extend(store::categories(c, u, Kind::Income)?);
                    Ok(all)
                })
                .await?,
        )
    }

    #[tool(
        description = "Các khoản chi trong khoảng ngày (tối đa 366 ngày), cũ trước: id, amount, \
                       categoryId, categoryName, spentOn, note."
    )]
    async fn list_expenses(
        &self,
        Parameters(Range { from, to }): Parameters<Range>,
        ctx: RequestContext<RoleServer>,
    ) -> Result<String, String> {
        let u = Self::user(&ctx)?.id;
        json(
            &self
                .db(move |c| store::expenses_between(c, u, Kind::Expense, &from, &to))
                .await?,
        )
    }

    #[tool(
        description = "Các khoản thu trong khoảng ngày (tối đa 366 ngày), cũ trước; cùng các \
                       trường như list_expenses."
    )]
    async fn list_incomes(
        &self,
        Parameters(Range { from, to }): Parameters<Range>,
        ctx: RequestContext<RoleServer>,
    ) -> Result<String, String> {
        let u = Self::user(&ctx)?.id;
        json(
            &self
                .db(move |c| store::expenses_between(c, u, Kind::Income, &from, &to))
                .await?,
        )
    }

    #[tool(
        description = "Tổng chi theo từng ngày trong khoảng (tối đa 366 ngày); ngày không chi \
                       không có trong kết quả."
    )]
    async fn daily_totals(
        &self,
        Parameters(Range { from, to }): Parameters<Range>,
        ctx: RequestContext<RoleServer>,
    ) -> Result<String, String> {
        let u = Self::user(&ctx)?.id;
        json(
            &self
                .db(move |c| store::day_totals_between(c, u, Kind::Expense, &from, &to))
                .await?,
        )
    }

    #[tool(description = "Tổng chi theo từng tháng (YYYY-MM) trong khoảng ngày.")]
    async fn monthly_totals(
        &self,
        Parameters(Range { from, to }): Parameters<Range>,
        ctx: RequestContext<RoleServer>,
    ) -> Result<String, String> {
        let u = Self::user(&ctx)?.id;
        json(
            &self
                .db(move |c| store::month_totals_between(c, u, Kind::Expense, &from, &to))
                .await?,
        )
    }

    #[tool(
        description = "Đối chiếu sổ chi tiêu với các dòng tiền ra của sao kê ngân hàng. Khớp theo \
                       số tiền, cùng ngày trước rồi lệch tối đa day_window ngày. Trả về: matched, \
                       missingInLedger (có trong sao kê, thiếu trong sổ), missingInStatement (có \
                       trong sổ, không có trong sao kê: tiền mặt hoặc nhập sai), dayDiffs (ngày có \
                       tổng lệch), bankTotal, ledgerTotal. Không thay đổi dữ liệu."
    )]
    async fn reconcile_statement(
        &self,
        Parameters(args): Parameters<ReconcileArgs>,
        ctx: RequestContext<RoleServer>,
    ) -> Result<String, String> {
        let u = Self::user(&ctx)?.id;
        let lines: Vec<StatementLine> = args
            .lines
            .into_iter()
            .map(|l| StatementLine {
                date: l.date.trim().to_string(),
                amount: l.amount,
                description: l.description,
            })
            .collect();
        let window = args.day_window;
        let (from, to) = reconcile::statement_range(&lines, window)?;
        // Widen by the window so a payment logged just outside the statement can
        // still match one of its lines.
        let widen = |d: &str, by: i64| {
            reconcile::date_of(reconcile::day_number(d).unwrap_or_default() + by)
        };
        let (wide_from, wide_to) = (widen(&from, -window), widen(&to, window));
        let expenses = self
            .db(move |c| store::expenses_in_range(c, u, Kind::Expense, &wide_from, &wide_to))
            .await?;
        json(&reconcile::reconcile(&lines, &expenses, window)?)
    }

    #[tool(
        description = "Thêm một khoản chi, hoặc khoản thu nếu category_id là danh mục thu (ghi vào \
                       nhật ký thay đổi). Trả về khoản đã lưu."
    )]
    async fn add_expense(
        &self,
        Parameters(e): Parameters<NewExpense>,
        ctx: RequestContext<RoleServer>,
    ) -> Result<String, String> {
        let user = Self::user(&ctx)?;
        let (u, actor) = (user.id, Actor::mcp(&user));
        let saved = self
            .db(move |c| {
                let id = audit::add_expense(
                    c,
                    &actor,
                    u,
                    e.amount,
                    e.category_id,
                    e.spent_on.trim(),
                    e.note.trim(),
                )?;
                store::expense_by_id(c, u, id)
            })
            .await?;
        json(&saved)
    }

    #[tool(
        description = "Sửa một khoản chi hoặc khoản thu theo id; chỉ đổi các trường được gửi (ghi \
                       vào nhật ký thay đổi). Trả về khoản đó sau khi sửa."
    )]
    async fn update_expense(
        &self,
        Parameters(edit): Parameters<ExpenseEdit>,
        ctx: RequestContext<RoleServer>,
    ) -> Result<String, String> {
        let user = Self::user(&ctx)?;
        let (u, actor) = (user.id, Actor::mcp(&user));
        let saved = self
            .db(move |c| {
                store::atomic(c, |c| {
                    let before = store::expense_by_id(c, u, edit.id)?
                        .ok_or_else(|| store::MISSING_EDIT.to_string())?;
                    let spent_on = edit.spent_on.as_deref().map(str::trim);
                    let note = edit.note.as_deref().map(str::trim);
                    audit::update_expense(
                        c,
                        &actor,
                        u,
                        edit.id,
                        edit.amount.unwrap_or(before.amount),
                        edit.category_id.unwrap_or(before.category_id),
                        spent_on.unwrap_or(&before.spent_on),
                        note.unwrap_or(&before.note),
                    )?;
                    store::expense_by_id(c, u, edit.id)
                })
            })
            .await?;
        json(&saved)
    }

    #[tool(description = "Xóa một khoản chi hoặc khoản thu theo id (ghi vào nhật ký thay đổi).")]
    async fn delete_expense(
        &self,
        Parameters(ExpenseId { id }): Parameters<ExpenseId>,
        ctx: RequestContext<RoleServer>,
    ) -> Result<String, String> {
        let user = Self::user(&ctx)?;
        let (u, actor) = (user.id, Actor::mcp(&user));
        self.db(move |c| audit::remove_expense(c, &actor, u, id))
            .await?;
        json(&serde_json::json!({ "deleted": id }))
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for ExpenseMcp {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(
                Implementation::new("expense-tracker", env!("CARGO_PKG_VERSION"))
                    .with_title("Quản lý chi tiêu"),
            )
            .with_instructions(INSTRUCTIONS)
    }
}

/// Let a request through only with a live access token, carrying its owner.
async fn require_token(State(state): State<AppState>, mut req: Request, next: Next) -> Response {
    let Some(token) = auth::bearer_token(req.headers()) else {
        return unauthorized();
    };
    let hash = auth::token_hash(&token);
    match state
        .db(move |conn| store::access_token_user(conn, &hash))
        .await
    {
        Ok(Some(user)) => {
            req.extensions_mut().insert(McpUser(user));
            next.run(req).await
        }
        Ok(None) => unauthorized(),
        Err(e) => e.into_response(),
    }
}

fn unauthorized() -> Response {
    let mut res = ApiError::new(
        axum::http::StatusCode::UNAUTHORIZED,
        "Thiếu hoặc sai token truy cập. Tạo token trong Cài đặt của ứng dụng.",
    )
    .into_response();
    res.headers_mut()
        .insert(WWW_AUTHENTICATE, HeaderValue::from_static("Bearer"));
    res
}

/// The `/mcp` route.
///
/// rmcp's `Host` allow-list (a defence against DNS rebinding for unauthenticated
/// local servers) is off: this server is reached as `localhost`, its LAN name and
/// its tunnel hostname, and every request already needs a bearer token that a
/// rebinding page cannot know.
pub fn router(state: AppState) -> Router<AppState> {
    let for_tools = state.clone();
    let service = StreamableHttpService::new(
        move || Ok(ExpenseMcp::new(for_tools.clone())),
        Arc::new(NeverSessionManager::default()),
        StreamableHttpServerConfig::default()
            .with_legacy_session_mode(false)
            .with_json_response(true)
            .with_sse_keep_alive(None)
            .disable_allowed_hosts(),
    );
    Router::new()
        .route_service("/mcp", service)
        .layer(from_fn_with_state(state, require_token))
}
