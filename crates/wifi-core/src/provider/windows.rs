use std::ffi::c_void;
use std::ptr;
use std::thread;
use std::time::Duration;

use windows::Win32::Foundation::{ERROR_ACCESS_DENIED, ERROR_SUCCESS, HANDLE};
use windows::Win32::NetworkManagement::WiFi::{
    dot11_BSS_type_any, dot11_phy_type_dmg, dot11_phy_type_erp, dot11_phy_type_he,
    dot11_phy_type_ht, dot11_phy_type_ofdm, dot11_phy_type_vht, wlan_interface_state_connected,
    wlan_intf_opcode_channel_number, wlan_intf_opcode_current_connection, wlan_intf_opcode_rssi,
    WlanCloseHandle, WlanEnumInterfaces, WlanFreeMemory, WlanGetNetworkBssList, WlanOpenHandle,
    WlanQueryInterface, WlanScan, DOT11_PHY_TYPE, WLAN_BSS_LIST, WLAN_CONNECTION_ATTRIBUTES,
    WLAN_INTERFACE_INFO_LIST,
};

use crate::model::{
    freq_to_channel, rssi_to_quality, ProviderMode, WifiBand, WifiConnection, WifiError,
    WifiNetwork,
};
use crate::provider::WifiProvider;

struct WlanHandle(HANDLE);

impl Drop for WlanHandle {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            unsafe {
                let _ = WlanCloseHandle(self.0, None);
            }
        }
    }
}

struct WlanMemory(*mut c_void);

impl Drop for WlanMemory {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                WlanFreeMemory(self.0);
            }
        }
    }
}

pub struct WindowsWifiProvider;

impl WindowsWifiProvider {
    pub fn new() -> Self {
        Self
    }

    fn open_handle() -> Result<WlanHandle, WifiError> {
        let mut negotiated_version = 0u32;
        let mut handle = HANDLE::default();
        let status = unsafe { WlanOpenHandle(2, None, &mut negotiated_version, &mut handle) };
        if status != ERROR_SUCCESS.0 {
            return Err(map_win32_error(status, "WlanOpenHandle"));
        }
        Ok(WlanHandle(handle))
    }

    fn first_interface_info(
        handle: &WlanHandle,
    ) -> Result<(windows::core::GUID, String, bool), WifiError> {
        let mut list_ptr: *mut WLAN_INTERFACE_INFO_LIST = ptr::null_mut();
        let status = unsafe { WlanEnumInterfaces(handle.0, None, &mut list_ptr) };
        if status != ERROR_SUCCESS.0 {
            return Err(map_win32_error(status, "WlanEnumInterfaces"));
        }
        let _guard = WlanMemory(list_ptr.cast());
        if list_ptr.is_null() {
            return Err(WifiError::NoAdapter);
        }

        let list = unsafe { &*list_ptr };
        if list.dwNumberOfItems == 0 {
            return Err(WifiError::NoAdapter);
        }

        let first = unsafe { &*list.InterfaceInfo.as_ptr() };
        let desc = utf16_array_to_string(&first.strInterfaceDescription);
        let connected = first.isState == wlan_interface_state_connected;
        Ok((first.InterfaceGuid, desc, connected))
    }
}

impl Default for WindowsWifiProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl WifiProvider for WindowsWifiProvider {
    fn mode(&self) -> ProviderMode {
        ProviderMode::Native
    }

    fn get_active_connection(&self) -> Result<WifiConnection, WifiError> {
        let handle = Self::open_handle()?;
        let (guid, interface_name, connected) = Self::first_interface_info(&handle)?;
        if !connected {
            return Err(WifiError::NotConnected);
        }

        // Query current connection attributes
        let mut data_size = 0u32;
        let mut data_ptr: *mut c_void = ptr::null_mut();
        let status = unsafe {
            WlanQueryInterface(
                handle.0,
                &guid,
                wlan_intf_opcode_current_connection,
                None,
                &mut data_size,
                &mut data_ptr,
                None,
            )
        };
        if status != ERROR_SUCCESS.0 || data_ptr.is_null() {
            return Err(map_win32_error(status, "WlanQueryInterface(current_connection)"));
        }
        let _conn_guard = WlanMemory(data_ptr);
        let attrs = unsafe { &*(data_ptr as *const WLAN_CONNECTION_ATTRIBUTES) };
        let assoc = &attrs.wlanAssociationAttributes;

        let ssid = ssid_to_string(&assoc.dot11Ssid.ucSSID, assoc.dot11Ssid.uSSIDLength);
        let bssid = mac_to_string(&assoc.dot11Bssid);
        let signal_quality_pct = assoc.wlanSignalQuality;
        let rx_rate_mbps = assoc.ulRxRate as f64 / 1000.0;
        let tx_rate_mbps = assoc.ulTxRate as f64 / 1000.0;
        let phy_type = phy_type_label(assoc.dot11PhyType).to_string();

        // Query exact RSSI (dBm)
        let rssi_dbm = query_u32_or_i32::<i32>(&handle, &guid, wlan_intf_opcode_rssi)
            .unwrap_or_else(|| ((signal_quality_pct as i32) / 2) - 100);

        // Query channel number
        let mut channel =
            query_u32_or_i32::<u32>(&handle, &guid, wlan_intf_opcode_channel_number).unwrap_or(0);

        // Query BSS list silently (if permitted) to get exact center frequency MHz
        let mut freq_mhz = 0u32;
        if let Ok(list) = get_bss_list(&handle, &guid, &bssid) {
            if let Some(entry) = list.iter().find(|n| n.is_connected) {
                freq_mhz = entry.freq_mhz;
                if channel == 0 {
                    channel = entry.channel;
                }
            }
        }

        if freq_mhz == 0 {
            freq_mhz = channel_to_approx_freq_mhz(channel);
        }

        let band = WifiBand::from_freq_mhz(freq_mhz);

        Ok(WifiConnection {
            interface_name,
            ssid,
            bssid,
            rssi_dbm,
            signal_quality_pct,
            channel,
            freq_mhz,
            band,
            rx_rate_mbps,
            tx_rate_mbps,
            phy_type,
            is_mock: false,
        })
    }

    fn scan_networks(&self, trigger_rescan: bool) -> Result<Vec<WifiNetwork>, WifiError> {
        let handle = Self::open_handle()?;
        let (guid, _name, connected) = Self::first_interface_info(&handle)?;

        if trigger_rescan {
            let status = unsafe { WlanScan(handle.0, &guid, None, None, None) };
            if status == ERROR_ACCESS_DENIED.0 {
                return Err(WifiError::AccessDenied);
            }
            if status == ERROR_SUCCESS.0 {
                // Beri waktu singkat agar driver mengumpulkan beacon sekitar
                thread::sleep(Duration::from_millis(800));
            }
        }

        let connected_bssid = if connected {
            query_connected_bssid(&handle, &guid).unwrap_or_default()
        } else {
            String::new()
        };

        let mut networks = get_bss_list(&handle, &guid, &connected_bssid)?;
        networks.sort_by(|a, b| b.rssi_dbm.cmp(&a.rssi_dbm));
        Ok(networks)
    }
}

fn query_connected_bssid(handle: &WlanHandle, guid: &windows::core::GUID) -> Option<String> {
    let mut data_size = 0u32;
    let mut data_ptr: *mut c_void = ptr::null_mut();
    let status = unsafe {
        WlanQueryInterface(
            handle.0,
            guid,
            wlan_intf_opcode_current_connection,
            None,
            &mut data_size,
            &mut data_ptr,
            None,
        )
    };
    if status != ERROR_SUCCESS.0 || data_ptr.is_null() {
        return None;
    }
    let _guard = WlanMemory(data_ptr);
    let attrs = unsafe { &*(data_ptr as *const WLAN_CONNECTION_ATTRIBUTES) };
    Some(mac_to_string(&attrs.wlanAssociationAttributes.dot11Bssid))
}

fn query_u32_or_i32<T: Copy>(
    handle: &WlanHandle,
    guid: &windows::core::GUID,
    opcode: windows::Win32::NetworkManagement::WiFi::WLAN_INTF_OPCODE,
) -> Option<T> {
    let mut data_size = 0u32;
    let mut data_ptr: *mut c_void = ptr::null_mut();
    let status = unsafe {
        WlanQueryInterface(
            handle.0,
            guid,
            opcode,
            None,
            &mut data_size,
            &mut data_ptr,
            None,
        )
    };
    if status != ERROR_SUCCESS.0 || data_ptr.is_null() {
        return None;
    }
    let _guard = WlanMemory(data_ptr);
    if (data_size as usize) < std::mem::size_of::<T>() {
        return None;
    }
    Some(unsafe { *(data_ptr as *const T) })
}

fn get_bss_list(
    handle: &WlanHandle,
    guid: &windows::core::GUID,
    connected_bssid: &str,
) -> Result<Vec<WifiNetwork>, WifiError> {
    let mut bss_list_ptr: *mut WLAN_BSS_LIST = ptr::null_mut();
    let status = unsafe {
        WlanGetNetworkBssList(
            handle.0,
            guid,
            None,
            dot11_BSS_type_any,
            false,
            None,
            &mut bss_list_ptr,
        )
    };
    if status != ERROR_SUCCESS.0 {
        return Err(map_win32_error(status, "WlanGetNetworkBssList"));
    }
    let _guard = WlanMemory(bss_list_ptr.cast());
    if bss_list_ptr.is_null() {
        return Ok(Vec::new());
    }

    let list = unsafe { &*bss_list_ptr };
    let count = list.dwNumberOfItems as usize;
    let entries = unsafe { std::slice::from_raw_parts(list.wlanBssEntries.as_ptr(), count) };

    let mut result = Vec::with_capacity(count);
    for entry in entries {
        let raw_ssid = ssid_to_string(&entry.dot11Ssid.ucSSID, entry.dot11Ssid.uSSIDLength);
        let ssid = if raw_ssid.trim().is_empty() {
            "(Hidden Network)".to_string()
        } else {
            raw_ssid
        };
        let bssid = mac_to_string(&entry.dot11Bssid);
        let rssi_dbm = entry.lRssi;
        let signal_quality_pct = if entry.uLinkQuality > 0 {
            entry.uLinkQuality.min(100)
        } else {
            rssi_to_quality(rssi_dbm)
        };
        let freq_mhz = entry.ulChCenterFrequency / 1000;
        let channel = freq_to_channel(freq_mhz);
        let band = WifiBand::from_freq_mhz(freq_mhz);
        let phy_type = phy_type_label(entry.dot11BssPhyType).to_string();
        let is_connected = !connected_bssid.is_empty() && bssid.eq_ignore_ascii_case(connected_bssid);

        result.push(WifiNetwork {
            ssid,
            bssid,
            rssi_dbm,
            signal_quality_pct,
            channel,
            freq_mhz,
            band,
            phy_type,
            is_connected,
        });
    }

    Ok(result)
}

fn ssid_to_string(bytes: &[u8; 32], len: u32) -> String {
    let clamped = (len as usize).min(bytes.len());
    String::from_utf8_lossy(&bytes[..clamped]).to_string()
}

fn mac_to_string(mac: &[u8; 6]) -> String {
    format!(
        "{:02X}:{:02X}:{:02X}:{:02X}:{:02X}:{:02X}",
        mac[0], mac[1], mac[2], mac[3], mac[4], mac[5]
    )
}

fn utf16_array_to_string(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

fn phy_type_label(phy: DOT11_PHY_TYPE) -> &'static str {
    if phy == dot11_phy_type_he {
        "802.11ax (Wi-Fi 6)"
    } else if phy == dot11_phy_type_vht {
        "802.11ac (Wi-Fi 5)"
    } else if phy == dot11_phy_type_ht {
        "802.11n (Wi-Fi 4)"
    } else if phy == dot11_phy_type_ofdm {
        "802.11a"
    } else if phy == dot11_phy_type_erp {
        "802.11g"
    } else if phy == dot11_phy_type_dmg {
        "802.11ad"
    } else {
        "802.11"
    }
}

fn channel_to_approx_freq_mhz(channel: u32) -> u32 {
    match channel {
        1..=13 => 2407 + channel * 5,
        14 => 2484,
        36..=177 => 5000 + channel * 5,
        _ => 0,
    }
}

fn map_win32_error(code: u32, ctx: &str) -> WifiError {
    if code == ERROR_ACCESS_DENIED.0 {
        WifiError::AccessDenied
    } else {
        WifiError::SystemError(format!("{ctx} mengembalikan kode error Win32 {code}"))
    }
}
