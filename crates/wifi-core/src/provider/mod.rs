use crate::model::{ProviderMode, WifiConnection, WifiError, WifiNetwork};

pub mod mock;
#[cfg(target_os = "windows")]
pub mod windows;

/// Abstraksi sumber data Wi-Fi agar core logic bisa dipakai ulang
/// di Windows, macOS, Linux, maupun Android/iOS di masa depan.
pub trait WifiProvider: Send + Sync {
    fn mode(&self) -> ProviderMode;
    fn get_active_connection(&self) -> Result<WifiConnection, WifiError>;
    fn scan_networks(&self, trigger_rescan: bool) -> Result<Vec<WifiNetwork>, WifiError>;
}

/// Membuat provider Wi-Fi sesuai platform saat ini.
pub fn create_provider(mode: ProviderMode) -> Box<dyn WifiProvider> {
    match mode {
        ProviderMode::Mock => Box::new(mock::MockWifiProvider::new()),
        ProviderMode::Native => {
            #[cfg(target_os = "windows")]
            {
                Box::new(windows::WindowsWifiProvider::new())
            }
            #[cfg(not(target_os = "windows"))]
            {
                Box::new(mock::MockWifiProvider::new())
            }
        }
    }
}
