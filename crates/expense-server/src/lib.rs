//! Standalone server of Quản lý chi tiêu.
//!
//! Owns the multi-user SQLite store, serves the REST API under `/api`, and (from
//! the web module) the React app and the desktop installers. Meant to listen on
//! localhost behind a Cloudflare Tunnel, which provides HTTPS.

pub mod api;
pub mod auth;
pub mod cli;
pub mod error;
pub mod state;

use axum::Router;
use state::AppState;

/// The whole HTTP application.
pub fn app(state: AppState) -> Router {
    Router::new().nest("/api", api::router()).with_state(state)
}
