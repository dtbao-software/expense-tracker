//! A LAN hostname for the server: `serve --lan-name chitieu` answers mDNS queries
//! for `chitieu.local`, so another machine on the same network opens
//! `http://chitieu.local:8787` instead of typing an IP address.
//!
//! Off by default. It only makes sense with a non-loopback `--bind`, since a
//! server on 127.0.0.1 cannot be reached from the LAN at all.

use mdns_sd::{IfKind, ServiceDaemon, ServiceInfo};
use std::net::SocketAddr;

const BAD_NAME: &str =
    "Tên trong mạng LAN chỉ gồm chữ không dấu, số và dấu gạch ngang (tối đa 63 ký tự), ví dụ: chitieu";

/// The label `name` stands for, lower-cased, with an optional trailing `.local`
/// removed: 1-63 of `a-z`, `0-9` and `-`, not starting or ending with `-`.
pub fn lan_hostname(name: &str) -> Result<String, String> {
    let lower = name.trim().to_ascii_lowercase();
    let label = lower.trim_end_matches('.');
    let label = label.strip_suffix(".local").unwrap_or(label);
    let ok = (1..=63).contains(&label.len())
        && label
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && !label.starts_with('-')
        && !label.ends_with('-');
    if ok {
        Ok(label.to_string())
    } else {
        Err(BAD_NAME.to_string())
    }
}

/// Refuse a loopback bind: an mDNS name pointing at a server nobody on the LAN
/// can connect to only produces a confusing timeout on the other machine.
pub fn check_bind(bind: SocketAddr) -> Result<(), String> {
    if bind.ip().is_loopback() {
        return Err(format!(
            "--lan-name cần máy khác trong mạng LAN kết nối được, nhưng máy chủ đang chỉ nghe trên {bind}. \
             Thêm --bind 0.0.0.0:{} để mở cho mạng LAN.",
            bind.port()
        ));
    }
    Ok(())
}

/// Answer mDNS for `<label>.local` and announce an `_http._tcp` service on the
/// bound port. The returned daemon keeps answering until it is shut down.
///
/// IPv4 only: browsers handle an IPv6 link-local answer badly (it needs a zone
/// id), and loopback addresses mean nothing to another machine. A bind to one
/// address announces that address only; `0.0.0.0` announces every LAN interface.
pub fn advertise(label: &str, bind: SocketAddr) -> Result<ServiceDaemon, String> {
    let fail = |e: mdns_sd::Error| format!("Không bật được tên {label}.local trong mạng LAN: {e}");
    let daemon = ServiceDaemon::new().map_err(fail)?;
    daemon
        .disable_interface(vec![IfKind::IPv6, IfKind::LoopbackV4, IfKind::LoopbackV6])
        .map_err(fail)?;
    let host = format!("{label}.local.");
    let props = [("path", "/")];
    let info = if bind.ip().is_unspecified() {
        ServiceInfo::new(
            "_http._tcp.local.",
            label,
            &host,
            (),
            bind.port(),
            &props[..],
        )
        .map_err(fail)?
        .enable_addr_auto()
    } else {
        daemon.disable_interface(IfKind::All).map_err(fail)?;
        daemon
            .enable_interface(IfKind::Addr(bind.ip()))
            .map_err(fail)?;
        ServiceInfo::new(
            "_http._tcp.local.",
            label,
            &host,
            bind.ip(),
            bind.port(),
            &props[..],
        )
        .map_err(fail)?
    };
    daemon.register(info).map_err(fail)?;
    Ok(daemon)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_normalised() {
        assert_eq!(lan_hostname("chitieu").unwrap(), "chitieu");
        assert_eq!(lan_hostname(" ChiTieu.local ").unwrap(), "chitieu");
        assert_eq!(lan_hostname("chi-tieu-2.LOCAL.").unwrap(), "chi-tieu-2");
        assert_eq!(lan_hostname(&"a".repeat(63)).unwrap(), "a".repeat(63));
    }

    #[test]
    fn bad_names_are_refused() {
        for bad in [
            "",
            ".local",
            "chi tieu",
            "-chitieu",
            "chitieu-",
            "chi.tieu",
            "chi_tieu",
            "chitiêu",
            &"a".repeat(64),
        ] {
            let err = lan_hostname(bad).expect_err(bad);
            assert!(err.contains("chitieu"), "the error shows an example: {err}");
        }
    }

    #[test]
    fn loopback_bind_is_refused_with_the_fix() {
        let err = check_bind("127.0.0.1:8787".parse().unwrap()).unwrap_err();
        assert!(err.contains("0.0.0.0:8787"), "{err}");
        assert!(check_bind("[::1]:8787".parse().unwrap()).is_err());
        assert!(check_bind("0.0.0.0:8787".parse().unwrap()).is_ok());
        assert!(check_bind("192.168.1.5:9000".parse().unwrap()).is_ok());
    }
}
