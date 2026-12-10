//! Standalone server of Expense Tracker.
//!
//! Owns the multi-user SQLite store and serves, from one origin:
//! - `/api/...`: the REST API ([`api`]);
//! - `/mcp`: the MCP endpoint for AI assistants, opened by an access token ([`mcp`]);
//! - `/downloads/<file>`: the desktop installers ([`downloads`]);
//! - everything else: the React web app, embedded at build time ([`web`]).
//!
//! Meant to listen on localhost behind a Cloudflare Tunnel, which provides HTTPS.

pub mod api;
pub mod auth;
pub mod cli;
pub mod downloads;
pub mod error;
pub mod install;
pub mod lan;
pub mod mcp;
pub mod state;
pub mod web;

use axum::extract::{Request, State};
use axum::http::header::{
    HeaderName, AUTHORIZATION, CONTENT_SECURITY_POLICY, REFERRER_POLICY, SET_COOKIE,
    X_CONTENT_TYPE_OPTIONS, X_FRAME_OPTIONS,
};
use axum::http::HeaderValue;
use axum::middleware::{from_fn_with_state, map_response, Next};
use axum::response::Response;
use axum::routing::get;
use axum::Router;
use state::AppState;

/// Everything is same-origin: the bundle, its CSS and the API. Inline `style`
/// attributes are allowed because React sets per-category tints that way.
const CSP: &str = "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; \
                   img-src 'self' data:; connect-src 'self'; frame-ancestors 'none'; \
                   base-uri 'self'; form-action 'self'";

async fn security_headers(mut res: Response) -> Response {
    let h = res.headers_mut();
    let set = |h: &mut axum::http::HeaderMap, name: HeaderName, value: &'static str| {
        h.entry(name).or_insert(HeaderValue::from_static(value));
    };
    set(h, CONTENT_SECURITY_POLICY, CSP);
    set(h, X_CONTENT_TYPE_OPTIONS, "nosniff");
    set(h, X_FRAME_OPTIONS, "DENY");
    set(h, REFERRER_POLICY, "same-origin");
    res
}

/// Sessions slide on the server with every request; the browser's cookie must
/// slide with them, or an active web user is signed out 30 days after signing in.
/// So a successful API call made with the cookie sends it back with a fresh
/// Max-Age. A failed one (401 for a dead session) renews nothing, and a response
/// that sets the cookie itself (sign-in, sign-out) is left alone.
async fn renew_session_cookie(State(state): State<AppState>, req: Request, next: Next) -> Response {
    let token = if req.headers().contains_key(AUTHORIZATION) {
        None
    } else {
        auth::cookie_token(req.headers())
    };
    let mut res = next.run(req).await;
    if let Some(token) = token {
        if res.status().is_success() && !res.headers().contains_key(SET_COOKIE) {
            if let Ok(v) =
                HeaderValue::from_str(&auth::session_cookie(&token, state.config.secure_cookie))
            {
                res.headers_mut().insert(SET_COOKIE, v);
            }
        }
    }
    res
}

/// The whole HTTP application.
pub fn app(state: AppState) -> Router {
    Router::new()
        .nest(
            "/api",
            api::router().layer(from_fn_with_state(state.clone(), renew_session_cookie)),
        )
        .merge(mcp::router(state.clone()))
        .route("/downloads/{name}", get(downloads::file))
        .fallback(web::serve)
        .layer(map_response(security_headers))
        .with_state(state)
}
