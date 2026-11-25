//! Command line of `expense-server`. Messages are Vietnamese like the rest of the
//! product; the person running the server is the same person using the app.

use crate::auth::{self, PasswordHashing};
use crate::state::{AppState, Config};
use clap::{Args, Parser, Subcommand};
use expense_core::audit::{self, Actor};
use expense_core::model::check_password_strength;
use expense_core::store;
use std::io::{BufRead, IsTerminal};
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Debug, Parser)]
#[command(
    name = "expense-server",
    version,
    about = "Máy chủ Expense Tracker: tài khoản, API, giao diện web và tải ứng dụng."
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Args, Clone)]
pub struct DataArg {
    /// Thư mục chứa server.db (mặc định: thư mục data cạnh file chạy).
    #[arg(long, value_name = "THƯ_MỤC")]
    pub data: Option<PathBuf>,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Chạy máy chủ.
    Serve {
        /// Địa chỉ lắng nghe. Mặc định mở cho mạng LAN, kèm tên chitieu.local (mDNS);
        /// 127.0.0.1:8787 khi chỉ dùng qua Cloudflare Tunnel.
        #[arg(long, default_value = "0.0.0.0:8787")]
        bind: SocketAddr,
        #[command(flatten)]
        data: DataArg,
        /// Thư mục chứa bộ cài ứng dụng cho trang Tải ứng dụng
        /// (mặc định: thư mục downloads cạnh file chạy).
        #[arg(long, value_name = "THƯ_MỤC")]
        downloads: Option<PathBuf>,
        /// Địa chỉ công khai, ví dụ https://chitieu.example.com. Khi là https,
        /// cookie đăng nhập được đánh dấu Secure.
        #[arg(long, value_name = "URL")]
        public_url: Option<String>,
    },
    /// Tạo tài khoản. Mật khẩu được hỏi khi chạy (không ghi trên dòng lệnh).
    CreateUser {
        username: String,
        /// Tài khoản quản trị: tạo tài khoản khác, đặt lại mật khẩu.
        #[arg(long)]
        admin: bool,
        /// Đọc mật khẩu từ một dòng của stdin (dùng trong script).
        #[arg(long)]
        password_stdin: bool,
        #[command(flatten)]
        data: DataArg,
    },
    /// Đặt lại mật khẩu một tài khoản và đăng xuất mọi phiên của nó.
    ResetPassword {
        username: String,
        #[arg(long)]
        password_stdin: bool,
        #[command(flatten)]
        data: DataArg,
    },
    /// Cài máy chủ thành dịch vụ tự khởi động cùng máy, mở http://chitieu.local/
    /// (cần sudo trên Linux). Chạy lại để cập nhật; dữ liệu được giữ nguyên.
    Install {
        /// Tên tài khoản quản trị đầu tiên, khi máy chủ chưa có tài khoản nào
        /// (không có thì hỏi khi chạy).
        #[arg(long, value_name = "TÊN")]
        admin: Option<String>,
        /// Đọc mật khẩu của tài khoản đó từ một dòng của stdin.
        #[arg(long)]
        password_stdin: bool,
        /// Chỉ in các bước sẽ làm, không thay đổi gì.
        #[arg(long)]
        dry_run: bool,
    },
    /// Gỡ dịch vụ, chuyển hướng cổng 80 và luật tường lửa; giữ dữ liệu.
    Uninstall {
        /// Xóa luôn dữ liệu (mọi tài khoản và khoản chi).
        #[arg(long)]
        purge: bool,
        /// Chỉ in các bước sẽ làm, không thay đổi gì.
        #[arg(long)]
        dry_run: bool,
    },
    /// Nhập tệp data.db của bản desktop 0.1.0 vào một tài khoản (chưa có khoản chi nào).
    ImportDb {
        /// Tài khoản nhận dữ liệu.
        #[arg(long)]
        user: String,
        /// Đường dẫn tới data.db cũ. Tệp chỉ được đọc, không bị sửa.
        file: PathBuf,
        #[command(flatten)]
        data: DataArg,
    },
}

fn exe_dir() -> Result<PathBuf, String> {
    let exe = std::env::current_exe()
        .map_err(|e| format!("Không xác định được đường dẫn chương trình: {e}"))?;
    exe.parent()
        .map(Path::to_path_buf)
        .ok_or_else(|| "Không xác định được thư mục chương trình.".to_string())
}

/// Open `<data dir>/server.db`, creating the folder on first run.
fn open_store(data: &DataArg) -> Result<rusqlite::Connection, String> {
    let dir = match &data.data {
        Some(d) => d.clone(),
        None => exe_dir()?.join("data"),
    };
    std::fs::create_dir_all(&dir)
        .map_err(|e| format!("Không tạo được thư mục dữ liệu \"{}\": {e}", dir.display()))?;
    store::open(&dir.join("server.db"))
}

/// A new password, asked twice on a terminal or read once from stdin.
pub(crate) fn read_new_password(from_stdin: bool) -> Result<String, String> {
    let password = if from_stdin || !std::io::stdin().is_terminal() {
        let mut line = String::new();
        std::io::stdin()
            .lock()
            .read_line(&mut line)
            .map_err(|e| format!("Không đọc được mật khẩu từ stdin: {e}"))?;
        line.trim_end_matches(['\r', '\n']).to_string()
    } else {
        let first = rpassword::prompt_password("Mật khẩu: ")
            .map_err(|e| format!("Không đọc được mật khẩu: {e}"))?;
        let second = rpassword::prompt_password("Nhập lại mật khẩu: ")
            .map_err(|e| format!("Không đọc được mật khẩu: {e}"))?;
        if first != second {
            return Err("Hai lần nhập mật khẩu không khớp.".to_string());
        }
        first
    };
    check_password_strength(&password)?;
    Ok(password)
}

pub async fn run(cli: Cli) -> Result<(), String> {
    match cli.command {
        Command::Serve {
            bind,
            data,
            downloads,
            public_url,
        } => serve(bind, &data, downloads, public_url).await,
        Command::CreateUser {
            username,
            admin,
            password_stdin,
            data,
        } => {
            let conn = open_store(&data)?;
            let password = read_new_password(password_stdin)?;
            let hash = PasswordHashing::default().hash(&password)?;
            audit::create_user(&conn, &Actor::cli(), &username, &hash, admin)?;
            println!(
                "Đã tạo tài khoản \"{}\"{}.",
                username.trim(),
                if admin { " (quản trị)" } else { "" }
            );
            Ok(())
        }
        Command::ResetPassword {
            username,
            password_stdin,
            data,
        } => {
            let conn = open_store(&data)?;
            let record = store::user_by_name(&conn, &username)?
                .ok_or_else(|| format!("Không có tài khoản \"{}\".", username.trim()))?;
            let password = read_new_password(password_stdin)?;
            let hash = PasswordHashing::default().hash(&password)?;
            audit::reset_password(&conn, &Actor::cli(), record.user.id, &hash)?;
            println!(
                "Đã đặt lại mật khẩu cho \"{}\" và đăng xuất mọi phiên của tài khoản này.",
                record.user.username
            );
            Ok(())
        }
        Command::Install {
            admin,
            password_stdin,
            dry_run,
        } => crate::install::install(
            crate::install::AdminChoice {
                username: admin,
                password_stdin,
            },
            dry_run,
        ),
        Command::Uninstall { purge, dry_run } => crate::install::uninstall(purge, dry_run),
        Command::ImportDb { user, file, data } => {
            let conn = open_store(&data)?;
            let record = store::user_by_name(&conn, &user)?
                .ok_or_else(|| format!("Không có tài khoản \"{}\".", user.trim()))?;
            let r = audit::import_legacy(&conn, &Actor::cli(), &file, record.user.id)?;
            println!(
                "Đã nhập vào \"{}\": {} khoản chi, {} loại chi tiêu mới ({} loại trùng tên được gộp), {} cài đặt.",
                record.user.username, r.expenses, r.categories_added, r.categories_matched, r.settings
            );
            Ok(())
        }
    }
}

async fn serve(
    bind: SocketAddr,
    data: &DataArg,
    downloads: Option<PathBuf>,
    public_url: Option<String>,
) -> Result<(), String> {
    let conn = open_store(data)?;
    if store::count_users(&conn)? == 0 {
        println!(
            "Chưa có tài khoản nào. Tạo tài khoản quản trị đầu tiên bằng:\n    \
             expense-server create-user <tên> --admin"
        );
    }
    let downloads_dir = match downloads {
        Some(d) => d,
        None => exe_dir()?.join("downloads"),
    };
    let secure_cookie = public_url
        .as_deref()
        .is_some_and(|u| u.trim().to_ascii_lowercase().starts_with("https://"));
    let state = AppState::new(
        conn,
        Config {
            downloads_dir,
            secure_cookie,
        },
        PasswordHashing::default(),
    );

    // Expired sessions are removed on use; this sweeps the ones never used again.
    let sweeper = state.clone();
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(Duration::from_secs(3600));
        loop {
            tick.tick().await;
            let now = auth::now_secs();
            if let Err(e) = sweeper
                .db(move |conn| store::delete_expired_sessions(conn, now))
                .await
            {
                eprintln!("[warn] dọn phiên hết hạn thất bại: {}", e.message);
            }
        }
    });

    let listener = tokio::net::TcpListener::bind(bind)
        .await
        .map_err(|e| format!("Không lắng nghe được trên {bind}: {e}"))?;
    println!(
        "Expense Tracker server {} đang chạy tại http://{bind}",
        env!("CARGO_PKG_VERSION")
    );
    if let Some(url) = &public_url {
        println!("Địa chỉ công khai: {url}");
    }
    // Announced only once the port is really open; kept alive until shutdown.
    // On by default. A failure here costs the name, not the server: the IP address
    // still works, so it is a warning rather than a reason to stop.
    let name = crate::lan::LAN_NAME;
    let mdns = if !crate::lan::announces(bind) {
        println!(
            "Tên {name}.local tắt: máy chủ chỉ nghe trên {bind}, máy khác trong mạng LAN không vào được."
        );
        None
    } else {
        match crate::lan::advertise(bind) {
            Ok(daemon) => {
                println!("Trong mạng LAN: http://{name}.local:{}", bind.port());
                Some(daemon)
            }
            Err(e) => {
                eprintln!("[warn] {e}");
                None
            }
        }
    };
    let served = axum::serve(listener, crate::app(state))
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
            println!("Đang dừng máy chủ...");
        })
        .await
        .map_err(|e| format!("Máy chủ dừng vì lỗi: {e}"));
    if let Some(daemon) = mdns {
        // Sends the goodbye packets so other machines forget the name at once.
        let _ = daemon.shutdown();
    }
    served
}

#[cfg(test)]
mod tests {
    use super::*;

    fn serve_bind(args: &[&str]) -> Result<SocketAddr, String> {
        let cli = Cli::try_parse_from(args).map_err(|e| e.to_string())?;
        match cli.command {
            Command::Serve { bind, .. } => Ok(bind),
            other => Err(format!("not serve: {other:?}")),
        }
    }

    #[test]
    fn serve_listens_on_the_lan_by_default() {
        let bind = serve_bind(&["expense-server", "serve"]).unwrap();
        assert_eq!(bind, "0.0.0.0:8787".parse::<SocketAddr>().unwrap());
        let tunnel_only = serve_bind(&["expense-server", "serve", "--bind", "127.0.0.1:8787"]);
        assert_eq!(tunnel_only.unwrap().to_string(), "127.0.0.1:8787");
    }

    #[test]
    fn the_lan_name_flag_is_gone() {
        let err = serve_bind(&["expense-server", "serve", "--lan-name", "chitieu"]).unwrap_err();
        assert!(err.contains("--lan-name"), "{err}");
    }
}
