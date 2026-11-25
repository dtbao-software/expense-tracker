//! Windows: a Scheduled Task that runs the server as SYSTEM at boot, data in
//! `%ProgramData%\expense-server`, port 80 forwarded to 8787 by `netsh
//! interface portproxy`, and inbound Windows Firewall rules.

use super::{probe, probe_ok, run, run_lenient, Action};
use std::path::Path;

pub const NEEDS_ADMIN: &str =
    "Cần quyền Administrator: mở PowerShell bằng \"Run as administrator\" rồi chạy lại.";

const TASK: &str = "Expense Tracker Server";
const RULE: &str = "Expense Tracker Server";
const RULE_MDNS: &str = "Expense Tracker Server mDNS";

/// What the installer needs to know about the machine.
#[derive(Debug, Clone, Default)]
pub struct Facts {
    pub is_admin: bool,
    pub program_files: String,
    pub program_data: String,
    /// The binary running this command.
    pub exe: String,
    /// It is already the installed one, so there is nothing to copy.
    pub exe_is_installed: bool,
    /// `downloads\` beside the running binary, when there is one to copy.
    pub downloads_src: Option<String>,
    pub task_exists: bool,
    /// Our port 80 -> 8787 forward is already set up.
    pub proxy_installed: bool,
    /// Something listens on port 80 (our own forward included).
    pub port80_busy: bool,
    pub has_accounts: bool,
    pub lan_ip: Option<String>,
}

impl Facts {
    fn dir(&self) -> String {
        format!(r"{}\Expense Tracker Server", self.program_files)
    }
    fn bin(&self) -> String {
        format!(r"{}\expense-server.exe", self.dir())
    }
    fn downloads(&self) -> String {
        format!(r"{}\downloads", self.dir())
    }
    fn data(&self) -> String {
        format!(r"{}\expense-server", self.program_data)
    }
    fn xml_path(&self) -> String {
        format!(r"{}\task.xml", self.data())
    }

    pub fn gather() -> Result<Self, String> {
        let program_files =
            std::env::var("ProgramFiles").unwrap_or_else(|_| r"C:\Program Files".into());
        let program_data =
            std::env::var("ProgramData").unwrap_or_else(|_| r"C:\ProgramData".into());
        let exe = std::env::current_exe()
            .map_err(|e| format!("Không xác định được đường dẫn chương trình: {e}"))?;
        let mut f = Self {
            program_files,
            program_data,
            ..Self::default()
        };
        let same = |a: &Path, b: &str| {
            let b = Path::new(b);
            match (a.canonicalize(), b.canonicalize()) {
                (Ok(x), Ok(y)) => x == y,
                _ => false,
            }
        };
        f.exe_is_installed = same(&exe, &f.bin());
        f.downloads_src = exe
            .parent()
            .filter(|d| !same(d, &f.dir()))
            .map(|d| d.join("downloads"))
            .filter(|d| d.is_dir())
            .map(|d| d.display().to_string());
        f.exe = exe.display().to_string();
        f.is_admin = probe_ok("net", &["session"]);
        f.task_exists = probe_ok("schtasks", &["/Query", "/TN", TASK]);
        f.proxy_installed = probe("netsh", &["interface", "portproxy", "show", "v4tov4"])
            .is_some_and(|s| proxy_present(&s));
        f.port80_busy = probe("netstat", &["-ano", "-p", "TCP"])
            .is_some_and(|s| port80_listening(&s))
            || probe("netstat", &["-ano", "-p", "TCPv6"]).is_some_and(|s| port80_listening(&s));
        f.has_accounts = super::has_accounts(Path::new(&f.data()));
        f.lan_ip = super::lan_ip();
        Ok(f)
    }
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// The Scheduled Task definition `install` imports. XML rather than plain
/// `schtasks` flags, because those leave the 72-hour execution limit on, which
/// would stop the server after three days.
pub fn task_xml(f: &Facts) -> String {
    let args = format!(
        r#"serve --bind 0.0.0.0:8787 --data "{}" --downloads "{}""#,
        f.data(),
        f.downloads()
    );
    [
        r#"<?xml version="1.0" encoding="UTF-16"?>"#,
        r#"<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">"#,
        "  <RegistrationInfo>",
        "    <Description>Expense Tracker server (http://chitieu.local/). Written by expense-server install.</Description>",
        "  </RegistrationInfo>",
        "  <Triggers>",
        "    <BootTrigger>",
        "      <Enabled>true</Enabled>",
        "    </BootTrigger>",
        "  </Triggers>",
        "  <Principals>",
        r#"    <Principal id="Author">"#,
        "      <UserId>S-1-5-18</UserId>",
        "      <RunLevel>HighestAvailable</RunLevel>",
        "    </Principal>",
        "  </Principals>",
        "  <Settings>",
        "    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>",
        "    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>",
        "    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>",
        "    <AllowHardTerminate>true</AllowHardTerminate>",
        "    <StartWhenAvailable>true</StartWhenAvailable>",
        "    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>",
        "    <RestartOnFailure>",
        "      <Interval>PT1M</Interval>",
        "      <Count>999</Count>",
        "    </RestartOnFailure>",
        "    <Enabled>true</Enabled>",
        "  </Settings>",
        r#"  <Actions Context="Author">"#,
        "    <Exec>",
        &format!("      <Command>{}</Command>", xml_escape(&f.bin())),
        &format!("      <Arguments>{}</Arguments>", xml_escape(&args)),
        &format!("      <WorkingDirectory>{}</WorkingDirectory>", xml_escape(&f.dir())),
        "    </Exec>",
        "  </Actions>",
        "</Task>",
        "",
    ]
    .join("\r\n")
}

/// Whether anything listens on TCP port 80, from `netstat -ano` output.
pub fn port80_listening(netstat: &str) -> bool {
    netstat.lines().any(|line| {
        let cols: Vec<&str> = line.split_whitespace().collect();
        cols.len() >= 4
            && cols[0].eq_ignore_ascii_case("TCP")
            && cols[3].eq_ignore_ascii_case("LISTENING")
            && cols[1]
                .rsplit_once(':')
                .is_some_and(|(_, port)| port == "80")
    })
}

/// Whether `netsh interface portproxy show v4tov4` lists our 80 -> 8787 forward.
pub fn proxy_present(portproxy: &str) -> bool {
    portproxy.lines().any(|line| {
        let cols: Vec<&str> = line.split_whitespace().collect();
        cols.len() == 4 && cols[1] == "80" && cols[2] == "127.0.0.1" && cols[3] == "8787"
    })
}

/// Every step of `install` on this machine, in order. Idempotent: a re-run
/// rewrites the task and the rules and keeps the data.
pub fn install_plan(f: &Facts) -> Vec<Action> {
    let mut a = Vec::new();
    // A running exe cannot be overwritten.
    if f.task_exists && !f.exe_is_installed {
        a.push(run_lenient(&["schtasks", "/End", "/TN", TASK]));
    }
    a.push(Action::MkDir(f.dir()));
    if !f.exe_is_installed {
        a.push(Action::Copy {
            from: f.exe.clone(),
            to: f.bin(),
        });
    }
    if let Some(src) = &f.downloads_src {
        a.push(Action::CopyFiles {
            from: src.clone(),
            to: f.downloads(),
        });
    }
    a.push(Action::MkDir(f.data()));
    if !f.has_accounts {
        a.push(Action::FirstAdmin { data_dir: f.data() });
    }
    a.push(Action::WriteUtf16 {
        path: f.xml_path(),
        text: task_xml(f),
    });
    a.push(run(&[
        "schtasks",
        "/Create",
        "/TN",
        TASK,
        "/XML",
        &f.xml_path(),
        "/F",
    ]));
    a.push(run(&["schtasks", "/Run", "/TN", TASK]));
    // Our own forward is what listens on port 80 after a first install.
    let port80_free_or_ours = f.proxy_installed || !f.port80_busy;
    if !port80_free_or_ours {
        a.push(Action::Note(
            "Bỏ qua chuyển hướng cổng 80: cổng 80 đang được dùng bởi một chương trình khác.".into(),
        ));
    } else if !f.proxy_installed {
        a.push(run(&[
            "netsh",
            "interface",
            "portproxy",
            "add",
            "v4tov4",
            "listenport=80",
            "listenaddress=0.0.0.0",
            "connectport=8787",
            "connectaddress=127.0.0.1",
        ]));
    }
    let ports = if port80_free_or_ours {
        "localport=80,8787"
    } else {
        "localport=8787"
    };
    let rule = format!("name={RULE}");
    let rule_mdns = format!("name={RULE_MDNS}");
    a.push(run_lenient(&[
        "netsh",
        "advfirewall",
        "firewall",
        "delete",
        "rule",
        &rule,
    ]));
    a.push(run_lenient(&[
        "netsh",
        "advfirewall",
        "firewall",
        "delete",
        "rule",
        &rule_mdns,
    ]));
    a.push(run(&[
        "netsh",
        "advfirewall",
        "firewall",
        "add",
        "rule",
        &rule,
        "dir=in",
        "action=allow",
        "protocol=TCP",
        ports,
    ]));
    a.push(run(&[
        "netsh",
        "advfirewall",
        "firewall",
        "add",
        "rule",
        &rule_mdns,
        "dir=in",
        "action=allow",
        "protocol=UDP",
        "localport=5353",
    ]));
    a.push(Action::Note(format!(
        "Xong: task \"{TASK}\" chạy máy chủ bằng tài khoản SYSTEM và tự khởi động cùng Windows."
    )));
    a.push(Action::Note(if port80_free_or_ours {
        "Trong mạng LAN: http://chitieu.local/".into()
    } else {
        "Trong mạng LAN: http://chitieu.local:8787".into()
    }));
    if let Some(ip) = &f.lan_ip {
        a.push(Action::Note(format!("Theo địa chỉ IP: http://{ip}:8787")));
    }
    a.push(Action::Note(format!("Dữ liệu: {}", f.data())));
    a
}

/// Every step of `uninstall`, in order. The data stays unless `purge`.
pub fn uninstall_plan(f: &Facts, purge: bool) -> Vec<Action> {
    let mut a = Vec::new();
    if f.task_exists {
        a.push(run_lenient(&["schtasks", "/End", "/TN", TASK]));
        a.push(run_lenient(&["schtasks", "/Delete", "/TN", TASK, "/F"]));
    }
    if f.proxy_installed {
        a.push(run_lenient(&[
            "netsh",
            "interface",
            "portproxy",
            "delete",
            "v4tov4",
            "listenport=80",
            "listenaddress=0.0.0.0",
        ]));
    }
    let rule = format!("name={RULE}");
    let rule_mdns = format!("name={RULE_MDNS}");
    a.push(run_lenient(&[
        "netsh",
        "advfirewall",
        "firewall",
        "delete",
        "rule",
        &rule,
    ]));
    a.push(run_lenient(&[
        "netsh",
        "advfirewall",
        "firewall",
        "delete",
        "rule",
        &rule_mdns,
    ]));
    if f.exe_is_installed {
        a.push(Action::Note(format!(
            "Thư mục {} còn lại vì chương trình đang chạy từ đó; xóa nó sau khi lệnh này kết thúc.",
            f.dir()
        )));
    } else {
        a.push(Action::RemoveDir(f.dir()));
    }
    if purge {
        a.push(Action::RemoveDir(f.data()));
    } else {
        a.push(Action::RemoveFile(f.xml_path()));
        a.push(Action::Note(format!(
            "Đã gỡ máy chủ; dữ liệu vẫn ở {} (xóa luôn bằng uninstall --purge).",
            f.data()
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
            is_admin: true,
            program_files: r"C:\Program Files".into(),
            program_data: r"C:\ProgramData".into(),
            exe: r"C:\Users\u\Downloads\expense-server-0.4.0-windows-x86_64\expense-server.exe"
                .into(),
            downloads_src: Some(
                r"C:\Users\u\Downloads\expense-server-0.4.0-windows-x86_64\downloads".into(),
            ),
            lan_ip: Some("192.168.0.223".into()),
            ..Facts::default()
        }
    }

    #[test]
    fn the_task_runs_forever_as_system_at_boot() {
        let xml = task_xml(&fresh());
        assert!(xml.contains("<BootTrigger>"), "{xml}");
        assert!(xml.contains("<UserId>S-1-5-18</UserId>"));
        assert!(xml.contains("<RunLevel>HighestAvailable</RunLevel>"));
        // schtasks' default stops a task after 72 hours; the server must not stop.
        assert!(xml.contains("<ExecutionTimeLimit>PT0S</ExecutionTimeLimit>"));
        assert!(xml.contains("<DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>"));
        assert!(xml.contains("<RestartOnFailure>"));
        assert!(xml.contains(
            r"<Command>C:\Program Files\Expense Tracker Server\expense-server.exe</Command>"
        ));
        assert!(xml.contains(
            r#"<Arguments>serve --bind 0.0.0.0:8787 --data "C:\ProgramData\expense-server" --downloads "C:\Program Files\Expense Tracker Server\downloads"</Arguments>"#
        ));
    }

    #[test]
    fn port_80_is_busy_when_anything_listens_on_it() {
        let idle = "  TCP    0.0.0.0:135    0.0.0.0:0    LISTENING    1234\r\n\
                    \x20 TCP    0.0.0.0:8080   0.0.0.0:0    LISTENING    99\r\n";
        assert!(!port80_listening(idle));
        assert!(port80_listening(
            "  TCP    0.0.0.0:80     0.0.0.0:0    LISTENING    4\r\n"
        ));
        assert!(port80_listening(
            "  TCP    [::]:80        [::]:0       LISTENING    4\r\n"
        ));
        assert!(port80_listening(
            "  TCP    127.0.0.1:80   0.0.0.0:0    LISTENING    7\r\n"
        ));
        assert!(!port80_listening(
            "  TCP    192.168.0.223:51080  1.2.3.4:80  ESTABLISHED  7\r\n"
        ));
    }

    #[test]
    fn our_proxy_is_recognised_in_netsh_output() {
        let ours = "Listen on ipv4:             Connect to ipv4:\r\n\r\n\
                    Address         Port        Address         Port\r\n\
                    --------------- ----------  --------------- ----------\r\n\
                    0.0.0.0         80          127.0.0.1       8787\r\n";
        assert!(proxy_present(ours));
        assert!(!proxy_present(""));
        assert!(!proxy_present(
            "0.0.0.0         8080        127.0.0.1       3000\r\n"
        ));
    }

    #[test]
    fn a_fresh_install_does_every_step_in_order() {
        let l = lines(&install_plan(&fresh()));
        let copy = index_of(
            &l,
            r"-> C:\Program Files\Expense Tracker Server\expense-server.exe",
        );
        let downloads = index_of(&l, r"-> C:\Program Files\Expense Tracker Server\downloads");
        let admin = index_of(
            &l,
            r"tạo tài khoản quản trị đầu tiên trong C:\ProgramData\expense-server",
        );
        let xml = index_of(&l, r"ghi C:\ProgramData\expense-server\task.xml");
        let create = index_of(
            &l,
            r#"$ schtasks /Create /TN Expense Tracker Server /XML C:\ProgramData\expense-server\task.xml /F"#,
        );
        let run = index_of(&l, "$ schtasks /Run /TN Expense Tracker Server");
        let proxy = index_of(&l, "$ netsh interface portproxy add v4tov4 listenport=80 listenaddress=0.0.0.0 connectport=8787 connectaddress=127.0.0.1");
        let fw = index_of(&l, "$ netsh advfirewall firewall add rule name=Expense Tracker Server dir=in action=allow protocol=TCP localport=80,8787");
        index_of(&l, "$ netsh advfirewall firewall add rule name=Expense Tracker Server mDNS dir=in action=allow protocol=UDP localport=5353");
        index_of(&l, "http://chitieu.local/");
        index_of(&l, "http://192.168.0.223:8787");
        assert!(
            copy < downloads && downloads < admin && admin < xml && xml < create && create < run
        );
        assert!(proxy < fw || fw < proxy);
        assert!(!l.iter().any(|s| s.contains("/End")), "nothing runs yet");
    }

    #[test]
    fn a_reinstall_ends_the_task_before_replacing_the_binary_and_keeps_the_data() {
        let f = Facts {
            task_exists: true,
            proxy_installed: true,
            port80_busy: true,
            has_accounts: true,
            downloads_src: None,
            ..fresh()
        };
        let l = lines(&install_plan(&f));
        let end = index_of(&l, "$ schtasks /End /TN Expense Tracker Server");
        let copy = index_of(
            &l,
            r"-> C:\Program Files\Expense Tracker Server\expense-server.exe",
        );
        assert!(end < copy);
        assert!(
            !l.iter().any(|s| s.contains("portproxy add")),
            "our proxy is already there"
        );
        assert!(
            !l.iter().any(|s| s.contains("cổng 80 đang được dùng")),
            "port 80 is ours"
        );
        assert!(!l.iter().any(|s| s.contains("tạo tài khoản quản trị")));
        index_of(&l, "http://chitieu.local/");
    }

    #[test]
    fn a_port_80_used_by_someone_else_is_left_alone() {
        let f = Facts {
            port80_busy: true,
            ..fresh()
        };
        let l = lines(&install_plan(&f));
        assert!(!l.iter().any(|s| s.contains("portproxy")));
        index_of(&l, "cổng 80 đang được dùng");
        index_of(&l, "http://chitieu.local:8787");
        index_of(&l, "localport=8787");
    }

    #[test]
    fn uninstall_removes_the_setup_and_keeps_the_data_unless_purged() {
        let f = Facts {
            task_exists: true,
            proxy_installed: true,
            ..fresh()
        };
        let l = lines(&uninstall_plan(&f, false));
        let end = index_of(&l, "$ schtasks /End /TN Expense Tracker Server");
        let delete = index_of(&l, "$ schtasks /Delete /TN Expense Tracker Server /F");
        index_of(
            &l,
            "$ netsh interface portproxy delete v4tov4 listenport=80 listenaddress=0.0.0.0",
        );
        index_of(
            &l,
            "$ netsh advfirewall firewall delete rule name=Expense Tracker Server",
        );
        index_of(
            &l,
            "$ netsh advfirewall firewall delete rule name=Expense Tracker Server mDNS",
        );
        index_of(&l, r"xóa thư mục C:\Program Files\Expense Tracker Server");
        index_of(&l, r"dữ liệu vẫn ở C:\ProgramData\expense-server");
        assert!(end < delete);
        assert!(!l
            .iter()
            .any(|s| s.contains(r"xóa thư mục C:\ProgramData\expense-server")));

        let purged = lines(&uninstall_plan(&f, true));
        index_of(&purged, r"xóa thư mục C:\ProgramData\expense-server");

        let from_inside = Facts {
            exe_is_installed: true,
            ..f
        };
        let l = lines(&uninstall_plan(&from_inside, false));
        assert!(
            !l.iter()
                .any(|s| s.contains(r"xóa thư mục C:\Program Files\Expense Tracker Server")),
            "a running exe cannot delete its own folder on Windows"
        );
        index_of(&l, r"C:\Program Files\Expense Tracker Server");
    }
}
