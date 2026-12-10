//! Passwords, sessions and the request extractors that enforce them.
//!
//! - Passwords: argon2id, PHC string stored in `users.password_hash`.
//! - Sessions: a 32-byte random secret handed to the client; the database keeps
//!   only its SHA-256, so a leaked database file holds no usable token.
//! - The web app carries the secret in an `HttpOnly; SameSite=Strict` cookie (never
//!   readable by page script); the desktop app sends `Authorization: Bearer`.
//! - Five wrong passwords for one username lock that username for a minute.

use crate::error::{ApiError, ApiResult};
use crate::state::AppState;
use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::{Algorithm, Argon2, Params, Version};
use axum::extract::FromRequestParts;
use axum::http::header::{AUTHORIZATION, COOKIE};
use axum::http::request::Parts;
use axum::http::StatusCode;
use expense_core::store;
use expense_core::User;
use rand::RngCore;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const COOKIE_NAME: &str = "qlct_session";
/// Sliding: every authenticated request pushes the expiry this far ahead.
pub const SESSION_TTL_SECS: i64 = 30 * 24 * 3600;
pub const MAX_FAILURES: u32 = 5;
pub const LOCKOUT: Duration = Duration::from_secs(60);

pub fn now_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

// --- passwords --------------------------------------------------------------

/// Argon2id cost. Production uses the crate's recommended defaults; tests use a
/// tiny cost so the suite stays fast (the scheme is the same).
#[derive(Debug, Clone, Copy)]
pub struct PasswordHashing {
    m_cost: u32,
    t_cost: u32,
    p_cost: u32,
}

impl Default for PasswordHashing {
    fn default() -> Self {
        Self {
            m_cost: Params::DEFAULT_M_COST,
            t_cost: Params::DEFAULT_T_COST,
            p_cost: Params::DEFAULT_P_COST,
        }
    }
}

impl PasswordHashing {
    pub fn fast_for_tests() -> Self {
        Self {
            m_cost: 8,
            t_cost: 1,
            p_cost: 1,
        }
    }

    fn argon(&self) -> Argon2<'static> {
        let params = Params::new(self.m_cost, self.t_cost, self.p_cost, None)
            .expect("argon2 parameters are constants within range");
        Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
    }

    pub fn hash(&self, password: &str) -> Result<String, String> {
        let salt = SaltString::generate(&mut rand::rngs::OsRng);
        self.argon()
            .hash_password(password.as_bytes(), &salt)
            .map(|h| h.to_string())
            .map_err(|e| format!("Không băm được mật khẩu: {e}"))
    }

    /// The PHC string carries its own parameters, so any stored hash verifies.
    pub fn verify(&self, password: &str, stored: &str) -> bool {
        match PasswordHash::new(stored) {
            Ok(parsed) => Argon2::default()
                .verify_password(password.as_bytes(), &parsed)
                .is_ok(),
            Err(_) => false,
        }
    }

    /// Hash on the blocking pool; argon2 is deliberately slow.
    pub async fn hash_blocking(self, password: String) -> ApiResult<String> {
        tokio::task::spawn_blocking(move || self.hash(&password))
            .await
            .map_err(|e| ApiError::internal(format!("Lỗi máy chủ: {e}")))?
            .map_err(ApiError::internal)
    }

    /// Verify on the blocking pool. With no stored hash (unknown username) it still
    /// runs one verification against a fixed hash, so the response time does not
    /// reveal whether the account exists.
    pub async fn verify_blocking(self, password: String, stored: Option<String>) -> bool {
        tokio::task::spawn_blocking(move || match stored {
            Some(hash) => self.verify(&password, &hash),
            None => {
                let _ = self.verify(&password, dummy_hash(&self));
                false
            }
        })
        .await
        .unwrap_or(false)
    }
}

fn dummy_hash(hashing: &PasswordHashing) -> &'static str {
    static DUMMY: OnceLock<String> = OnceLock::new();
    DUMMY.get_or_init(|| hashing.hash("not-a-real-password").unwrap_or_default())
}

// --- tokens -----------------------------------------------------------------

/// A fresh session secret, hex-encoded (64 characters).
pub fn new_token() -> String {
    let mut bytes = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut bytes);
    hex::encode(bytes)
}

/// Prefix of a personal access token, so one is recognisable in a config file
/// and can never be mistaken for a session secret (those are bare hex).
pub const ACCESS_TOKEN_PREFIX: &str = "qlct_";

/// A fresh personal access token for `/mcp`.
pub fn new_access_token() -> String {
    format!("{ACCESS_TOKEN_PREFIX}{}", new_token())
}

/// The bearer secret of a request, from the `Authorization` header only (never a
/// cookie: `/mcp` is for programs, not for the browser session).
pub fn bearer_token(headers: &axum::http::HeaderMap) -> Option<String> {
    let value = headers.get(AUTHORIZATION)?.to_str().ok()?;
    let token = value.strip_prefix("Bearer ")?.trim();
    (!token.is_empty()).then(|| token.to_string())
}

/// What the database stores for a token.
pub fn token_hash(token: &str) -> String {
    hex::encode(Sha256::digest(token.as_bytes()))
}

pub fn session_cookie(token: &str, secure: bool) -> String {
    format!(
        "{COOKIE_NAME}={token}; Path=/; HttpOnly; SameSite=Strict; Max-Age={SESSION_TTL_SECS}{}",
        if secure { "; Secure" } else { "" }
    )
}

pub fn clear_cookie(secure: bool) -> String {
    format!(
        "{COOKIE_NAME}=; Path=/; HttpOnly; SameSite=Strict; Max-Age=0{}",
        if secure { "; Secure" } else { "" }
    )
}

/// The session secret of a request: the bearer header first, else the cookie.
fn request_token(parts: &Parts) -> Option<String> {
    bearer_token(&parts.headers).or_else(|| cookie_token(&parts.headers))
}

/// The session secret carried in the web app's cookie, if any.
pub fn cookie_token(headers: &axum::http::HeaderMap) -> Option<String> {
    headers
        .get_all(COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(name, _)| *name == COOKIE_NAME)
        .map(|(_, value)| value.to_string())
        .filter(|v| !v.is_empty())
}

// --- extractors -------------------------------------------------------------

/// A request with a live session. Rejects with 401 otherwise.
#[derive(Debug, Clone)]
pub struct AuthUser {
    pub user: User,
    /// The hash of the session this request used (logout / keep-alive need it).
    pub token_hash: String,
}

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        let token = request_token(parts).ok_or_else(ApiError::unauthorized)?;
        let hash = token_hash(&token);
        let lookup = hash.clone();
        let now = now_secs();
        let user = state
            .db(move |conn| store::session_user(conn, &lookup, now, now + SESSION_TTL_SECS))
            .await?
            .ok_or_else(ApiError::unauthorized)?;
        Ok(Self {
            user,
            token_hash: hash,
        })
    }
}

/// A request from an administrator. 401 without a session, 403 for other users.
#[derive(Debug, Clone)]
pub struct AdminUser(pub AuthUser);

impl FromRequestParts<AppState> for AdminUser {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        let auth = AuthUser::from_request_parts(parts, state).await?;
        if !auth.user.is_admin {
            return Err(ApiError::forbidden());
        }
        Ok(Self(auth))
    }
}

// --- login throttle ---------------------------------------------------------

#[derive(Debug, Default)]
struct Attempts {
    failures: u32,
    locked_until: Option<Instant>,
}

/// Per-username attempt counter. In memory: a restart forgets it, which only
/// gives an attacker one more minute's worth of guesses per restart.
///
/// An attempt is counted *before* its password is checked, in the same locked
/// step that checks the lock. Counting afterwards let any number of concurrent
/// guesses through while the first ones were still being verified.
#[derive(Debug, Default)]
pub struct LoginLimiter {
    attempts: Mutex<HashMap<String, Attempts>>,
}

/// Usernames remembered at most. Callers only pass names that passed
/// `normalize_username` (64 characters), so the map stays small; past this size
/// the oldest information (unlocked counters) is dropped first.
const LIMITER_CAPACITY: usize = 10_000;

impl LoginLimiter {
    fn key(username: &str) -> String {
        username.trim().to_lowercase()
    }

    /// Admit one password check for `username`, or refuse it with a ready-to-show
    /// 429 while the name is locked. Admitting counts the attempt; the attempt that
    /// reaches `MAX_FAILURES` locks the name for the ones after it. A success
    /// (`succeed`) clears the count.
    pub fn begin(&self, username: &str) -> ApiResult<()> {
        let mut map = self
            .attempts
            .lock()
            .map_err(|_| ApiError::internal("Lỗi máy chủ."))?;
        let now = Instant::now();
        let key = Self::key(username);
        if let Some(until) = map.get(&key).and_then(|a| a.locked_until) {
            if until > now {
                let secs = (until - now).as_secs().max(1);
                return Err(ApiError::new(
                    StatusCode::TOO_MANY_REQUESTS,
                    format!("Đăng nhập sai quá nhiều lần. Hãy thử lại sau {secs} giây."),
                ));
            }
        }
        if map.len() >= LIMITER_CAPACITY && !map.contains_key(&key) {
            map.retain(|_, a| a.locked_until.is_some_and(|u| u > now));
            if map.len() >= LIMITER_CAPACITY {
                // Every remembered name is locked: refuse rather than forget one.
                return Err(ApiError::new(
                    StatusCode::TOO_MANY_REQUESTS,
                    "Máy chủ đang bận. Hãy thử lại sau.",
                ));
            }
        }
        let entry = map.entry(key).or_default();
        if entry.locked_until.is_some_and(|u| u <= now) {
            *entry = Attempts::default();
        }
        entry.failures += 1;
        if entry.failures >= MAX_FAILURES {
            entry.failures = 0;
            entry.locked_until = Some(now + LOCKOUT);
        }
        Ok(())
    }

    /// How many usernames the limiter currently remembers.
    pub fn tracked(&self) -> usize {
        self.attempts.lock().map(|m| m.len()).unwrap_or(0)
    }

    pub fn succeed(&self, username: &str) {
        if let Ok(mut map) = self.attempts.lock() {
            map.remove(&Self::key(username));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes_verify_and_differ_per_salt() {
        let h = PasswordHashing::fast_for_tests();
        let a = h.hash("mat-khau-1").unwrap();
        let b = h.hash("mat-khau-1").unwrap();
        assert_ne!(a, b, "each hash gets its own salt");
        assert!(a.starts_with("$argon2id$"));
        assert!(h.verify("mat-khau-1", &a));
        assert!(!h.verify("mat-khau-2", &a));
        assert!(!h.verify("mat-khau-1", "not a phc string"));
    }

    #[test]
    fn tokens_are_random_and_stored_only_as_digests() {
        let t1 = new_token();
        let t2 = new_token();
        assert_eq!(t1.len(), 64);
        assert_ne!(t1, t2);
        assert_ne!(token_hash(&t1), t1);
        assert_eq!(token_hash(&t1), token_hash(&t1));
    }

    #[test]
    fn five_attempts_are_admitted_then_the_name_locks_and_a_success_resets() {
        let l = LoginLimiter::default();
        for _ in 0..MAX_FAILURES - 1 {
            l.begin("Bao").unwrap();
        }
        l.succeed("BAO");
        for _ in 0..MAX_FAILURES {
            assert!(l.begin("bao").is_ok(), "the success reset the count");
        }
        let err = l.begin(" Bao ").unwrap_err();
        assert_eq!(err.status, StatusCode::TOO_MANY_REQUESTS);
        assert!(l.begin("someone-else").is_ok());
        assert_eq!(l.tracked(), 2);
    }

    #[test]
    fn cookie_flags() {
        let c = session_cookie("abc", true);
        for part in [
            "qlct_session=abc",
            "HttpOnly",
            "SameSite=Strict",
            "Path=/",
            "Secure",
        ] {
            assert!(c.contains(part), "{part} missing in {c}");
        }
        assert!(!session_cookie("abc", false).contains("Secure"));
        assert!(clear_cookie(false).contains("Max-Age=0"));
    }
}
