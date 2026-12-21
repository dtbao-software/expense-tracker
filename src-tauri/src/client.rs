//! The desktop app's link to the server.
//!
//! Everything the app shows lives on the server. This module keeps the server
//! address and the session token in `client.json` (the app's config folder, inside
//! the user's profile), and forwards the frontend's API calls with
//! `Authorization: Bearer`. The webview never talks to the network itself, so no
//! CORS and no token in page script.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

/// The frontend listens for this to show the sign-in screen.
pub const AUTH_REQUIRED_EVENT: &str = "auth-required";
const CONFIG_FILE: &str = "client.json";

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct ClientConfig {
    /// Normalised, e.g. `https://chitieu.example.com` (no trailing slash).
    pub server_url: String,
    pub token: Option<String>,
    pub user: Option<User>,
    /// The reminder's "already fired today" marker. Kept per machine, not per
    /// account: each PC reminds once a day on its own.
    pub reminder_last_fired: String,
    /// The month (`YYYY-MM`) whose bank statement this machine last raised a
    /// notification about; per machine like the marker above.
    pub statement_reminder_fired: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct User {
    pub id: i64,
    pub username: String,
    pub is_admin: bool,
}

/// What the frontend needs to know at start: where the server is (to prefill the
/// form) and who is signed in, if anyone.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectionInfo {
    pub server_url: String,
    pub user: Option<User>,
}

const BAD_URL: &str = "Địa chỉ máy chủ không hợp lệ. Ví dụ: https://chitieu.example.com";

/// Turn what a person types into a base URL: scheme added when missing (`http`
/// for localhost, bare IPs and mDNS `*.local` names, `https` otherwise), trailing
/// slashes removed.
pub fn normalize_server_url(input: &str) -> Result<String, String> {
    let s = input.trim();
    if s.is_empty() {
        return Err("Hãy nhập địa chỉ máy chủ.".to_string());
    }
    if s.chars().any(char::is_whitespace) {
        return Err(BAD_URL.to_string());
    }
    let lower = s.to_ascii_lowercase();
    let (scheme, rest) = if lower.starts_with("https://") {
        (Some("https"), &s[8..])
    } else if lower.starts_with("http://") {
        (Some("http"), &s[7..])
    } else if s.contains("://") {
        return Err(BAD_URL.to_string());
    } else {
        (None, s)
    };
    let rest = rest.trim_end_matches('/');
    let authority = rest.split('/').next().unwrap_or("");
    let (host, port) = match authority.rsplit_once(':') {
        Some((h, p)) => (h, Some(p)),
        None => (authority, None),
    };
    let host_ok = !host.is_empty()
        && host
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-');
    let port_ok =
        port.is_none_or(|p| !p.is_empty() && p.len() <= 5 && p.chars().all(|c| c.is_ascii_digit()));
    if !host_ok || !port_ok {
        return Err(BAD_URL.to_string());
    }
    let lower_host = host.to_ascii_lowercase();
    let local = lower_host == "localhost"
        || lower_host.ends_with(".local")
        || host.parse::<std::net::Ipv4Addr>().is_ok();
    let scheme = scheme.unwrap_or(if local { "http" } else { "https" });
    Ok(format!("{scheme}://{rest}"))
}

/// Only API paths go through the proxy: `/api/...`, no traversal, no query, no
/// other host.
///
/// Characters are allow-listed rather than bad ones denied: the URL parser drops
/// tabs and newlines before it resolves `.` segments, so a deny-list check on the
/// raw string can be walked around (`/api/.\t./x` becomes `/api/../x`).
pub fn api_path_allowed(path: &str) -> bool {
    let Some(rest) = path.strip_prefix("/api/") else {
        return false;
    };
    let chars_ok = path
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || "-._~%/".contains(c));
    let segments_ok = rest
        .split('/')
        .all(|s| !s.is_empty() && s != "." && s != ".." && !s.to_ascii_lowercase().contains("%2e"));
    chars_ok && segments_ok
}

/// A failed call. `Unauthorized` means the session is gone: the token has been
/// dropped and the caller should send the user to the sign-in screen.
#[derive(Debug)]
pub enum CallError {
    Unauthorized(String),
    Other(String),
}

fn unreachable(base: &str) -> String {
    format!("Không kết nối được máy chủ {base}. Kiểm tra mạng, hoặc máy chủ có đang chạy không.")
}

/// Same rules as the web app's `errorFromResponse` (src/lib/http.ts): the server's
/// own `{ "error" }` first; a proxy's HTML page never reaches the screen.
fn error_text(base: &str, status: u16, body: &str) -> String {
    if let Ok(Value::Object(map)) = serde_json::from_str::<Value>(body) {
        if let Some(Value::String(e)) = map.get("error") {
            if !e.is_empty() {
                return e.clone();
            }
        }
    }
    match status {
        401 => "Phiên đăng nhập đã hết hạn. Hãy đăng nhập lại.".to_string(),
        502..=504 | 530 => {
            format!("Không kết nối được máy chủ {base}. Máy chủ có thể đang tắt.")
        }
        _ => format!("Máy chủ trả về lỗi {status}."),
    }
}

/// `<OS config dir>/<bundle identifier>/client.json`: the folder Tauri's
/// `app_config_dir()` names, resolved before the app (and its window) exists, so
/// the state is managed before the webview can call anything.
pub fn config_path(identifier: &str) -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join(identifier)
        .join(CONFIG_FILE)
}

/// Tauri managed state: the HTTP client and the persisted connection.
pub struct Client {
    http: reqwest::Client,
    path: PathBuf,
    config: Mutex<ClientConfig>,
}

impl Client {
    pub fn load(path: PathBuf) -> Self {
        let http = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(8))
            .timeout(Duration::from_secs(20))
            .user_agent(concat!("QuanLyChiTieu-Desktop/", env!("CARGO_PKG_VERSION")))
            // The API never redirects. Following one would re-send the sign-in body
            // (the password) or the bearer token to wherever it points.
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .unwrap_or_default();
        let config = load_config(&path);
        Self {
            http,
            path,
            config: Mutex::new(config),
        }
    }

    pub fn config(&self) -> ClientConfig {
        self.config.lock().map(|c| c.clone()).unwrap_or_default()
    }

    pub fn update(&self, f: impl FnOnce(&mut ClientConfig)) -> Result<(), String> {
        let mut guard = self
            .config
            .lock()
            .map_err(|_| "Cấu hình kết nối đang bị khóa.".to_string())?;
        f(&mut guard);
        save_config(&self.path, &guard)
    }

    /// One API call with the stored token. A 401 drops the token on disk too, so
    /// the next start shows the sign-in screen instead of failing every call.
    pub async fn call(
        &self,
        method: &str,
        path: &str,
        body: Option<Value>,
    ) -> Result<Value, CallError> {
        let config = self.config();
        let Some(sent_token) = config.token.clone() else {
            return Err(CallError::Unauthorized(
                "Chưa đăng nhập máy chủ.".to_string(),
            ));
        };
        let base = config.server_url;
        let method = reqwest::Method::from_bytes(method.as_bytes())
            .map_err(|_| CallError::Other(format!("Phương thức không hợp lệ: {method}")))?;
        let mut request = self
            .http
            .request(method, format!("{base}{path}"))
            .bearer_auth(&sent_token);
        if let Some(body) = body {
            request = request.json(&body);
        }
        let response = request
            .send()
            .await
            .map_err(|_| CallError::Other(unreachable(&base)))?;
        let status = response.status().as_u16();
        let text = response
            .text()
            .await
            .map_err(|_| CallError::Other(unreachable(&base)))?;
        if status == 401 {
            // Only the token this call used is dead. A slow call (the reminder, a
            // 20 s timeout) can come back after the user has signed in again; that
            // newer session must survive.
            let _ = self.update(|c| {
                if c.token.as_deref() == Some(sent_token.as_str()) {
                    c.token = None;
                    c.user = None;
                }
            });
            return Err(CallError::Unauthorized(error_text(&base, status, &text)));
        }
        if !(200..300).contains(&status) {
            return Err(CallError::Other(error_text(&base, status, &text)));
        }
        if text.is_empty() {
            return Ok(Value::Null);
        }
        serde_json::from_str(&text)
            .map_err(|_| CallError::Other("Máy chủ trả về dữ liệu không đọc được.".to_string()))
    }
}

// --- commands -------------------------------------------------------------------

/// Every data call of the frontend: `/api/...` on the configured server.
#[tauri::command]
pub async fn api_request(
    app: AppHandle,
    client: tauri::State<'_, Client>,
    method: String,
    path: String,
    body: Option<Value>,
) -> Result<Value, String> {
    if !api_path_allowed(&path) {
        return Err("Đường dẫn API không hợp lệ.".to_string());
    }
    match client.call(&method, &path, body).await {
        Ok(v) => Ok(v),
        Err(CallError::Unauthorized(m)) => {
            let _ = app.emit(AUTH_REQUIRED_EVENT, ());
            Err(m)
        }
        Err(CallError::Other(m)) => Err(m),
    }
}

#[derive(Deserialize)]
struct LoginReply {
    token: Option<String>,
    user: Option<User>,
}

/// Sign in to `server_url` and remember the server and the session.
#[tauri::command]
pub async fn server_login(
    client: tauri::State<'_, Client>,
    server_url: String,
    username: String,
    password: String,
) -> Result<User, String> {
    let base = normalize_server_url(&server_url)?;
    let response = client
        .http
        .post(format!("{base}/api/auth/login"))
        .json(&serde_json::json!({
            "username": username,
            "password": password,
            "client": "desktop",
        }))
        .send()
        .await
        .map_err(|_| unreachable(&base))?;
    let status = response.status().as_u16();
    let is_json = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.contains("json"));
    let text = response.text().await.map_err(|_| unreachable(&base))?;
    let not_our_server = || format!("{base} không phải máy chủ Expense Tracker.");
    if !is_json {
        return Err(if (500..600).contains(&status) {
            error_text(&base, status, &text)
        } else {
            not_our_server()
        });
    }
    if !(200..300).contains(&status) {
        return Err(error_text(&base, status, &text));
    }
    let reply: LoginReply = serde_json::from_str(&text).map_err(|_| not_our_server())?;
    let (Some(token), Some(user)) = (reply.token, reply.user) else {
        return Err(not_our_server());
    };
    client.update(|c| {
        c.server_url = base.clone();
        c.token = Some(token);
        c.user = Some(user.clone());
    })?;
    Ok(user)
}

/// End the session on the server (best effort) and forget it here. The server
/// address stays, so signing in again only needs the account.
#[tauri::command]
pub async fn server_logout(client: tauri::State<'_, Client>) -> Result<(), String> {
    let _ = client.call("POST", "/api/auth/logout", None).await;
    client.update(|c| {
        c.token = None;
        c.user = None;
    })
}

#[tauri::command]
pub fn connection_info(client: tauri::State<'_, Client>) -> ConnectionInfo {
    let config = client.config();
    ConnectionInfo {
        server_url: config.server_url,
        user: config.token.and(config.user),
    }
}

/// A new reminder time may fire today even if the old one already did.
#[tauri::command]
pub fn reset_reminder_today(client: tauri::State<'_, Client>) -> Result<(), String> {
    client.update(|c| c.reminder_last_fired.clear())
}

/// The reminder runs on its own thread; this lets it use the async client. A
/// lost session also sends the UI to sign-in.
pub fn call_blocking(app: &AppHandle, method: &str, path: &str) -> Result<Value, CallError> {
    let client = app.state::<Client>();
    let result = tauri::async_runtime::block_on(client.call(method, path, None));
    if let Err(CallError::Unauthorized(_)) = &result {
        let _ = app.emit(AUTH_REQUIRED_EVENT, ());
    }
    result
}

pub fn load_config(path: &Path) -> ClientConfig {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

pub fn save_config(path: &Path, config: &ClientConfig) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)
            .map_err(|e| format!("Không tạo được thư mục cấu hình: {e}"))?;
    }
    let text = serde_json::to_string_pretty(config).map_err(|e| e.to_string())?;
    write_private(path, text.as_bytes())
        .map_err(|e| format!("Không lưu được cấu hình kết nối: {e}"))
}

/// The file holds the session token: readable by its owner only. On Windows the
/// user's config folder is already private to the user.
fn write_private(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use std::io::Write;
        use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(path)?;
        // `mode` only applies on creation; tighten a file an older version wrote.
        file.set_permissions(std::fs::Permissions::from_mode(0o600))?;
        file.write_all(bytes)
    }
    #[cfg(not(unix))]
    {
        std::fs::write(path, bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn server_urls_get_a_scheme_and_lose_trailing_slashes() {
        assert_eq!(
            normalize_server_url("  chitieu.example.com/ ").unwrap(),
            "https://chitieu.example.com"
        );
        assert_eq!(
            normalize_server_url("https://chitieu.example.com//").unwrap(),
            "https://chitieu.example.com"
        );
        assert_eq!(
            normalize_server_url("HTTP://192.168.1.5:8787").unwrap(),
            "http://192.168.1.5:8787"
        );
        // A local server speaks plain http; https would never connect.
        assert_eq!(
            normalize_server_url("localhost:8787").unwrap(),
            "http://localhost:8787"
        );
        assert_eq!(
            normalize_server_url("127.0.0.1:8787").unwrap(),
            "http://127.0.0.1:8787"
        );
        // A LAN name from `serve --lan-name` (mDNS) is a local server too.
        assert_eq!(
            normalize_server_url("chitieu.local:8787").unwrap(),
            "http://chitieu.local:8787"
        );
        assert_eq!(
            normalize_server_url("ChiTieu.LOCAL:8787/").unwrap(),
            "http://ChiTieu.LOCAL:8787"
        );
        // An explicit scheme is kept, and `.local` only counts as the last label.
        assert_eq!(
            normalize_server_url("https://chitieu.local").unwrap(),
            "https://chitieu.local"
        );
        assert_eq!(
            normalize_server_url("local.example.com").unwrap(),
            "https://local.example.com"
        );
        for bad in [
            "",
            "   ",
            "ftp://x.com",
            "https://",
            "javascript:alert(1)",
            "a b.com",
        ] {
            assert!(
                normalize_server_url(bad).is_err(),
                "{bad:?} must be refused"
            );
        }
    }

    #[test]
    fn only_api_paths_pass_the_proxy() {
        assert!(api_path_allowed("/api/months/2026/11"));
        assert!(api_path_allowed("/api/settings/reminder_time"));
        assert!(api_path_allowed("/api/suggestions"));
        assert!(api_path_allowed("/api/admin/audit"));
        assert!(api_path_allowed("/api/admin/audit/before/12"));
        assert!(api_path_allowed("/api/stats/days/2026-01-01/2026-12-31"));
        assert!(api_path_allowed("/api/stats/months/2026-01-01/2026-12-31"));
        assert!(api_path_allowed(
            "/api/stats/categories/2026-11-01/2026-11-30"
        ));
        assert!(api_path_allowed("/api/categories/income"));
        assert!(api_path_allowed(
            "/api/stats/income/categories/2026-11-01/2026-11-30"
        ));
        assert!(api_path_allowed("/api/account/tokens"));
        assert!(api_path_allowed("/api/account/tokens/12"));
        for bad in [
            "/downloads/x.exe",
            "api/months",
            "/api/../admin",
            "/api/%2e%2e/x",
            "//evil.com/api/x",
            "/api/x?redirect=https://evil.com",
            "https://evil.com/api/x",
            // The URL parser drops tabs and newlines before resolving dot
            // segments, so these become `/api/../../x` after the check.
            "/api/.\t./.\t./x",
            "/api/.\n./x",
            "/api/./x",
            "/api/a b",
            "/api/x@evil.com",
        ] {
            assert!(!api_path_allowed(bad), "{bad:?} must be refused");
        }
    }

    #[test]
    fn config_round_trips_and_a_missing_or_broken_file_is_empty() {
        let dir = std::env::temp_dir().join(format!("qlct-client-{}", std::process::id()));
        let path = dir.join(CONFIG_FILE);
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(load_config(&path), ClientConfig::default());

        let config = ClientConfig {
            server_url: "https://chitieu.example.com".into(),
            token: Some("t".into()),
            user: Some(User {
                id: 1,
                username: "bao".into(),
                is_admin: true,
            }),
            reminder_last_fired: "2026-11-24".into(),
            statement_reminder_fired: "2026-10".into(),
        };
        save_config(&path, &config).unwrap();
        assert_eq!(load_config(&path), config);

        // A file written before the statement reminder existed still loads.
        std::fs::write(
            &path,
            r#"{"serverUrl":"http://chitieu.local","reminderLastFired":"2026-11-24"}"#,
        )
        .unwrap();
        let old = load_config(&path);
        assert_eq!(old.reminder_last_fired, "2026-11-24");
        assert_eq!(old.statement_reminder_fired, "");

        std::fs::write(&path, "{ not json").unwrap();
        assert_eq!(load_config(&path), ClientConfig::default());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
