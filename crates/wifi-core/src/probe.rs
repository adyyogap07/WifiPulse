use std::net::Ipv4Addr;

use crate::model::PingStats;

/// Mengukur ping, jitter, dan packet loss ke satu host IPv4.
/// Di Windows menggunakan `IcmpSendEcho` (user-mode, tanpa admin & independen bahasa OS).
pub fn ping_host(host: &str, count: u32, timeout_ms: u32) -> PingStats {
    #[cfg(target_os = "windows")]
    {
        if let Ok(ip) = host.parse::<Ipv4Addr>() {
            return ping_ipv4_windows(ip, count, timeout_ms);
        }
    }

    PingStats {
        target: host.to_string(),
        sent: count,
        packet_loss_pct: 100.0,
        ..Default::default()
    }
}

/// Menghasilkan ping simulasi yang realistis untuk Mock Mode.
pub fn mock_ping_stats(target: &str, base_ms: f64, jitter: f64, tick: u64) -> PingStats {
    let offset = ((tick as f64 * 0.7).sin() * jitter) + ((tick as f64 * 0.31).cos() * (jitter * 0.4));
    let avg = (base_ms + offset).max(1.0);
    PingStats {
        target: target.to_string(),
        avg_ms: Some((avg * 10.0).round() / 10.0),
        min_ms: Some(((avg - jitter * 0.35).max(0.8) * 10.0).round() / 10.0),
        max_ms: Some(((avg + jitter * 0.45) * 10.0).round() / 10.0),
        jitter_ms: Some((jitter.abs() * 0.4 * 10.0).round() / 10.0),
        packet_loss_pct: 0.0,
        sent: 2,
        received: 2,
    }
}

/// Mendeteksi default gateway IPv4 aktif (misal `192.168.0.1`).
pub fn detect_default_gateway() -> Option<String> {
    #[cfg(target_os = "windows")]
    {
        return detect_gateway_windows();
    }
    #[cfg(not(target_os = "windows"))]
    {
        None
    }
}

#[cfg(target_os = "windows")]
fn ping_ipv4_windows(ip: Ipv4Addr, count: u32, timeout_ms: u32) -> PingStats {
    use std::ffi::c_void;
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::NetworkManagement::IpHelper::{
        IcmpCloseHandle, IcmpCreateFile, IcmpSendEcho, ICMP_ECHO_REPLY,
    };

    let target = ip.to_string();
    let count = count.max(1);

    let icmp_handle: HANDLE = match unsafe { IcmpCreateFile() } {
        Ok(h) if !h.is_invalid() => h,
        _ => {
            return PingStats {
                target,
                sent: count,
                packet_loss_pct: 100.0,
                ..Default::default()
            };
        }
    };

    let payload = [0x57u8; 32]; // 32 bytes payload
    let reply_size = std::mem::size_of::<ICMP_ECHO_REPLY>() + payload.len() + 8;
    let mut reply_buf = vec![0u8; reply_size];
    // IcmpSendEcho expects network byte order (u32 from little-endian memory of octets)
    let dest_addr = u32::from_ne_bytes(ip.octets());

    let mut samples: Vec<f64> = Vec::with_capacity(count as usize);

    for _ in 0..count {
        let replies = unsafe {
            IcmpSendEcho(
                icmp_handle,
                dest_addr,
                payload.as_ptr() as *const c_void,
                payload.len() as u16,
                None,
                reply_buf.as_mut_ptr() as *mut c_void,
                reply_size as u32,
                timeout_ms,
            )
        };
        if replies > 0 {
            let reply = unsafe { &*(reply_buf.as_ptr() as *const ICMP_ECHO_REPLY) };
            // IP_SUCCESS == 0
            if reply.Status == 0 {
                samples.push(reply.RoundTripTime as f64);
            }
        }
    }

    unsafe {
        let _ = IcmpCloseHandle(icmp_handle);
    }

    let received = samples.len() as u32;
    let packet_loss_pct = ((count - received) as f64 / count as f64) * 100.0;

    if samples.is_empty() {
        return PingStats {
            target,
            avg_ms: None,
            min_ms: None,
            max_ms: None,
            jitter_ms: None,
            packet_loss_pct,
            sent: count,
            received,
        };
    }

    let sum: f64 = samples.iter().sum();
    let avg = sum / samples.len() as f64;
    let min = samples.iter().cloned().fold(f64::INFINITY, f64::min);
    let max = samples.iter().cloned().fold(f64::NEG_INFINITY, f64::max);

    let jitter = if samples.len() >= 2 {
        let diffs: f64 = samples
            .windows(2)
            .map(|w| (w[1] - w[0]).abs())
            .sum();
        Some((diffs / (samples.len() - 1) as f64 * 10.0).round() / 10.0)
    } else {
        Some(0.0)
    };

    PingStats {
        target,
        avg_ms: Some((avg * 10.0).round() / 10.0),
        min_ms: Some((min * 10.0).round() / 10.0),
        max_ms: Some((max * 10.0).round() / 10.0),
        jitter_ms: jitter,
        packet_loss_pct: (packet_loss_pct * 10.0).round() / 10.0,
        sent: count,
        received,
    }
}

#[cfg(target_os = "windows")]
fn detect_gateway_windows() -> Option<String> {
    use windows::Win32::Foundation::ERROR_INSUFFICIENT_BUFFER;
    use windows::Win32::NetworkManagement::IpHelper::{GetIpForwardTable, MIB_IPFORWARDTABLE};

    let mut size = 0u32;
    let first = unsafe { GetIpForwardTable(None, &mut size, false) };
    if first != ERROR_INSUFFICIENT_BUFFER.0 || size == 0 {
        return None;
    }

    let mut buffer = vec![0u8; size as usize];
    let table_ptr = buffer.as_mut_ptr() as *mut MIB_IPFORWARDTABLE;
    let status = unsafe { GetIpForwardTable(Some(table_ptr), &mut size, false) };
    if status != 0 {
        return None;
    }

    let table = unsafe { &*table_ptr };
    let count = table.dwNumEntries as usize;
    let rows = unsafe { std::slice::from_raw_parts(table.table.as_ptr(), count) };

    let mut best: Option<(u32, Ipv4Addr)> = None;
    for row in rows {
        // Default route: destination == 0.0.0.0 and mask == 0.0.0.0
        if row.dwForwardDest == 0 && row.dwForwardMask == 0 {
            let gw = Ipv4Addr::from(row.dwForwardNextHop.to_ne_bytes());
            if !gw.is_unspecified() && !gw.is_loopback() {
                let metric = row.dwForwardMetric1;
                if best.map(|(m, _)| metric < m).unwrap_or(true) {
                    best = Some((metric, gw));
                }
            }
        }
    }

    best.map(|(_, ip)| ip.to_string())
}
