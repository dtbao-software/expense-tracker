//! `expense-server install` / `uninstall`: set the server up as a service that
//! starts with the machine, answers as `http://chitieu.local/`, and survives a
//! re-run.
//!
//! Each OS module turns the machine's current state ([`linux::Facts`]) into an
//! ordered list of [`Action`]s with a pure function, so the whole plan is tested
//! on any OS and `--dry-run` prints exactly what a real run would do. Only
//! [`execute`] and the fact gathering touch the system.

pub mod linux;
pub mod windows;

use expense_core::audit::{self, Actor};
use expense_core::store;
use std::io::{BufRead, IsTerminal, Write as _};
use std::path::Path;
use std::process::Command;

/// One step of an install or uninstall. Paths are strings so a plan for one OS
/// reads (and tests) the same on every OS.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// Run a program; a non-zero exit stops the run.
    Run(Vec<String>),
    /// Run a program whose failure is expected on some machines (a rule that is
    /// already gone, a unit that never existed); the run continues.
    RunLenient(Vec<String>),
    MkDir(String),
    Write {
        path: String,
        text: String,
    },
    /// Write as UTF-16 with a byte order mark (what `schtasks /XML` reads).
    WriteUtf16 {
        path: String,
        text: String,
    },
    Copy {
        from: String,
        to: String,
    },
    /// Copy every plain file of a folder (not recursive: `downloads/` is flat).
    CopyFiles {
        from: String,
        to: String,
    },
    RemoveFile(String),
    RemoveDir(String),
    /// Create the first administrator in the data folder when there is none.
    FirstAdmin {
        data_dir: String,
    },
    /// A line for the person running the command.
    Note(String),
}

pub fn run(args: &[&str]) -> Action {
    Action::Run(args.iter().map(|s| s.to_string()).collect())
}

pub fn run_lenient(args: &[&str]) -> Action {
    Action::RunLenient(args.iter().map(|s| s.to_string()).collect())
}

/// How the first administrator is chosen when the data folder has none.
#[derive(Debug, Clone, Default)]
pub struct AdminChoice {
    pub username: Option<String>,
    pub password_stdin: bool,
}

/// Print `actions` as a preview, changing nothing.
pub fn print_plan(actions: &[Action]) {
    println!("Chạy thử (--dry-run): không thay đổi gì. Các bước sẽ làm:");
    for a in actions {
        println!("  {}", describe(a));
    }
}

pub fn describe(action: &Action) -> String {
    match action {
        Action::Run(cmd) => format!("$ {}", cmd.join(" ")),
        Action::RunLenient(cmd) => format!("$ {}   (bỏ qua nếu lỗi)", cmd.join(" ")),
        Action::MkDir(p) => format!("tạo thư mục {p}"),
        Action::Write { path, .. } | Action::WriteUtf16 { path, .. } => format!("ghi {path}"),
        Action::Copy { from, to } => format!("chép {from} -> {to}"),
        Action::CopyFiles { from, to } => format!("chép các tệp trong {from} -> {to}"),
        Action::RemoveFile(p) => format!("xóa {p}"),
        Action::RemoveDir(p) => format!("xóa thư mục {p}"),
        Action::FirstAdmin { data_dir } => {
            format!("tạo tài khoản quản trị đầu tiên trong {data_dir}")
        }
        Action::Note(text) => format!("# {text}"),
    }
}

/// Carry out `actions` in order, stopping at the first failure.
pub fn execute(actions: &[Action], admin: &AdminChoice) -> Result<(), String> {
    for a in actions {
        match a {
            Action::Run(cmd) => {
                println!("$ {}", cmd.join(" "));
                let out = command_output(cmd)?;
                if !out.status.success() {
                    return Err(format!(
                        "Lệnh thất bại ({}): {}\n{}",
                        out.status,
                        cmd.join(" "),
                        String::from_utf8_lossy(&out.stderr).trim()
                    ));
                }
            }
            Action::RunLenient(cmd) => {
                println!("$ {}", cmd.join(" "));
                let _ = command_output(cmd);
            }
            Action::MkDir(p) => std::fs::create_dir_all(p)
                .map_err(|e| format!("Không tạo được thư mục {p}: {e}"))?,
            Action::Write { path, text } => {
                if let Some(parent) = Path::new(path).parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                std::fs::write(path, text).map_err(|e| format!("Không ghi được {path}: {e}"))?;
                println!("đã ghi {path}");
            }
            Action::WriteUtf16 { path, text } => {
                if let Some(parent) = Path::new(path).parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                let mut bytes = vec![0xFF, 0xFE];
                bytes.extend(text.encode_utf16().flat_map(u16::to_le_bytes));
                std::fs::write(path, bytes).map_err(|e| format!("Không ghi được {path}: {e}"))?;
                println!("đã ghi {path}");
            }
            Action::Copy { from, to } => copy_retrying(from, to)?,
            Action::CopyFiles { from, to } => copy_files(from, to)?,
            Action::RemoveFile(p) => remove_retrying(p, |p| std::fs::remove_file(p))?,
            Action::RemoveDir(p) => remove_retrying(p, |p| std::fs::remove_dir_all(p))?,
            Action::FirstAdmin { data_dir } => first_admin(data_dir, admin)?,
            Action::Note(text) => println!("{text}"),
        }
    }
    Ok(())
}

fn command_output(cmd: &[String]) -> Result<std::process::Output, String> {
    let (program, args) = cmd.split_first().ok_or("Lệnh rỗng.")?;
    Command::new(program)
        .args(args)
        .output()
        .map_err(|e| format!("Không chạy được {program}: {e}"))
}

/// Copy, retrying for a few seconds: on Windows a just-stopped server keeps its
/// exe locked for a moment after `schtasks /End`.
fn copy_retrying(from: &str, to: &str) -> Result<(), String> {
    let mut last = None;
    for _ in 0..20 {
        match std::fs::copy(from, to) {
            Ok(_) => {
                println!("đã chép {to}");
                return Ok(());
            }
            Err(e) => {
                last = Some(e);
                std::thread::sleep(std::time::Duration::from_millis(500));
            }
        }
    }
    Err(format!(
        "Không chép được {from} -> {to}: {}",
        last.map(|e| e.to_string()).unwrap_or_default()
    ))
}

/// This machine's address on the LAN: the source address a UDP socket would use
/// toward an outside address. Nothing is sent.
pub fn lan_ip() -> Option<String> {
    let socket = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("192.0.2.1:9").ok()?;
    let ip = socket.local_addr().ok()?.ip();
    (!ip.is_unspecified() && !ip.is_loopback()).then(|| ip.to_string())
}

/// Remove, retrying for a few seconds for the same reason as [`copy_retrying`].
/// Already gone counts as done.
fn remove_retrying(path: &str, op: impl Fn(&str) -> std::io::Result<()>) -> Result<(), String> {
    let mut last = None;
    for _ in 0..20 {
        match op(path) {
            Ok(()) => {
                println!("đã xóa {path}");
                return Ok(());
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(e) => {
                last = Some(e);
                std::thread::sleep(std::time::Duration::from_millis(500));
            }
        }
    }
    Err(format!(
        "Không xóa được {path}: {}",
        last.map(|e| e.to_string()).unwrap_or_default()
    ))
}

fn copy_files(from: &str, to: &str) -> Result<(), String> {
    std::fs::create_dir_all(to).map_err(|e| format!("Không tạo được thư mục {to}: {e}"))?;
    let entries =
        std::fs::read_dir(from).map_err(|e| format!("Không đọc được thư mục {from}: {e}"))?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_file() {
            let target = Path::new(to).join(entry.file_name());
            std::fs::copy(&path, &target).map_err(|e| {
                format!(
                    "Không chép được {} -> {}: {e}",
                    path.display(),
                    target.display()
                )
            })?;
            println!("đã chép {}", target.display());
        }
    }
    Ok(())
}

/// Whether `data_dir` already holds an account, read without migrating or
/// creating anything, so a dry run changes nothing. No database means none.
pub fn has_accounts(data_dir: &Path) -> bool {
    let db = data_dir.join("server.db");
    if !db.is_file() {
        return false;
    }
    rusqlite::Connection::open_with_flags(&db, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
        .and_then(|c| c.query_row("SELECT COUNT(*) FROM users", [], |r| r.get::<_, i64>(0)))
        .map(|n| n > 0)
        .unwrap_or(false)
}

/// Create the first administrator: from `--admin` (+ `--password-stdin`), or by
/// asking on a terminal. Without either it says how to do it later.
fn first_admin(data_dir: &str, admin: &AdminChoice) -> Result<(), String> {
    let interactive = std::io::stdin().is_terminal();
    let username = match &admin.username {
        Some(u) => u.trim().to_string(),
        None if interactive => {
            print!("Tên tài khoản quản trị đầu tiên: ");
            let _ = std::io::stdout().flush();
            let mut line = String::new();
            std::io::stdin()
                .lock()
                .read_line(&mut line)
                .map_err(|e| format!("Không đọc được tên tài khoản: {e}"))?;
            line.trim().to_string()
        }
        None => {
            println!(
                "Chưa có tài khoản nào. Tạo sau bằng: expense-server create-user <tên> --admin --data {data_dir}"
            );
            return Ok(());
        }
    };
    if username.is_empty() {
        return Err("Tên tài khoản quản trị không được để trống.".to_string());
    }
    let password = crate::cli::read_new_password(admin.password_stdin)?;
    let hash = crate::auth::PasswordHashing::default().hash(&password)?;
    std::fs::create_dir_all(data_dir)
        .map_err(|e| format!("Không tạo được thư mục dữ liệu {data_dir}: {e}"))?;
    let conn = store::open(&Path::new(data_dir).join("server.db"))?;
    audit::create_user(&conn, &Actor::cli(), &username, &hash, true)?;
    println!("Đã tạo tài khoản \"{username}\" (quản trị).");
    Ok(())
}

/// Run `program args` and return its stdout, or `None` when it cannot run or
/// fails: a missing `ufw` simply means there is no ufw to configure.
pub fn probe(program: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(program).args(args).output().ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Whether `program args` exits with success.
pub fn probe_ok(program: &str, args: &[&str]) -> bool {
    Command::new(program)
        .args(args)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

/// `install` for the OS this binary was built for.
pub fn install(admin: AdminChoice, dry_run: bool) -> Result<(), String> {
    if cfg!(windows) {
        let facts = windows::Facts::gather()?;
        let actions = windows::install_plan(&facts);
        finish(
            &actions,
            &admin,
            dry_run,
            facts.is_admin,
            windows::NEEDS_ADMIN,
        )
    } else if cfg!(target_os = "linux") {
        let facts = linux::Facts::gather()?;
        let actions = linux::install_plan(&facts);
        finish(&actions, &admin, dry_run, facts.is_root, linux::NEEDS_ROOT)
    } else {
        Err("Lệnh install chỉ hỗ trợ Linux và Windows.".to_string())
    }
}

/// `uninstall` for the OS this binary was built for.
pub fn uninstall(purge: bool, dry_run: bool) -> Result<(), String> {
    let none = AdminChoice::default();
    if cfg!(windows) {
        let facts = windows::Facts::gather()?;
        let actions = windows::uninstall_plan(&facts, purge);
        finish(
            &actions,
            &none,
            dry_run,
            facts.is_admin,
            windows::NEEDS_ADMIN,
        )
    } else if cfg!(target_os = "linux") {
        let facts = linux::Facts::gather()?;
        let actions = linux::uninstall_plan(&facts, purge);
        finish(&actions, &none, dry_run, facts.is_root, linux::NEEDS_ROOT)
    } else {
        Err("Lệnh uninstall chỉ hỗ trợ Linux và Windows.".to_string())
    }
}

fn finish(
    actions: &[Action],
    admin: &AdminChoice,
    dry_run: bool,
    privileged: bool,
    needs: &str,
) -> Result<(), String> {
    if dry_run {
        print_plan(actions);
        return Ok(());
    }
    if !privileged {
        return Err(needs.to_string());
    }
    execute(actions, admin)
}
