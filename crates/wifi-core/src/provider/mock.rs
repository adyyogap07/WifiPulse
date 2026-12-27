use std::sync::atomic::{AtomicU64, Ordering};

use crate::model::{
    rssi_to_quality, ProviderMode, WifiBand, WifiConnection, WifiError, WifiNetwork,
};
use crate::provider::WifiProvider;

/// Provider simulasi untuk pengujian UI & unit test tanpa adapter Wi-Fi aktif.
pub struct MockWifiProvider {
    tick: AtomicU64,
}

impl MockWifiProvider {
    pub fn new() -> Self {
        Self {
            tick: AtomicU64::new(0),
        }
    }
}

impl Default for MockWifiProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl WifiProvider for MockWifiProvider {
    fn mode(&self) -> ProviderMode {
        ProviderMode::Mock
    }

    fn get_active_connection(&self) -> Result<WifiConnection, WifiError> {
        let t = self.tick.fetch_add(1, Ordering::Relaxed) as f64;
        let wave = (t * 0.45).sin() * 4.5 + (t * 0.13).cos() * 2.0;
        let rssi = (-54.0 + wave).round().clamp(-90.0, -32.0) as i32;
        let quality = rssi_to_quality(rssi);
        let rate_factor = (quality as f64 / 100.0).max(0.25);

        Ok(WifiConnection {
            interface_name: "Wi-Fi (Simulasi)".to_string(),
            ssid: "Studio_5G_Demo".to_string(),
            bssid: "98:25:4A:CA:81:BE".to_string(),
            rssi_dbm: rssi,
            signal_quality_pct: quality,
            channel: 157,
            freq_mhz: 5785,
            band: WifiBand::Band5GHz,
            rx_rate_mbps: (866.7 * rate_factor).round(),
            tx_rate_mbps: (780.0 * rate_factor).round(),
            phy_type: "802.11ac (Wi-Fi 5)".to_string(),
            is_mock: true,
        })
    }

    fn scan_networks(&self, _trigger_rescan: bool) -> Result<Vec<WifiNetwork>, WifiError> {
        let networks = vec![
            WifiNetwork {
                ssid: "Studio_5G_Demo".to_string(),
                bssid: "98:25:4A:CA:81:BE".to_string(),
                rssi_dbm: -53,
                signal_quality_pct: rssi_to_quality(-53),
                channel: 157,
                freq_mhz: 5785,
                band: WifiBand::Band5GHz,
                phy_type: "802.11ac".to_string(),
                is_connected: true,
            },
            WifiNetwork {
                ssid: "Studio_2G_Demo".to_string(),
                bssid: "98:25:4A:CA:81:BD".to_string(),
                rssi_dbm: -49,
                signal_quality_pct: rssi_to_quality(-49),
                channel: 6,
                freq_mhz: 2437,
                band: WifiBand::Band2_4GHz,
                phy_type: "802.11n".to_string(),
                is_connected: false,
            },
            WifiNetwork {
                ssid: "Kost_Lantai1".to_string(),
                bssid: "A0:B1:C2:11:22:01".to_string(),
                rssi_dbm: -64,
                signal_quality_pct: rssi_to_quality(-64),
                channel: 1,
                freq_mhz: 2412,
                band: WifiBand::Band2_4GHz,
                phy_type: "802.11n".to_string(),
                is_connected: false,
            },
            WifiNetwork {
                ssid: "Tetangga_A".to_string(),
                bssid: "A0:B1:C2:11:22:02".to_string(),
                rssi_dbm: -68,
                signal_quality_pct: rssi_to_quality(-68),
                channel: 6,
                freq_mhz: 2437,
                band: WifiBand::Band2_4GHz,
                phy_type: "802.11ax".to_string(),
                is_connected: false,
            },
            WifiNetwork {
                ssid: "Tetangga_B".to_string(),
                bssid: "A0:B1:C2:11:22:03".to_string(),
                rssi_dbm: -71,
                signal_quality_pct: rssi_to_quality(-71),
                channel: 5,
                freq_mhz: 2432,
                band: WifiBand::Band2_4GHz,
                phy_type: "802.11n".to_string(),
                is_connected: false,
            },
            WifiNetwork {
                ssid: "Warkop_Sebelah".to_string(),
                bssid: "A0:B1:C2:11:22:04".to_string(),
                rssi_dbm: -74,
                signal_quality_pct: rssi_to_quality(-74),
                channel: 7,
                freq_mhz: 2442,
                band: WifiBand::Band2_4GHz,
                phy_type: "802.11n".to_string(),
                is_connected: false,
            },
            WifiNetwork {
                ssid: "Home_Fiber_5G".to_string(),
                bssid: "C4:E9:84:33:44:11".to_string(),
                rssi_dbm: -70,
                signal_quality_pct: rssi_to_quality(-70),
                channel: 149,
                freq_mhz: 5745,
                band: WifiBand::Band5GHz,
                phy_type: "802.11ac".to_string(),
                is_connected: false,
            },
            WifiNetwork {
                ssid: "Kos_VIP_2G".to_string(),
                bssid: "D8:0D:17:55:66:09".to_string(),
                rssi_dbm: -79,
                signal_quality_pct: rssi_to_quality(-79),
                channel: 11,
                freq_mhz: 2462,
                band: WifiBand::Band2_4GHz,
                phy_type: "802.11n".to_string(),
                is_connected: false,
            },
        ];

        Ok(networks)
    }
}
