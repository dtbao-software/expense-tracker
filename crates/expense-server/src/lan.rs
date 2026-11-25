//! The server's LAN name: `serve` answers mDNS for `chitieu.local`, so another
//! machine on the same network opens `http://chitieu.local:8787` (or
//! `http://chitieu.local/` where `install` set up the port 80 redirect) instead
//! of typing an IP address.
//!
//! On whenever the server listens on a LAN-reachable address; a loopback bind
//! (the Cloudflare Tunnel setup) cannot be reached from the LAN, so nothing is
//! announced there.

use mdns_sd::{IfKind, ServiceDaemon, ServiceInfo};
use std::net::SocketAddr;

/// The one LAN name the server announces, as `chitieu.local`.
pub const LAN_NAME: &str = "chitieu";

/// Whether `serve` on `bind` announces [`LAN_NAME`]: only a bind other machines
/// can reach. An mDNS name pointing at 127.0.0.1 would only produce a confusing
/// timeout on the other machine.
pub fn announces(bind: SocketAddr) -> bool {
    !bind.ip().is_loopback()
}

/// Answer mDNS for `chitieu.local` and announce an `_http._tcp` service on the
/// bound port. The returned daemon keeps answering until it is shut down.
///
/// IPv4 only: browsers handle an IPv6 link-local answer badly (it needs a zone
/// id), and loopback addresses mean nothing to another machine. A bind to one
/// address announces that address only; `0.0.0.0` announces every LAN interface.
pub fn advertise(bind: SocketAddr) -> Result<ServiceDaemon, String> {
    let fail =
        |e: mdns_sd::Error| format!("Không bật được tên {LAN_NAME}.local trong mạng LAN: {e}");
    let daemon = ServiceDaemon::new().map_err(fail)?;
    daemon
        .disable_interface(vec![IfKind::IPv6, IfKind::LoopbackV4, IfKind::LoopbackV6])
        .map_err(fail)?;
    let host = format!("{LAN_NAME}.local.");
    let props = [("path", "/")];
    let info = if bind.ip().is_unspecified() {
        ServiceInfo::new(
            "_http._tcp.local.",
            LAN_NAME,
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
            LAN_NAME,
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
    fn only_a_lan_reachable_bind_is_announced() {
        assert!(announces("0.0.0.0:8787".parse().unwrap()));
        assert!(announces("192.168.0.137:8787".parse().unwrap()));
        assert!(!announces("127.0.0.1:8787".parse().unwrap()));
        assert!(!announces("[::1]:8787".parse().unwrap()));
    }
}
