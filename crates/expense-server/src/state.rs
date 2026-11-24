//! Shared server state: the one SQLite connection, the runtime configuration and
//! the login throttle.

use crate::auth::{LoginLimiter, PasswordHashing};
use crate::error::{ApiError, ApiResult};
use rusqlite::Connection;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};
use tokio::sync::Semaphore;

#[derive(Debug, Clone)]
pub struct Config {
    /// Folder whose files are offered at `/downloads/<file>` (the app installers).
    pub downloads_dir: PathBuf,
    /// Add `Secure` to the session cookie. On when the public URL is https, which is
    /// the Cloudflare Tunnel case; off for plain-http local testing.
    pub secure_cookie: bool,
}

/// Password hashes computed at once, at most. Each argon2 run takes ~19 MiB and a
/// CPU for tens of milliseconds; without a cap a burst of unauthenticated logins
/// could exhaust memory and starve the blocking pool the database also uses.
const MAX_CONCURRENT_HASHES: usize = 8;

#[derive(Clone)]
pub struct AppState {
    db: Arc<Mutex<Connection>>,
    pub config: Arc<Config>,
    pub limiter: Arc<LoginLimiter>,
    hashing: PasswordHashing,
    hash_slots: Arc<Semaphore>,
}

impl AppState {
    pub fn new(conn: Connection, config: Config, hashing: PasswordHashing) -> Self {
        let cpus = std::thread::available_parallelism().map_or(1, |n| n.get());
        Self {
            db: Arc::new(Mutex::new(conn)),
            config: Arc::new(config),
            limiter: Arc::new(LoginLimiter::default()),
            hashing,
            hash_slots: Arc::new(Semaphore::new(cpus.clamp(1, MAX_CONCURRENT_HASHES))),
        }
    }

    /// Check `password` against `stored` (None: unknown user, still costs one
    /// verification), waiting for a free hashing slot first.
    pub async fn verify_password(&self, password: String, stored: Option<String>) -> bool {
        let Ok(_slot) = self.hash_slots.acquire().await else {
            return false;
        };
        self.hashing.verify_blocking(password, stored).await
    }

    /// Hash a new password, waiting for a free hashing slot first.
    pub async fn hash_password(&self, password: String) -> ApiResult<String> {
        let _slot = self
            .hash_slots
            .acquire()
            .await
            .map_err(|_| ApiError::internal("Lỗi máy chủ."))?;
        self.hashing.hash_blocking(password).await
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
            // A panic in one request must not lock every user out until a restart:
            // SQL runs in transactions, so the connection itself is still sound.
            let guard = db.lock().unwrap_or_else(PoisonError::into_inner);
            f(&guard)
        })
        .await
        .map_err(|e| ApiError::internal(format!("Lỗi máy chủ: {e}")))?
        .map_err(ApiError::from_store)
    }
}
