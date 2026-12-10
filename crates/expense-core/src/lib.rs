//! Shared core of Expense Tracker.
//!
//! - [`model`]: the JSON types every part exchanges (server API, web UI, desktop app)
//!   and the input rules they share.
//! - [`store`] (feature `sqlite`): the server's multi-user SQLite store. Every query
//!   takes `&Connection` plus the acting user's id, so one user can never read or
//!   change another user's rows, and the functions test against an in-memory database.
//! - [`reconcile`]: compares the expense book with a bank statement (pure).
//! - [`legacy`] (feature `sqlite`): imports a v0.1.0 single-user `data.db`.
//! - [`audit`] (feature `sqlite`): the append-only change log and the logged
//!   operations every change goes through.

pub mod model;
pub mod reconcile;

#[cfg(feature = "sqlite")]
pub mod audit;
#[cfg(feature = "sqlite")]
pub mod legacy;
#[cfg(feature = "sqlite")]
pub mod store;

pub use model::{Category, Expense, MonthData, User};
