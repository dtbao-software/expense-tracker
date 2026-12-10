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
use expense_core::store;
use expense_core::User;
use rmcp::model::{ServerCapabilities, ServerConfig};
use rmcp::service::{RequestContext, RoleServer};
use rmcp::transport::streamable_http_server::session::never::NeverSessionManager;
use rmcp::transport::streamable_http_server::{StreamableHttpServerConfig, StreamableHttpService};
use rmcp::{tool, tool_handler, tool_router, ServerHandler};
use serde::Serialize;
use std::sync::Arc;

/// The account a request acts for, put into the request by [`require_token`].
#[derive(Debug, Clone)]
struct McpUser(User);

const INSTRUCTIONS: &str = "Sổ chi tiêu cá nhân (Quản lý chi tiêu). Số tiền là số nguyên VND, \
ngày dạng YYYY-MM-DD. Mọi công cụ chỉ thấy và sửa dữ liệu của chủ token.";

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
    #[tool(description = "Danh sách danh mục chi tiêu của tài khoản (id, tên, biểu tượng).")]
    async fn list_categories(&self, ctx: RequestContext<RoleServer>) -> Result<String, String> {
        let u = Self::user(&ctx)?.id;
        json(&self.db(move |c| store::all_categories(c, u)).await?)
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for ExpenseMcp {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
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
