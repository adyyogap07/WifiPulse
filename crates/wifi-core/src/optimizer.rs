use std::net::{SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

use crate::model::{ActionResult, DnsBenchmarkItem};

struct DnsPreset {
    name: &'static str,
    primary: &'static str,
    secondary: &'static str,
    description: &'static str,
}

const DNS_PRESETS: &[DnsPreset] = &[
    DnsPreset {
        name: "Cloudflare",
        primary: "1.1.1.1",
        secondary: "1.0.0.1",
        description: "Sangat cepat & fokus privasi",
    },
    DnsPreset {
        name: "Google DNS",
        primary: "8.8.8.8",
        secondary: "8.8.4.4",
        description: "Stabil & handal secara global",
    },
    DnsPreset {
        name: "Quad9",
        primary: "9.9.9.9",
        secondary: "149.112.112.112",
        description: "Blokir domain berbahaya / malware",
    },
    DnsPreset {
        name: "AdGuard DNS",
        primary: "94.140.14.14",
        secondary: "94.140.15.15",
        description: "Blokir iklan & tracker",
    },
    DnsPreset {
        name: "OpenDNS",
        primary: "208.67.222.222",
        secondary: "208.67.220.220",
        description: "Alternatif stabil dari Cisco",
    },
];

/// Menjalankan benchmark waktu respon DNS nyata lewat UDP port 53
/// (tidak membutuhkan hak Administrator).
pub fn benchmark_dns(is_mock: bool) -> Vec<DnsBenchmarkItem> {
    if is_mock {
        return vec![
            DnsBenchmarkItem {
                name: "Cloudflare".into(),
                primary: "1.1.1.1".into(),
                secondary: "1.0.0.1".into(),
                description: "Sangat cepat & fokus privasi".into(),
                latency_ms: Some(14.2),
                reachable: true,
                is_fastest: true,
            },
            DnsBenchmarkItem {
                name: "Google DNS".into(),
                primary: "8.8.8.8".into(),
                secondary: "8.8.4.4".into(),
                description: "Stabil & handal secara global".into(),
                latency_ms: Some(21.6),
                reachable: true,
                is_fastest: false,
            },
            DnsBenchmarkItem {
                name: "Quad9".into(),
                primary: "9.9.9.9".into(),
                secondary: "149.112.112.112".into(),
                description: "Blokir domain berbahaya / malware".into(),
                latency_ms: Some(28.4),
                reachable: true,
                is_fastest: false,
            },
            DnsBenchmarkItem {
                name: "AdGuard DNS".into(),
                primary: "94.140.14.14".into(),
                secondary: "94.140.15.15".into(),
                description: "Blokir iklan & tracker".into(),
                latency_ms: Some(36.1),
                reachable: true,
                is_fastest: false,
            },
            DnsBenchmarkItem {
                name: "OpenDNS".into(),
                primary: "208.67.222.222".into(),
                secondary: "208.67.220.220".into(),
                description: "Alternatif stabil dari Cisco".into(),
                latency_ms: Some(41.8),
                reachable: true,
                is_fastest: false,
            },
        ];
    }

    let mut results = Vec::with_capacity(DNS_PRESETS.len());
    for preset in DNS_PRESETS {
        let mut samples = Vec::new();
        for _ in 0..2 {
            if let Some(ms) = query_dns_udp_ms(preset.primary, 900) {
                samples.push(ms);
            }
        }
        let latency_ms = if samples.is_empty() {
            None
        } else {
            let avg = samples.iter().sum::<f64>() / samples.len() as f64;
            Some((avg * 10.0).round() / 10.0)
        };
        results.push(DnsBenchmarkItem {
            name: preset.name.to_string(),
            primary: preset.primary.to_string(),
            secondary: preset.secondary.to_string(),
            description: preset.description.to_string(),
            latency_ms,
            reachable: latency_ms.is_some(),
            is_fastest: false,
        });
    }

    mark_fastest_dns(&mut results);
    results
}

pub fn mark_fastest_dns(items: &mut [DnsBenchmarkItem]) {
    items.sort_by(|a, b| match (a.latency_ms, b.latency_ms) {
        (Some(x), Some(y)) => x.partial_cmp(&y).unwrap_or(std::cmp::Ordering::Equal),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => std::cmp::Ordering::Equal,
    });
    for (idx, item) in items.iter_mut().enumerate() {
        item.is_fastest = idx == 0 && item.reachable;
    }
}

/// Mengirim DNS query standar (A record untuk `example.com`) lewat UDP:53
/// dan mengukur waktu sampai balasan diterima.
fn query_dns_udp_ms(server_ip: &str, timeout_ms: u64) -> Option<f64> {
    let addr: SocketAddr = format!("{server_ip}:53").parse().ok()?;
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket
        .set_read_timeout(Some(Duration::from_millis(timeout_ms)))
        .ok()?;
    socket
        .set_write_timeout(Some(Duration::from_millis(timeout_ms)))
        .ok()?;

    // DNS Header (12 bytes) + Question: example.com (type A, class IN)
    const DNS_QUERY: &[u8] = &[
        0x12, 0x34, // Transaction ID
        0x01, 0x00, // Standard query, recursion desired
        0x00, 0x01, // QDCOUNT = 1
        0x00, 0x00, // ANCOUNT = 0
        0x00, 0x00, // NSCOUNT = 0
        0x00, 0x00, // ARCOUNT = 0
        0x07, b'e', b'x', b'a', b'm', b'p', b'l', b'e', // "example"
        0x03, b'c', b'o', b'm', // "com"
        0x00, // End of name
        0x00, 0x01, // Type A
        0x00, 0x01, // Class IN
    ];

    let start = Instant::now();
    socket.send_to(DNS_QUERY, addr).ok()?;
    let mut buf = [0u8; 512];
    let (len, _) = socket.recv_from(&mut buf).ok()?;
    let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;

    // Pastikan ID balasan cocok (0x12, 0x34)
    if len >= 12 && buf[0] == 0x12 && buf[1] == 0x34 {
        Some(elapsed_ms)
    } else {
        None
    }
}

/// Membersihkan cache DNS Windows (`ipconfig /flushdns`).
pub fn flush_dns_cache() -> ActionResult {
    #[cfg(target_os = "windows")]
    {
        use std::process::Command;
        match Command::new("ipconfig").arg("/flushdns").output() {
            Ok(out) if out.status.success() => ActionResult {
                ok: true,
                message: "Cache DNS berhasil dibersihkan (ipconfig /flushdns).".to_string(),
            },
            Ok(out) => ActionResult {
                ok: false,
                message: format!(
                    "Gagal membersihkan DNS cache: {}",
                    String::from_utf8_lossy(&out.stderr).trim()
                ),
            },
            Err(e) => ActionResult {
                ok: false,
                message: format!("Gagal menjalankan ipconfig: {e}"),
            },
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        ActionResult {
            ok: false,
            message: "Flush DNS otomatis saat ini hanya didukung di Windows.".to_string(),
        }
    }
}

/// Menerapkan DNS statis (atau mengembalikan ke DHCP) pada adapter Wi-Fi aktif.
/// Di Windows membutuhkan izin Administrator (memunculkan prompt UAC bila perlu).
pub fn apply_dns_windows(primary: &str, secondary: &str, restore_dhcp: bool) -> ActionResult {
    #[cfg(target_os = "windows")]
    {
        use std::process::Command;

        let valid_ip = |s: &str| s.parse::<std::net::Ipv4Addr>().is_ok();
        if !restore_dhcp && (!valid_ip(primary) || (!secondary.is_empty() && !valid_ip(secondary))) {
            return ActionResult {
                ok: false,
                message: "Format alamat IP DNS tidak valid.".to_string(),
            };
        }

        let ps_inner = if restore_dhcp {
            "$if = (Get-NetAdapter | Where-Object { $_.Status -eq 'Up' -and ($_.Name -like '*Wi-Fi*' -or $_.InterfaceDescription -like '*Wireless*' -or $_.InterfaceDescription -like '*Wi-Fi*') } | Select-Object -First 1).Name; if (-not $if) { exit 2 }; Set-DnsClientServerAddress -InterfaceAlias $if -ResetServerAddresses; ipconfig /flushdns | Out-Null".to_string()
        } else if secondary.is_empty() {
            format!(
                "$if = (Get-NetAdapter | Where-Object {{ $_.Status -eq 'Up' -and ($_.Name -like '*Wi-Fi*' -or $_.InterfaceDescription -like '*Wireless*' -or $_.InterfaceDescription -like '*Wi-Fi*') }} | Select-Object -First 1).Name; if (-not $if) {{ exit 2 }}; Set-DnsClientServerAddress -InterfaceAlias $if -ServerAddresses ('{primary}'); ipconfig /flushdns | Out-Null"
            )
        } else {
            format!(
                "$if = (Get-NetAdapter | Where-Object {{ $_.Status -eq 'Up' -and ($_.Name -like '*Wi-Fi*' -or $_.InterfaceDescription -like '*Wireless*' -or $_.InterfaceDescription -like '*Wi-Fi*') }} | Select-Object -First 1).Name; if (-not $if) {{ exit 2 }}; Set-DnsClientServerAddress -InterfaceAlias $if -ServerAddresses ('{primary}','{secondary}'); ipconfig /flushdns | Out-Null"
            )
        };

        // Jalankan elevated lewat UAC agar tetap berfungsi meski app tidak dibuka sebagai Admin
        let escaped = ps_inner.replace('\'', "''");
        let launcher = format!(
            "try {{ $p = Start-Process powershell -Verb RunAs -Wait -PassThru -WindowStyle Hidden -ArgumentList '-NoProfile -ExecutionPolicy Bypass -Command \"{escaped}\"'; exit $p.ExitCode }} catch {{ exit 99 }}"
        );

        match Command::new("powershell")
            .args(["-NoProfile", "-Command", &launcher])
            .status()
        {
            Ok(status) if status.success() => ActionResult {
                ok: true,
                message: if restore_dhcp {
                    "DNS berhasil dikembalikan ke otomatis (DHCP router) dan cache di-flush."
                        .to_string()
                } else {
                    format!(
                        "DNS berhasil diubah ke {primary}{} dan cache DNS di-flush.",
                        if secondary.is_empty() {
                            String::new()
                        } else {
                            format!(" / {secondary}")
                        }
                    )
                },
            },
            Ok(status) if status.code() == Some(2) => ActionResult {
                ok: false,
                message: "Adapter Wi-Fi aktif tidak ditemukan.".to_string(),
            },
            Ok(status) if status.code() == Some(99) => ActionResult {
                ok: false,
                message: "Perubahan DNS dibatalkan (izin Administrator diperlukan).".to_string(),
            },
            Ok(status) => ActionResult {
                ok: false,
                message: format!(
                    "Gagal menerapkan DNS (kode keluar {:?}). Pastikan menyetujui prompt Administrator.",
                    status.code()
                ),
            },
            Err(e) => ActionResult {
                ok: false,
                message: format!("Gagal menjalankan PowerShell: {e}"),
            },
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = (primary, secondary, restore_dhcp);
        ActionResult {
            ok: false,
            message: "Pengaturan DNS otomatis saat ini hanya didukung di Windows.".to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mark_fastest_sorts_reachable_first() {
        let mut items = vec![
            DnsBenchmarkItem {
                name: "Unreachable".into(),
                primary: "1.2.3.4".into(),
                secondary: "".into(),
                description: "".into(),
                latency_ms: None,
                reachable: false,
                is_fastest: false,
            },
            DnsBenchmarkItem {
                name: "Slow".into(),
                primary: "8.8.8.8".into(),
                secondary: "".into(),
                description: "".into(),
                latency_ms: Some(40.0),
                reachable: true,
                is_fastest: false,
            },
            DnsBenchmarkItem {
                name: "Fast".into(),
                primary: "1.1.1.1".into(),
                secondary: "".into(),
                description: "".into(),
                latency_ms: Some(12.0),
                reachable: true,
                is_fastest: false,
            },
        ];

        mark_fastest_dns(&mut items);
        assert_eq!(items[0].name, "Fast");
        assert!(items[0].is_fastest);
        assert!(!items[1].is_fastest);
        assert!(!items[2].reachable);
    }
}
