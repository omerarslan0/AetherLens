//! Rules that flag a captured packet as a suspicious connection.
//!
//! This module has no packet-capture dependencies, so its rules build and
//! are tested on every platform, with or without the `packet-capture` feature.

// Only the live capture loop calls into this module.
#![cfg_attr(not(feature = "packet-capture"), allow(dead_code))]

use compact_str::CompactString;

use crate::models::common::{CapturedPacket, SuspiciousConnection};

/// Outbound destination ports that are rarely legitimate from a workstation,
/// with the reason shown in the dashboard and a confidence score.
const SUSPICIOUS_PORTS: &[(u16, &str, f64)] = &[
    (23, "Outbound Telnet attempt", 0.96),
    (445, "Outbound SMB connection", 0.92),
    (3389, "Outbound RDP session", 0.85),
    (6667, "Outbound IRC channel", 0.88),
];

/// Returns a suspicious-connection record when an outbound packet targets
/// one of [`SUSPICIOUS_PORTS`]. Inbound packets are never flagged.
pub fn score_suspicious(packet: &CapturedPacket) -> Option<SuspiciousConnection> {
    if !packet.outbound {
        return None;
    }

    let port = remote_port(&packet.remote_addr)?;
    let &(_, reason, score) = SUSPICIOUS_PORTS.iter().find(|(p, _, _)| *p == port)?;

    Some(SuspiciousConnection {
        process: packet.process.clone(),
        remote_addr: packet.remote_addr.clone(),
        reason: CompactString::from(reason),
        score,
        timestamp: packet.timestamp,
    })
}

/// Parses the port from `host:port`, including bracketed IPv6 (`[::1]:23`).
fn remote_port(addr: &str) -> Option<u16> {
    addr.rsplit_once(':')?.1.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn packet(remote_addr: &str, outbound: bool) -> CapturedPacket {
        CapturedPacket {
            process: CompactString::from("test_process.exe"),
            local_addr: CompactString::from("192.168.1.10:12345"),
            remote_addr: CompactString::from(remote_addr),
            protocol: CompactString::from("TCP"),
            bytes: 64,
            timestamp: 123_456_789,
            outbound,
        }
    }

    #[test]
    fn flags_every_listed_port() {
        for &(port, reason, score) in SUSPICIOUS_PORTS {
            let addr = format!("1.2.3.4:{port}");
            let sus = score_suspicious(&packet(&addr, true))
                .unwrap_or_else(|| panic!("port {port} should be flagged"));
            assert_eq!(sus.reason, reason);
            assert_eq!(sus.score, score);
            assert_eq!(sus.remote_addr, addr);
            assert_eq!(sus.process, "test_process.exe");
            assert_eq!(sus.timestamp, 123_456_789);
        }
    }

    #[test]
    fn ignores_ordinary_ports() {
        for port in [53, 80, 443, 8080] {
            let addr = format!("8.8.8.8:{port}");
            assert!(
                score_suspicious(&packet(&addr, true)).is_none(),
                "port {port}"
            );
        }
    }

    #[test]
    fn ignores_inbound_traffic() {
        assert!(score_suspicious(&packet("1.2.3.4:23", false)).is_none());
    }

    #[test]
    fn handles_ipv6_addresses() {
        let sus = score_suspicious(&packet("[2001:db8::1]:3389", true)).expect("RDP over IPv6");
        assert_eq!(sus.reason, "Outbound RDP session");
    }

    #[test]
    fn ignores_malformed_addresses() {
        for addr in [
            "",
            "1.2.3.4",
            "1.2.3.4:",
            "1.2.3.4:notaport",
            "1.2.3.4:70000",
        ] {
            assert!(score_suspicious(&packet(addr, true)).is_none(), "{addr:?}");
        }
    }
}
