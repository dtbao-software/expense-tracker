//! Standalone server of Quản lý chi tiêu.
//!
//! Owns the multi-user SQLite store and serves, from one origin:
//! - `/api/...`: the REST API ([`api`]);
//! - `/downloads/<file>`: the desktop installers ([`downloads`]);
//! - everything else: the React web app, embedded at build time ([`web`]).
//!
//! Meant to listen on localhost behind a Cloudflare Tunnel, which provides HTTPS.

pub mod api;
pub mod auth;
pub mod cli;
pub mod downloads;
pub mod error;
pub mod state;
pub mod web;

use axum::http::header::{
    HeaderName, CONTENT_SECURITY_POLICY, REFERRER_POLICY, X_CONTENT_TYPE_OPTIONS, X_FRAME_OPTIONS,
};
use axum::http::HeaderValue;
use axum::middleware::map_response;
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

/// The whole HTTP application.
pub fn app(state: AppState) -> Router {
    Router::new()
        .nest("/api", api::router())
        .route("/downloads/{name}", get(downloads::file))
        .fallback(web::serve)
        .layer(map_response(security_headers))
        .with_state(state)
}
