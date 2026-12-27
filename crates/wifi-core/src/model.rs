use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum WifiError {
    #[error("Tidak ada adapter Wi-Fi yang aktif ditemukan.")]
    NoAdapter,
    #[error("Wi-Fi sedang tidak terhubung ke jaringan mana pun.")]
    NotConnected,
    #[error("Akses scan Wi-Fi ditolak OS. Di Windows 11, aktifkan Location Services di Settings → Privacy & security → Location.")]
    AccessDenied,
    #[error("Gagal memanggil API Wi-Fi sistem: {0}")]
    SystemError(String),
    #[error("Platform ini belum didukung oleh backend native. Gunakan mode simulasi.")]
    UnsupportedPlatform,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WifiBand {
    #[serde(rename = "2.4ghz")]
    Band2_4GHz,
    #[serde(rename = "5ghz")]
    Band5GHz,
    #[serde(rename = "6ghz")]
    Band6GHz,
    #[serde(rename = "unknown")]
    Unknown,
}

impl WifiBand {
    pub fn from_freq_mhz(freq_mhz: u32) -> Self {
        match freq_mhz {
            2400..=2500 => WifiBand::Band2_4GHz,
            4900..=5924 => WifiBand::Band5GHz,
            5925..=7125 => WifiBand::Band6GHz,
            _ => WifiBand::Unknown,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            WifiBand::Band2_4GHz => "2.4 GHz",
            WifiBand::Band5GHz => "5 GHz",
            WifiBand::Band6GHz => "6 GHz",
            WifiBand::Unknown => "Unknown",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderMode {
    Native,
    Mock,
}

/// Informasi koneksi Wi-Fi aktif saat ini.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WifiConnection {
    pub interface_name: String,
    pub ssid: String,
    pub bssid: String,
    pub rssi_dbm: i32,
    pub signal_quality_pct: u32,
    pub channel: u32,
    pub freq_mhz: u32,
    pub band: WifiBand,
    pub rx_rate_mbps: f64,
    pub tx_rate_mbps: f64,
    pub phy_type: String,
    pub is_mock: bool,
}

/// Jaringan Wi-Fi (BSS/AP) hasil pemindaian sekitar.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WifiNetwork {
    pub ssid: String,
    pub bssid: String,
    pub rssi_dbm: i32,
    pub signal_quality_pct: u32,
    pub channel: u32,
    pub freq_mhz: u32,
    pub band: WifiBand,
    pub phy_type: String,
    pub is_connected: bool,
}

/// Hasil pengukuran latensi, jitter, dan packet loss.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PingStats {
    pub target: String,
    pub avg_ms: Option<f64>,
    pub min_ms: Option<f64>,
    pub max_ms: Option<f64>,
    pub jitter_ms: Option<f64>,
    pub packet_loss_pct: f64,
    pub sent: u32,
    pub received: u32,
}

/// Satu titik sampel real-time untuk grafik Monitor Sinyal.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SignalSample {
    pub timestamp_ms: u64,
    pub connection: WifiConnection,
    pub gateway_ping: Option<PingStats>,
    pub internet_ping: Option<PingStats>,
}

/// Evaluasi kepadatan dan interferensi pada satu channel.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChannelScore {
    pub channel: u32,
    pub band: WifiBand,
    pub ap_count: usize,
    pub overlapping_count: usize,
    pub interference_score: f64, // 0.0 (sepi) - 100.0 (sangat padat)
    pub strongest_rssi_dbm: Option<i32>,
    pub is_recommended_standard: bool, // 1, 6, 11 di 2.4 GHz
    pub rating: String, // "Sangat Baik" | "Baik" | "Cukup" | "Padat"
}

/// Ringkasan analisis untuk satu band frekuensi.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BandAnalysis {
    pub band: WifiBand,
    pub total_aps: usize,
    pub current_channel: Option<u32>,
    pub best_channel: Option<u32>,
    pub current_interference: Option<f64>,
    pub best_interference: Option<f64>,
    pub channels: Vec<ChannelScore>,
    pub recommendation: String,
}

/// Laporan lengkap hasil scan channel.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChannelReport {
    pub scanned_at_ms: u64,
    pub networks: Vec<WifiNetwork>,
    #[serde(rename = "band24")]
    pub band_2_4: BandAnalysis,
    #[serde(rename = "band5")]
    pub band_5: BandAnalysis,
    pub overall_advice: Vec<String>,
    pub warning: Option<String>,
}

/// Hasil pengukuran di satu lokasi ("Walk & Measure").
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpotMeasurement {
    pub id: String,
    pub label: String,
    pub measured_at_ms: u64,
    pub duration_secs: u32,
    pub sample_count: usize,
    pub avg_rssi_dbm: f64,
    pub min_rssi_dbm: i32,
    pub max_rssi_dbm: i32,
    pub rssi_stddev: f64,
    pub avg_quality_pct: f64,
    pub avg_ping_ms: Option<f64>,
    pub packet_loss_pct: f64,
    pub band: WifiBand,
    pub channel: u32,
    pub score: u32,       // 0..=100
    pub grade: String,    // "Sangat Kuat" | "Baik" | "Cukup" | "Lemah"
    pub notes: Vec<String>,
}

/// Ringkasan perbandingan antar lokasi yang tersimpan.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpotComparison {
    pub best_spot_id: Option<String>,
    pub spots: Vec<SpotMeasurement>,
    pub advice: Vec<String>,
}

/// Status keamanan jaringan lokal terhadap ARP spoofing / NetCut.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SecurityStatus {
    Aman,
    Peringatan,
    Bahaya,
}

/// Satu perangkat yang terdeteksi di jaringan lokal (LAN/Wi-Fi).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LanDevice {
    pub ip: String,
    pub mac: String,
    pub vendor: String,
    pub is_gateway: bool,
    pub entry_type: String, // "dynamic" | "static" | "other"
}

/// Peringatan anomali ARP (indikasi NetCut / ARP spoofing).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArpAlert {
    pub severity: SecurityStatus,
    pub title: String,
    pub detail: String,
}

/// Laporan pemindaian perangkat LAN & deteksi ARP spoofing.
/// Laporan pemindaian perangkat LAN & deteksi ARP spoofing.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SecurityReport {
    pub scanned_at_ms: u64,
    pub status: SecurityStatus,
    pub gateway_ip: Option<String>,
    pub gateway_mac: Option<String>,
    pub baseline_gateway_mac: Option<String>,
    pub devices: Vec<LanDevice>,
    pub alerts: Vec<ArpAlert>,
    pub advice: Vec<String>,
    pub is_mock: bool,
}

/// Hasil benchmark satu server DNS.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DnsBenchmarkItem {
    pub name: String,
    pub primary: String,
    pub secondary: String,
    pub description: String,
    pub latency_ms: Option<f64>,
    pub reachable: bool,
    pub is_fastest: bool,
}

/// Hasil aksi optimasi jaringan (ganti DNS, restore DHCP, flush DNS).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionResult {
    pub ok: bool,
    pub message: String,
}

/// Pengaturan proteksi otomatis (background ARP monitor).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AutoProtectSettings {
    pub enabled: bool,
    pub interval_secs: u64,
}

/// Konversi perkiraan RSSI (dBm) ke kualitas sinyal (%) bila OS tidak menyediakan.
pub fn rssi_to_quality(rssi_dbm: i32) -> u32 {
    if rssi_dbm <= -100 {
        0
    } else if rssi_dbm >= -50 {
        100
    } else {
        (2 * (rssi_dbm + 100)) as u32
    }
}

/// Konversi frekuensi pusat MHz ke nomor channel Wi-Fi.
pub fn freq_to_channel(freq_mhz: u32) -> u32 {
    match freq_mhz {
        2412..=2472 => (freq_mhz - 2407) / 5,
        2484 => 14,
        5180..=5885 => (freq_mhz - 5000) / 5,
        5955..=7115 => (freq_mhz - 5950) / 5,
        _ => 0,
    }
}
