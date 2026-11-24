//! Shared server state: the one SQLite connection, the runtime configuration and
//! the login throttle.

use crate::auth::{LoginLimiter, PasswordHashing};
use crate::error::{ApiError, ApiResult};
use rusqlite::Connection;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone)]
pub struct Config {
    /// Folder whose files are offered at `/downloads/<file>` (the app installers).
    pub downloads_dir: PathBuf,
    /// Add `Secure` to the session cookie. On when the public URL is https, which is
    /// the Cloudflare Tunnel case; off for plain-http local testing.
    pub secure_cookie: bool,
}

#[derive(Clone)]
pub struct AppState {
    db: Arc<Mutex<Connection>>,
    pub config: Arc<Config>,
    pub limiter: Arc<LoginLimiter>,
    pub hashing: PasswordHashing,
}

impl AppState {
    pub fn new(conn: Connection, config: Config, hashing: PasswordHashing) -> Self {
        Self {
            db: Arc::new(Mutex::new(conn)),
            config: Arc::new(config),
            limiter: Arc::new(LoginLimiter::default()),
            hashing,
        }
    }

    /// Run `f` with the connection on the blocking pool, so SQLite I/O never stalls
    /// the async workers. SQL functions take `&Connection`; handlers only forward.
    pub async fn db<T, F>(&self, f: F) -> ApiResult<T>
    where
        T: Send + 'static,
        F: FnOnce(&Connection) -> Result<T, String> + Send + 'static,
    {
        let db = self.db.clone();
        tokio::task::spawn_blocking(move || {
            let guard = db
                .lock()
                .map_err(|_| "Lỗi cơ sở dữ liệu: kết nối đang bị khóa.".to_string())?;
            f(&guard)
        })
        .await
        .map_err(|e| ApiError::internal(format!("Lỗi máy chủ: {e}")))?
        .map_err(ApiError::from_store)
    }
}
