use std::collections::HashMap;
use std::net::Ipv4Addr;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::model::{ArpAlert, LanDevice, SecurityReport, SecurityStatus};

/// Membaca tabel ARP sistem dan (opsional) melakukan sweep `/24` ringan
/// dengan Win32 `SendARP` (user-mode, tanpa hak Administrator).
pub fn scan_lan_devices(gateway_ip: Option<&str>, active_sweep: bool) -> Vec<LanDevice> {
    #[cfg(target_os = "windows")]
    {
        if active_sweep {
            if let Some(gw) = gateway_ip.and_then(|s| s.parse::<Ipv4Addr>().ok()) {
                sweep_subnet_sendarp(gw);
            }
        }
        return read_arp_table_windows(gateway_ip);
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = (gateway_ip, active_sweep);
        Vec::new()
    }
}

/// Menghasilkan laporan lengkap keamanan LAN + deteksi NetCut / ARP Spoofing.
pub fn build_security_report(
    devices: Vec<LanDevice>,
    gateway_ip: Option<String>,
    baseline_gateway_mac: Option<String>,
    is_mock: bool,
) -> SecurityReport {
    let gateway_mac = gateway_ip
        .as_deref()
        .and_then(|gw| devices.iter().find(|d| d.ip == gw).map(|d| d.mac.clone()));

    let mut alerts = Vec::new();
    let mut status = SecurityStatus::Aman;

    // 1. Deteksi perubahan MAC gateway dibanding baseline yang dipercaya
    if let (Some(base), Some(curr)) = (&baseline_gateway_mac, &gateway_mac) {
        if !base.eq_ignore_ascii_case(curr) {
            status = SecurityStatus::Bahaya;
            alerts.push(ArpAlert {
                severity: SecurityStatus::Bahaya,
                title: "MAC Gateway Berubah (Indikasi ARP Spoofing / NetCut)".to_string(),
                detail: format!(
                    "Router sebelumnya memiliki MAC {base}, tetapi sekarang terdeteksi {curr}. Bila kamu tidak mengganti router atau berpindah Wi-Fi, ada kemungkinan perangkat lain sedang melakukan ARP spoofing."
                ),
            });
        }
    }

    // 2. Deteksi MAC duplikat pada IP yang berbeda (pola klasik serangan ARP poisoning)
    let mut mac_to_ips: HashMap<String, Vec<String>> = HashMap::new();
    for dev in &devices {
        // Abaikan MAC broadcast/kosong
        if is_ignored_mac(&dev.mac) {
            continue;
        }
        mac_to_ips
            .entry(dev.mac.to_uppercase())
            .or_default()
            .push(dev.ip.clone());
    }

    for (mac, mut ips) in mac_to_ips {
        ips.sort();
        ips.dedup();
        if ips.len() >= 2 {
            let includes_gateway = gateway_ip
                .as_deref()
                .map(|gw| ips.iter().any(|ip| ip == gw))
                .unwrap_or(false);

            let sev = if includes_gateway {
                SecurityStatus::Bahaya
            } else {
                SecurityStatus::Peringatan
            };

            if sev == SecurityStatus::Bahaya {
                status = SecurityStatus::Bahaya;
            } else if status == SecurityStatus::Aman {
                status = SecurityStatus::Peringatan;
            }

            alerts.push(ArpAlert {
                severity: sev,
                title: if includes_gateway {
                    "MAC Router Dipakai Bersama IP Lain".to_string()
                } else {
                    "MAC Duplikat Terdeteksi di Jaringan".to_string()
                },
                detail: format!(
                    "Alamat MAC {mac} tercatat di beberapa IP berbeda: {}. Pola ini sering muncul saat terjadi ARP spoofing / NetCut (atau perangkat proxy/repeater).",
                    ips.join(", ")
                ),
            });
        }
    }

    let mut advice = Vec::new();
    match status {
        SecurityStatus::Aman => {
            advice.push(
                "Tabel ARP terlihat normal — tidak ditemukan indikasi perubahan MAC gateway atau duplikasi MAC mencurigakan."
                    .to_string(),
            );
            advice.push(
                "Jika baru pindah jaringan Wi-Fi, gunakan tombol \"Reset Baseline\" agar MAC router yang baru disimpan sebagai acuan."
                    .to_string(),
            );
        }
        SecurityStatus::Peringatan => {
            advice.push(
                "Ditemukan MAC yang sama pada lebih dari satu IP. Ini bisa disebabkan oleh Wi-Fi repeater/VM atau percobaan spoofing ringan."
                    .to_string(),
            );
        }
        SecurityStatus::Bahaya => {
            advice.push(
                "Segera hentikan transaksi sensitif di jaringan ini sampai penyebab perubahan/duplikasi MAC terverifikasi."
                    .to_string(),
            );
            advice.push(
                "Gunakan HTTPS/VPN bila terpaksa tetap terhubung, atau laporkan ke pemilik/admin Wi-Fi."
                    .to_string(),
            );
        }
    }

    let scanned_at_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);

    SecurityReport {
        scanned_at_ms,
        status,
        gateway_ip,
        gateway_mac,
        baseline_gateway_mac,
        devices,
        alerts,
        advice,
        is_mock,
    }
}

/// Data simulasi perangkat LAN untuk Mock Mode.
pub fn mock_security_devices() -> Vec<LanDevice> {
    vec![
        LanDevice {
            ip: "192.168.0.1".to_string(),
            mac: "98:25:4A:CA:81:BE".to_string(),
            vendor: lookup_vendor("98:25:4A:CA:81:BE"),
            is_gateway: true,
            entry_type: "dynamic".to_string(),
        },
        LanDevice {
            ip: "192.168.0.102".to_string(),
            mac: "9C:2F:9D:6F:B2:B3".to_string(),
            vendor: "MediaTek / Laptop".to_string(),
            is_gateway: false,
            entry_type: "dynamic".to_string(),
        },
        LanDevice {
            ip: "192.168.0.105".to_string(),
            mac: "F0:99:BF:21:44:10".to_string(),
            vendor: lookup_vendor("F0:99:BF:21:44:10"),
            is_gateway: false,
            entry_type: "dynamic".to_string(),
        },
        LanDevice {
            ip: "192.168.0.111".to_string(),
            mac: "64:09:80:AA:12:34".to_string(),
            vendor: lookup_vendor("64:09:80:AA:12:34"),
            is_gateway: false,
            entry_type: "dynamic".to_string(),
        },
        LanDevice {
            ip: "192.168.0.120".to_string(),
            mac: "B4:E6:2D:77:88:99".to_string(),
            vendor: lookup_vendor("B4:E6:2D:77:88:99"),
            is_gateway: false,
            entry_type: "dynamic".to_string(),
        },
    ]
}

fn is_ignored_mac(mac: &str) -> bool {
    let up = mac.to_uppercase();
    up == "FF:FF:FF:FF:FF:FF"
        || up == "00:00:00:00:00:00"
        || up.starts_with("01:00:5E") // IPv4 multicast
        || up.starts_with("33:33:") // IPv6 multicast
}

/// Lookup ringan OUI (3 byte awal MAC) untuk mengenali vendor populer.
pub fn lookup_vendor(mac: &str) -> String {
    let clean: String = mac
        .chars()
        .filter(|c| c.is_ascii_hexdigit())
        .collect::<String>()
        .to_uppercase();
    if clean.len() < 6 {
        return "Tidak Diketahui".to_string();
    }
    let oui = &clean[..6];

    let vendor = match oui {
        // TP-Link
        "98254A" | "50C7BF" | "C025E9" | "D80D17" | "E894F6" | "F4F26D" | "14CC20" => "TP-Link",
        // Apple
        "F099BF" | "A483E7" | "3C0630" | "DC2B2A" | "F01898" | "BC52B7" | "001CB3" => "Apple",
        // Xiaomi / Redmi / Poco
        "640980" | "7811DC" | "F8A45F" | "286C07" | "34CE00" | "50642B" | "9C99A0" => "Xiaomi",
        // Samsung
        "BC72B1" | "C4576E" | "E458B8" | "F409D8" | "30C7AE" | "5001BB" | "8C71F8" => "Samsung",
        // Huawei / Honor
        "00E0FC" | "286ED4" | "4846FB" | "70723C" | "88E3AB" | "C8D15E" | "E0247F" => "Huawei",
        // Espressif (IoT / ESP32 / ESP8266)
        "B4E62D" | "240AC4" | "30AEA4" | "A4CF12" | "CC50E3" | "ECFABC" => "Espressif (IoT)",
        // Intel
        "001B77" | "3413E8" | "4851B7" | "8086F2" | "A434D9" | "E8B1FC" | "F81654" => "Intel",
        // Realtek
        "00E04C" | "525400" | "74DA38" | "E84E06" => "Realtek",
        // MediaTek
        "9C2F9D" | "000CE7" | "7C49EB" => "MediaTek",
        // Asus
        "04D4C4" | "10BF48" | "2C56DC" | "AC220B" | "B06EBF" => "ASUS",
        // Tenda / D-Link / MikroTik / Ubiquiti
        "C83A35" | "0495E6" => "Tenda",
        "1C7EE5" | "28107B" | "C0A0BB" => "D-Link",
        "4C5E0C" | "6C3B6B" | "B869F4" | "CC2DE0" => "MikroTik",
        "0418D6" | "24A43C" | "788A20" | "F09FC2" => "Ubiquiti",
        // OPPO / Vivo / Realme
        "A45046" | "E899C4" | "44746C" => "OPPO / Realme",
        "58C5CB" | "B0F1EC" | "D0B128" => "vivo",
        // Google
        "546009" | "F4F5D8" | "A47733" => "Google",
        _ => "Perangkat Jaringan",
    };

    vendor.to_string()
}

#[cfg(target_os = "windows")]
fn read_arp_table_windows(gateway_ip: Option<&str>) -> Vec<LanDevice> {
    use windows::Win32::Foundation::ERROR_INSUFFICIENT_BUFFER;
    use windows::Win32::NetworkManagement::IpHelper::{GetIpNetTable, MIB_IPNETTABLE};

    let mut size = 0u32;
    let first = unsafe { GetIpNetTable(None, &mut size, true) };
    if first != ERROR_INSUFFICIENT_BUFFER.0 || size == 0 {
        return Vec::new();
    }

    let mut buf = vec![0u8; size as usize];
    let table_ptr = buf.as_mut_ptr() as *mut MIB_IPNETTABLE;
    let status = unsafe { GetIpNetTable(Some(table_ptr), &mut size, true) };
    if status != 0 {
        return Vec::new();
    }

    let table = unsafe { &*table_ptr };
    let count = table.dwNumEntries as usize;
    let rows = unsafe { std::slice::from_raw_parts(table.table.as_ptr(), count) };

    let mut devices = Vec::new();
    for row in rows {
        // dwType: 3 = dynamic, 4 = static, 2 = invalid
        let dw_type = unsafe { row.Anonymous.dwType };
        if dw_type == 2 {
            continue;
        }
        let mac_len = (row.dwPhysAddrLen as usize).min(row.bPhysAddr.len());
        if mac_len < 6 {
            continue;
        }
        let ip_addr = Ipv4Addr::from(row.dwAddr.to_ne_bytes());
        if ip_addr.is_multicast() || ip_addr.is_broadcast() || ip_addr.is_unspecified() {
            continue;
        }
        let mac = format!(
            "{:02X}:{:02X}:{:02X}:{:02X}:{:02X}:{:02X}",
            row.bPhysAddr[0],
            row.bPhysAddr[1],
            row.bPhysAddr[2],
            row.bPhysAddr[3],
            row.bPhysAddr[4],
            row.bPhysAddr[5]
        );
        if is_ignored_mac(&mac) {
            continue;
        }
        let ip = ip_addr.to_string();
        let is_gateway = gateway_ip.map(|gw| gw == ip).unwrap_or(false);
        let entry_type = match dw_type {
            3 => "dynamic",
            4 => "static",
            _ => "other",
        }
        .to_string();

        devices.push(LanDevice {
            vendor: lookup_vendor(&mac),
            ip,
            mac,
            is_gateway,
            entry_type,
        });
    }

    devices.sort_by(|a, b| {
        let ao = a
            .ip
            .parse::<Ipv4Addr>()
            .map(|ip| ip.octets())
            .unwrap_or([255; 4]);
        let bo = b
            .ip
            .parse::<Ipv4Addr>()
            .map(|ip| ip.octets())
            .unwrap_or([255; 4]);
        ao.cmp(&bo)
    });

    devices
}

/// Melakukan sweep paralel ringan pada subnet `/24` gateway memakai Win32 `SendARP`
/// agar tabel ARP OS terisi perangkat yang sedang aktif di Wi-Fi.
#[cfg(target_os = "windows")]
fn sweep_subnet_sendarp(gateway: Ipv4Addr) {
    use std::sync::Arc;
    use std::thread;
    use windows::Win32::NetworkManagement::IpHelper::SendARP;

    let octets = gateway.octets();
    let targets: Arc<Vec<u32>> = Arc::new(
        (1u8..=254u8)
            .map(|last| u32::from_ne_bytes([octets[0], octets[1], octets[2], last]))
            .collect(),
    );

    let worker_count = 32usize;
    let chunk_size = targets.len().div_ceil(worker_count);
    let mut handles = Vec::with_capacity(worker_count);

    for chunk_idx in 0..worker_count {
        let start = chunk_idx * chunk_size;
        if start >= targets.len() {
            break;
        }
        let end = (start + chunk_size).min(targets.len());
        let list = Arc::clone(&targets);

        handles.push(thread::spawn(move || {
            for &dest_ip in &list[start..end] {
                let mut mac = [0u32; 2];
                let mut mac_len = 6u32;
                let _ = unsafe { SendARP(dest_ip, 0, mac.as_mut_ptr() as *mut _, &mut mac_len) };
            }
        }));
    }

    for h in handles {
        let _ = h.join();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dev(ip: &str, mac: &str, is_gateway: bool) -> LanDevice {
        LanDevice {
            ip: ip.to_string(),
            mac: mac.to_string(),
            vendor: lookup_vendor(mac),
            is_gateway,
            entry_type: "dynamic".to_string(),
        }
    }

    #[test]
    fn clean_network_reports_aman() {
        let devices = vec![
            dev("192.168.0.1", "98:25:4A:CA:81:BE", true),
            dev("192.168.0.10", "F0:99:BF:21:44:10", false),
        ];
        let report = build_security_report(
            devices,
            Some("192.168.0.1".to_string()),
            Some("98:25:4A:CA:81:BE".to_string()),
            false,
        );
        assert_eq!(report.status, SecurityStatus::Aman);
        assert!(report.alerts.is_empty());
    }

    #[test]
    fn detects_gateway_mac_change_as_bahaya() {
        let devices = vec![
            dev("192.168.0.1", "AA:BB:CC:DD:EE:FF", true),
            dev("192.168.0.10", "F0:99:BF:21:44:10", false),
        ];
        let report = build_security_report(
            devices,
            Some("192.168.0.1".to_string()),
            Some("98:25:4A:CA:81:BE".to_string()),
            false,
        );
        assert_eq!(report.status, SecurityStatus::Bahaya);
        assert_eq!(report.alerts.len(), 1);
    }

    #[test]
    fn detects_duplicate_mac_with_gateway_as_bahaya() {
        let devices = vec![
            dev("192.168.0.1", "AA:BB:CC:11:22:33", true),
            dev("192.168.0.55", "AA:BB:CC:11:22:33", false),
        ];
        let report = build_security_report(
            devices,
            Some("192.168.0.1".to_string()),
            Some("AA:BB:CC:11:22:33".to_string()),
            false,
        );
        assert_eq!(report.status, SecurityStatus::Bahaya);
        assert!(!report.alerts.is_empty());
    }
}
