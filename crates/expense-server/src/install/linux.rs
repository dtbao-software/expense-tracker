//! Linux: a systemd service run by the `expense` system user, data in
//! `/var/lib/expense-server`, LAN port 80 redirected to 8787 by an nftables table
//! of its own, and ufw/firewalld opened when they are active.

use super::{probe, probe_ok, run, run_lenient, Action};
use std::path::Path;

pub const NEEDS_ROOT: &str = "Cần quyền root: chạy lại bằng sudo.";

const OPT: &str = "/opt/expense-server";
const BIN: &str = "/opt/expense-server/expense-server";
const DOWNLOADS: &str = "/opt/expense-server/downloads";
const DATA: &str = "/var/lib/expense-server";
const ETC: &str = "/etc/expense-server";
const NFT: &str = "/etc/expense-server/lan-redirect.nft";
const UNIT: &str = "/etc/systemd/system/expense-server.service";
const REDIRECT_UNIT: &str = "/etc/systemd/system/expense-lan-redirect.service";
const USER: &str = "expense";
const SERVICE: &str = "expense-server";
const REDIRECT: &str = "expense-lan-redirect";

/// The service unit `install` writes.
pub fn systemd_unit() -> String {
    [
        "# Written by `expense-server install`; a re-run rewrites it.",
        "[Unit]",
        "Description=Expense Tracker server (http://chitieu.local/)",
        "After=network-online.target",
        "Wants=network-online.target",
        "",
        "[Service]",
        "Type=simple",
        &format!("User={USER}"),
        &format!("Group={USER}"),
        &format!("WorkingDirectory={OPT}"),
        &format!("ExecStart={BIN} serve --bind 0.0.0.0:8787 --data {DATA} --downloads {DOWNLOADS}"),
        "Restart=on-failure",
        "RestartSec=5",
        "",
        "# The server only needs to write its data folder.",
        "NoNewPrivileges=true",
        "ProtectSystem=strict",
        "ProtectHome=true",
        "PrivateTmp=true",
        &format!("ReadWritePaths={DATA}"),
        "",
        "[Install]",
        "WantedBy=multi-user.target",
        "",
    ]
    .join("\n")
}

/// The nftables table that sends LAN port 80 to 8787. A table of its own, so
/// Docker's and ufw's rules are never touched; loopback traffic never enters
/// prerouting, so a service on 127.0.0.1:80 (a proxy for a tunnel) keeps its
/// port. Recreated from scratch on every load, so a re-run never duplicates it.
pub fn nft_rules() -> String {
    [
        "# Written by `expense-server install`: LAN port 80 -> the server on 8787.",
        "table ip expense_lan {}",
        "delete table ip expense_lan",
        "table ip expense_lan {",
        "    chain prerouting {",
        "        type nat hook prerouting priority dstnat; policy accept;",
        "        tcp dport 80 fib daddr type local redirect to :8787",
        "    }",
        "}",
        "",
    ]
    .join("\n")
}

/// The oneshot unit that loads [`nft_rules`] at boot.
pub fn redirect_unit() -> String {
    [
        "# Written by `expense-server install`.",
        "[Unit]",
        "Description=Expense Tracker: LAN port 80 to the server on 8787",
        "After=network-pre.target docker.service ufw.service firewalld.service",
        "Wants=network-pre.target",
        "",
        "[Service]",
        "Type=oneshot",
        "RemainAfterExit=yes",
        &format!("ExecStart=/usr/sbin/nft -f {NFT}"),
        "ExecStop=/usr/sbin/nft delete table ip expense_lan",
        "",
        "[Install]",
        "WantedBy=multi-user.target",
        "",
    ]
    .join("\n")
}

/// Whether something already listens on port 80 on an address other machines
/// reach, from `ss -ltnH` output. Then the redirect would steal its traffic, so
/// the installer leaves port 80 alone.
pub fn port80_taken_on_lan(ss_output: &str) -> bool {
    ss_output.lines().any(|line| {
        let Some(local) = line.split_whitespace().nth(3) else {
            return false;
        };
        let Some((host, port)) = local.rsplit_once(':') else {
            return false;
        };
        let host = host.trim_start_matches('[').trim_end_matches(']');
        let host = host.split('%').next().unwrap_or(host);
        let loopback = host == "::1" || host.starts_with("127.");
        port == "80" && !loopback
    })
}

/// What the installer needs to know about the machine.
#[derive(Debug, Clone, Default)]
pub struct Facts {
    pub is_root: bool,
    /// The binary running this command.
    pub exe: String,
    /// It is already the installed one, so there is nothing to copy.
    pub exe_is_installed: bool,
    /// `downloads/` beside the running binary, when there is one to copy.
    pub downloads_src: Option<String>,
    pub user_exists: bool,
    pub service_active: bool,
    pub service_installed: bool,
    pub redirect_installed: bool,
    pub port80_on_lan: bool,
    pub ufw_active: bool,
    pub firewalld_active: bool,
    pub has_accounts: bool,
    pub lan_ip: Option<String>,
}

impl Facts {
    pub fn gather() -> Result<Self, String> {
        let exe = std::env::current_exe()
            .and_then(|p| p.canonicalize())
            .map_err(|e| format!("Không xác định được đường dẫn chương trình: {e}"))?;
        let installed = Path::new(BIN).canonicalize().ok();
        let downloads_src = exe
            .parent()
            .filter(|d| *d != Path::new(OPT))
            .map(|d| d.join("downloads"))
            .filter(|d| d.is_dir())
            .map(|d| d.display().to_string());
        Ok(Self {
            is_root: probe("id", &["-u"]).is_some_and(|s| s.trim() == "0"),
            exe_is_installed: installed.as_deref() == Some(exe.as_path()),
            exe: exe.display().to_string(),
            downloads_src,
            user_exists: probe_ok("id", &[USER]),
            service_active: probe_ok("systemctl", &["is-active", "--quiet", SERVICE]),
            service_installed: Path::new(UNIT).exists(),
            redirect_installed: Path::new(REDIRECT_UNIT).exists(),
            port80_on_lan: probe("ss", &["-ltnH"]).is_some_and(|s| port80_taken_on_lan(&s)),
            ufw_active: probe("ufw", &["status"]).is_some_and(|s| s.contains("Status: active")),
            firewalld_active: probe("firewall-cmd", &["--state"])
                .is_some_and(|s| s.trim() == "running"),
            has_accounts: super::has_accounts(Path::new(DATA)),
            lan_ip: probe("hostname", &["-I"])
                .and_then(|s| s.split_whitespace().next().map(str::to_string)),
        })
    }
}

/// Every step of `install` on this machine, in order. Idempotent: a re-run
/// rewrites the same files and skips what already exists, keeping the data.
pub fn install_plan(f: &Facts) -> Vec<Action> {
    let mut a = Vec::new();
    // A running binary cannot be overwritten ("Text file busy").
    if f.service_active && !f.exe_is_installed {
        a.push(run(&["systemctl", "stop", SERVICE]));
    }
    a.push(Action::MkDir(OPT.into()));
    if !f.exe_is_installed {
        a.push(Action::Copy {
            from: f.exe.clone(),
            to: BIN.into(),
        });
        a.push(run(&["chmod", "755", BIN]));
    }
    if let Some(src) = &f.downloads_src {
        a.push(Action::CopyFiles {
            from: src.clone(),
            to: DOWNLOADS.into(),
        });
    }
    if !f.user_exists {
        a.push(run(&[
            "useradd",
            "--system",
            "--home",
            DATA,
            "--shell",
            "/usr/sbin/nologin",
            USER,
        ]));
    }
    a.push(Action::MkDir(DATA.into()));
    if !f.has_accounts {
        a.push(Action::FirstAdmin {
            data_dir: DATA.into(),
        });
    }
    // After the first admin, so the database it created belongs to the service.
    a.push(run(&["chown", "-R", "expense:expense", DATA]));
    a.push(Action::Write {
        path: UNIT.into(),
        text: systemd_unit(),
    });
    if f.port80_on_lan {
        a.push(Action::Note(
            "Bỏ qua chuyển hướng cổng 80: cổng 80 đang được dùng bởi một dịch vụ khác trong mạng LAN."
                .into(),
        ));
        if f.redirect_installed {
            a.push(run_lenient(&["systemctl", "disable", "--now", REDIRECT]));
            a.push(Action::RemoveFile(REDIRECT_UNIT.into()));
            a.push(Action::RemoveFile(NFT.into()));
        }
    } else {
        a.push(Action::MkDir(ETC.into()));
        a.push(Action::Write {
            path: NFT.into(),
            text: nft_rules(),
        });
        a.push(Action::Write {
            path: REDIRECT_UNIT.into(),
            text: redirect_unit(),
        });
    }
    a.push(run(&["systemctl", "daemon-reload"]));
    a.push(run(&["systemctl", "enable", SERVICE]));
    a.push(run(&["systemctl", "restart", SERVICE]));
    if !f.port80_on_lan {
        a.push(run(&["systemctl", "enable", REDIRECT]));
        a.push(run(&["systemctl", "restart", REDIRECT]));
    }
    if f.ufw_active {
        a.push(run(&[
            "ufw",
            "allow",
            "8787/tcp",
            "comment",
            "expense-server",
        ]));
        a.push(run(&[
            "ufw",
            "allow",
            "5353/udp",
            "comment",
            "expense-server-mdns",
        ]));
    } else if f.firewalld_active {
        a.push(run(&[
            "firewall-cmd",
            "--permanent",
            "--add-port=8787/tcp",
            "--add-port=5353/udp",
        ]));
        a.push(run(&["firewall-cmd", "--reload"]));
    }
    a.push(Action::Note(
        "Xong: dịch vụ expense-server chạy và tự khởi động cùng máy.".into(),
    ));
    a.push(Action::Note(if f.port80_on_lan {
        "Trong mạng LAN: http://chitieu.local:8787".into()
    } else {
        "Trong mạng LAN: http://chitieu.local/".into()
    }));
    if let Some(ip) = &f.lan_ip {
        a.push(Action::Note(format!("Theo địa chỉ IP: http://{ip}:8787")));
    }
    a.push(Action::Note(format!(
        "Dữ liệu: {DATA} · Trạng thái: systemctl status {SERVICE} · Nhật ký: journalctl -u {SERVICE} -f"
    )));
    a
}

/// Every step of `uninstall`, in order. The data stays unless `purge`.
pub fn uninstall_plan(f: &Facts, purge: bool) -> Vec<Action> {
    let mut a = Vec::new();
    if f.redirect_installed {
        a.push(run_lenient(&["systemctl", "disable", "--now", REDIRECT]));
        a.push(Action::RemoveFile(REDIRECT_UNIT.into()));
    }
    a.push(Action::RemoveDir(ETC.into()));
    if f.service_installed {
        a.push(run_lenient(&["systemctl", "disable", "--now", SERVICE]));
        a.push(Action::RemoveFile(UNIT.into()));
    }
    a.push(run(&["systemctl", "daemon-reload"]));
    if f.ufw_active {
        a.push(run_lenient(&["ufw", "delete", "allow", "8787/tcp"]));
        a.push(run_lenient(&["ufw", "delete", "allow", "5353/udp"]));
    } else if f.firewalld_active {
        a.push(run_lenient(&[
            "firewall-cmd",
            "--permanent",
            "--remove-port=8787/tcp",
            "--remove-port=5353/udp",
        ]));
        a.push(run_lenient(&["firewall-cmd", "--reload"]));
    }
    a.push(Action::RemoveDir(OPT.into()));
    if purge {
        a.push(Action::RemoveDir(DATA.into()));
        if f.user_exists {
            a.push(run_lenient(&["userdel", USER]));
        }
    } else {
        a.push(Action::Note(format!(
            "Đã gỡ máy chủ; dữ liệu vẫn ở {DATA} (xóa luôn bằng uninstall --purge)."
        )));
    }
    a
}

#[cfg(test)]
mod tests {
    use super::super::describe;
    use super::*;

    fn lines(actions: &[Action]) -> Vec<String> {
        actions.iter().map(describe).collect()
    }

    fn index_of(lines: &[String], needle: &str) -> usize {
        lines
            .iter()
            .position(|l| l.contains(needle))
            .unwrap_or_else(|| panic!("no step contains {needle:?} in:\n{}", lines.join("\n")))
    }

    fn fresh() -> Facts {
        Facts {
            is_root: true,
            exe: "/home/u/expense-server-0.4.0-linux-x86_64/expense-server".into(),
            downloads_src: Some("/home/u/expense-server-0.4.0-linux-x86_64/downloads".into()),
            ufw_active: true,
            lan_ip: Some("192.168.0.137".into()),
            ..Facts::default()
        }
    }

    #[test]
    fn the_unit_serves_the_lan_from_the_data_folder() {
        let unit = systemd_unit();
        assert!(
            unit.contains(
                "ExecStart=/opt/expense-server/expense-server serve --bind 0.0.0.0:8787 \
                 --data /var/lib/expense-server --downloads /opt/expense-server/downloads"
            ),
            "{unit}"
        );
        assert!(unit.contains("User=expense"));
        assert!(unit.contains("ReadWritePaths=/var/lib/expense-server"));
        assert!(unit.contains("ProtectSystem=strict"));
        assert!(unit.contains("WantedBy=multi-user.target"));
        assert!(!unit.contains("--lan-name"));
    }

    #[test]
    fn the_redirect_is_its_own_table_and_not_tied_to_an_interface() {
        let nft = nft_rules();
        assert!(nft.contains("delete table ip expense_lan"), "{nft}");
        assert!(nft.contains("type nat hook prerouting priority dstnat"));
        assert!(nft.contains("tcp dport 80 fib daddr type local redirect to :8787"));
        assert!(!nft.contains("iifname"));
        assert!(redirect_unit()
            .contains("ExecStart=/usr/sbin/nft -f /etc/expense-server/lan-redirect.nft"));
    }

    #[test]
    fn port_80_counts_as_taken_only_on_a_lan_address() {
        let caddy_on_loopback = "LISTEN 0 4096 127.0.0.1:80 0.0.0.0:* users:((\"docker-proxy\"))\n\
                                 LISTEN 0 128 0.0.0.0:8787 0.0.0.0:*\n";
        assert!(!port80_taken_on_lan(caddy_on_loopback));
        assert!(!port80_taken_on_lan("LISTEN 0 511 [::1]:80 [::]:*\n"));
        assert!(!port80_taken_on_lan(
            "LISTEN 0 511 127.0.0.53%lo:80 0.0.0.0:*\n"
        ));
        assert!(!port80_taken_on_lan(
            "LISTEN 0 511 0.0.0.0:8080 0.0.0.0:*\n"
        ));
        assert!(port80_taken_on_lan("LISTEN 0 511 0.0.0.0:80 0.0.0.0:*\n"));
        assert!(port80_taken_on_lan("LISTEN 0 511 [::]:80 [::]:*\n"));
        assert!(port80_taken_on_lan(
            "LISTEN 0 511 192.168.0.137:80 0.0.0.0:*\n"
        ));
        assert!(port80_taken_on_lan("LISTEN 0 511 *:80 *:*\n"));
    }

    #[test]
    fn a_fresh_install_does_every_step_in_order() {
        let l = lines(&install_plan(&fresh()));
        let copy = index_of(
            &l,
            "chép /home/u/expense-server-0.4.0-linux-x86_64/expense-server -> /opt/expense-server/expense-server",
        );
        let downloads = index_of(&l, "-> /opt/expense-server/downloads");
        let user = index_of(
            &l,
            "$ useradd --system --home /var/lib/expense-server --shell /usr/sbin/nologin expense",
        );
        let admin = index_of(
            &l,
            "tạo tài khoản quản trị đầu tiên trong /var/lib/expense-server",
        );
        let chown = index_of(&l, "$ chown -R expense:expense /var/lib/expense-server");
        let unit = index_of(&l, "ghi /etc/systemd/system/expense-server.service");
        let nft = index_of(&l, "ghi /etc/expense-server/lan-redirect.nft");
        let reload = index_of(&l, "$ systemctl daemon-reload");
        let enable = index_of(&l, "$ systemctl enable expense-server");
        let restart = index_of(&l, "$ systemctl restart expense-server");
        let redirect = index_of(&l, "$ systemctl restart expense-lan-redirect");
        let ufw = index_of(&l, "$ ufw allow 8787/tcp comment expense-server");
        index_of(&l, "$ ufw allow 5353/udp comment expense-server-mdns");
        index_of(&l, "http://chitieu.local/");
        index_of(&l, "http://192.168.0.137:8787");
        assert!(copy < downloads && downloads < user && user < admin && admin < chown);
        assert!(chown < unit && unit < reload && nft < reload);
        assert!(reload < enable && enable < restart && restart < redirect && redirect < ufw);
        assert!(
            !l.iter().any(|s| s.contains("systemctl stop")),
            "nothing runs yet"
        );
        assert!(!l.iter().any(|s| s.contains("firewall-cmd")));
    }

    #[test]
    fn a_reinstall_stops_the_service_before_replacing_its_binary_and_keeps_the_data() {
        let f = Facts {
            user_exists: true,
            service_active: true,
            service_installed: true,
            redirect_installed: true,
            has_accounts: true,
            downloads_src: None,
            exe: "/tmp/expense-server".into(),
            ..fresh()
        };
        let l = lines(&install_plan(&f));
        let stop = index_of(&l, "$ systemctl stop expense-server");
        let copy = index_of(
            &l,
            "chép /tmp/expense-server -> /opt/expense-server/expense-server",
        );
        assert!(stop < copy);
        assert!(!l.iter().any(|s| s.contains("useradd")));
        assert!(!l.iter().any(|s| s.contains("tạo tài khoản quản trị")));
        assert!(
            !l.iter().any(|s| s.starts_with("chép các tệp")),
            "no downloads beside /tmp"
        );
        assert!(
            !l.iter().any(|s| s.starts_with("xóa")),
            "a re-install removes nothing"
        );
    }

    #[test]
    fn running_the_installed_binary_copies_nothing() {
        let f = Facts {
            exe: "/opt/expense-server/expense-server".into(),
            exe_is_installed: true,
            downloads_src: None,
            ..fresh()
        };
        let l = lines(&install_plan(&f));
        assert!(!l.iter().any(|s| s.starts_with("chép")), "{}", l.join("\n"));
        assert!(!l.iter().any(|s| s.contains("systemctl stop")));
    }

    #[test]
    fn a_busy_port_80_is_left_alone_with_a_warning() {
        let f = Facts {
            port80_on_lan: true,
            ..fresh()
        };
        let l = lines(&install_plan(&f));
        assert!(!l.iter().any(|s| s.contains("lan-redirect.nft")));
        assert!(!l.iter().any(|s| s.contains("expense-lan-redirect")));
        index_of(&l, "cổng 80 đang được dùng");
        index_of(&l, "http://chitieu.local:8787");
    }

    #[test]
    fn firewalld_is_opened_when_it_runs_instead_of_ufw() {
        let f = Facts {
            ufw_active: false,
            firewalld_active: true,
            ..fresh()
        };
        let l = lines(&install_plan(&f));
        index_of(
            &l,
            "$ firewall-cmd --permanent --add-port=8787/tcp --add-port=5353/udp",
        );
        index_of(&l, "$ firewall-cmd --reload");
        assert!(!l.iter().any(|s| s.contains("ufw")));
    }

    #[test]
    fn uninstall_removes_the_setup_and_keeps_the_data_unless_purged() {
        let f = Facts {
            user_exists: true,
            service_installed: true,
            redirect_installed: true,
            ..fresh()
        };
        let l = lines(&uninstall_plan(&f, false));
        let redirect = index_of(&l, "$ systemctl disable --now expense-lan-redirect");
        let service = index_of(&l, "$ systemctl disable --now expense-server");
        let unit = index_of(&l, "xóa /etc/systemd/system/expense-server.service");
        index_of(&l, "xóa /etc/systemd/system/expense-lan-redirect.service");
        index_of(&l, "xóa thư mục /etc/expense-server");
        let reload = index_of(&l, "$ systemctl daemon-reload");
        index_of(&l, "$ ufw delete allow 8787/tcp");
        index_of(&l, "$ ufw delete allow 5353/udp");
        index_of(&l, "xóa thư mục /opt/expense-server");
        index_of(&l, "dữ liệu vẫn ở /var/lib/expense-server");
        assert!(redirect < service && service < unit && unit < reload);
        assert!(!l
            .iter()
            .any(|s| s.contains("xóa thư mục /var/lib/expense-server")));
        assert!(!l.iter().any(|s| s.contains("userdel")));

        let purged = lines(&uninstall_plan(&f, true));
        index_of(&purged, "xóa thư mục /var/lib/expense-server");
        index_of(&purged, "$ userdel expense");
    }
}
