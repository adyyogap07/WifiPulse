use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use tauri::{AppHandle, Emitter, State};
use wifi_core::analyzer::build_channel_report;
use wifi_core::model::{
    ActionResult, AutoProtectSettings, ChannelReport, DnsBenchmarkItem, ProviderMode,
    SecurityReport, SecurityStatus, SignalSample, SpotComparison, SpotMeasurement, WifiError,
};
use wifi_core::optimizer::{apply_dns_windows, benchmark_dns, flush_dns_cache};
use wifi_core::position::{compare_spots, evaluate_spot};
use wifi_core::probe::{detect_default_gateway, mock_ping_stats, ping_host};
use wifi_core::provider::create_provider;
use wifi_core::security::{build_security_report, mock_security_devices, scan_lan_devices};

use crate::notify::send_desktop_alert;
use crate::storage::{load_persisted, save_persisted, PersistedData};

pub struct AppState {
    pub mode: Mutex<ProviderMode>,
    pub spots: Mutex<Vec<SpotMeasurement>>,
    pub gateway: Mutex<Option<String>>,
    pub gateway_baselines: Mutex<HashMap<String, String>>,
    pub auto_protect: Mutex<AutoProtectSettings>,
    pub tick: AtomicU64,
}

impl AppState {
    pub fn new() -> Arc<Self> {
        let loaded = load_persisted();
        let initial_gateway = detect_default_gateway();
        Arc::new(Self {
            mode: Mutex::new(ProviderMode::Native),
            spots: Mutex::new(loaded.spots),
            gateway: Mutex::new(initial_gateway),
            gateway_baselines: Mutex::new(loaded.gateway_baselines),
            auto_protect: Mutex::new(loaded.auto_protect),
            tick: AtomicU64::new(0),
        })
    }

    pub fn current_mode(&self) -> ProviderMode {
        *self.mode.lock().unwrap()
    }

    pub fn persist(&self) {
        let data = PersistedData {
            spots: self.spots.lock().unwrap().clone(),
            gateway_baselines: self.gateway_baselines.lock().unwrap().clone(),
            auto_protect: self.auto_protect.lock().unwrap().clone(),
        };
        save_persisted(&data);
    }

    fn active_ssid_key(&self, mode: ProviderMode) -> String {
        if mode == ProviderMode::Mock {
            return "Studio_5G_Demo".to_string();
        }
        create_provider(mode)
            .get_active_connection()
            .map(|c| c.ssid)
            .unwrap_or_else(|_| "default".to_string())
    }
}

/// Menjalankan loop proteksi otomatis ARP spoofing / NetCut di background.
pub fn start_auto_protect_loop(app: AppHandle, state: Arc<AppState>) {
    thread::spawn(move || {
        let mut last_alert_key = String::new();
        let mut ticks_since_alert = 100u64;

        loop {
            let settings = state.auto_protect.lock().unwrap().clone();
            let sleep_secs = settings.interval_secs.clamp(5, 120);
            thread::sleep(Duration::from_secs(sleep_secs));

            if !settings.enabled {
                continue;
            }
            let mode = state.current_mode();
            if mode == ProviderMode::Mock {
                continue;
            }

            let gw_ip = state
                .gateway
                .lock()
                .unwrap()
                .clone()
                .or_else(detect_default_gateway);
            if gw_ip.is_none() {
                continue;
            }

            let ssid_key = state.active_ssid_key(mode);
            let baseline = state.gateway_baselines.lock().unwrap().get(&ssid_key).cloned();
            let devices = scan_lan_devices(gw_ip.as_deref(), false);
            let report = build_security_report(devices, gw_ip, baseline.clone(), false);

            // Jika belum ada baseline untuk SSID ini, simpan otomatis
            if baseline.is_none() {
                if let Some(mac) = report.gateway_mac.clone() {
                    state.gateway_baselines.lock().unwrap().insert(ssid_key, mac);
                    state.persist();
                }
                continue;
            }

            if report.status == SecurityStatus::Bahaya {
                if let Some(alert) = report.alerts.first() {
                    let alert_key = format!("{}|{}", alert.title, report.gateway_mac.as_deref().unwrap_or(""));
                    if alert_key != last_alert_key || ticks_since_alert >= 6 {
                        last_alert_key = alert_key;
                        ticks_since_alert = 0;
                        let _ = app.emit("arp-alert", alert.clone());
                        send_desktop_alert("WifiPulse — Peringatan Keamanan", &alert.title);
                    } else {
                        ticks_since_alert += 1;
                    }
                }
            } else {
                last_alert_key.clear();
                ticks_since_alert = 100;
            }
        }
    });
}

#[tauri::command]
pub fn get_provider_mode(state: State<'_, Arc<AppState>>) -> ProviderMode {
    state.current_mode()
}

#[tauri::command]
pub fn set_provider_mode(state: State<'_, Arc<AppState>>, mode: ProviderMode) -> ProviderMode {
    let mut guard = state.mode.lock().unwrap();
    *guard = mode;
    mode
}

#[tauri::command]
pub async fn get_signal_sample(state: State<'_, Arc<AppState>>) -> Result<SignalSample, String> {
    let mode = state.current_mode();
    let gw_cached = state.gateway.lock().unwrap().clone();
    let tick = state.tick.fetch_add(1, Ordering::Relaxed);

    let handle = tauri::async_runtime::spawn_blocking(move || {
        let provider = create_provider(mode);
        let connection = provider.get_active_connection().map_err(|e| e.to_string())?;

        let (gateway_ping, internet_ping) = if mode == ProviderMode::Mock {
            (
                Some(mock_ping_stats("192.168.0.1", 3.2, 1.4, tick)),
                Some(mock_ping_stats("1.1.1.1", 21.5, 5.2, tick)),
            )
        } else {
            let gw = gw_cached.or_else(detect_default_gateway);
            let gw_stats = gw.as_deref().map(|host| ping_host(host, 2, 650));
            let net_stats = Some(ping_host("1.1.1.1", 2, 750));
            (gw_stats, net_stats)
        };

        let timestamp_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);

        Ok::<SignalSample, String>(SignalSample {
            timestamp_ms,
            connection,
            gateway_ping,
            internet_ping,
        })
    });

    handle.await.map_err(|e| format!("Task error: {e}"))?
}

#[tauri::command]
pub async fn scan_channel_report(
    state: State<'_, Arc<AppState>>,
    trigger_rescan: bool,
) -> Result<ChannelReport, String> {
    let mode = state.current_mode();
    let handle = tauri::async_runtime::spawn_blocking(move || {
        let provider = create_provider(mode);
        let active = provider.get_active_connection().ok();
        let current_band = active.as_ref().map(|c| c.band);
        let current_channel = active.as_ref().map(|c| c.channel);

        let mut warning = None;
        let networks = match provider.scan_networks(trigger_rescan) {
            Ok(list) => list,
            Err(WifiError::AccessDenied) => {
                warning = Some(WifiError::AccessDenied.to_string());
                Vec::new()
            }
            Err(err) => return Err(err.to_string()),
        };

        if mode == ProviderMode::Native && networks.len() <= 1 && warning.is_none() {
            warning = Some(
                "Hanya 0–1 jaringan terdeteksi. Di Windows 11, pastikan Location Services aktif agar semua AP sekitar dapat dipindai, atau aktifkan Mode Simulasi untuk mencoba tampilan penuh."
                    .to_string(),
            );
        }

        Ok::<ChannelReport, String>(build_channel_report(
            networks,
            current_band,
            current_channel,
            warning,
        ))
    });

    handle.await.map_err(|e| format!("Task error: {e}"))?
}

#[tauri::command]
pub async fn measure_spot(
    state: State<'_, Arc<AppState>>,
    label: String,
    duration_secs: u32,
) -> Result<SpotComparison, String> {
    let clean_label = label.trim().to_string();
    if clean_label.is_empty() {
        return Err("Nama lokasi tidak boleh kosong.".to_string());
    }
    let duration = duration_secs.clamp(3, 30);
    let mode = state.current_mode();
    let gw_cached = state.gateway.lock().unwrap().clone();
    let base_tick = state.tick.fetch_add(duration as u64, Ordering::Relaxed);

    let spot = tauri::async_runtime::spawn_blocking(move || {
        let provider = create_provider(mode);
        let gw = if mode == ProviderMode::Mock {
            Some("192.168.0.1".to_string())
        } else {
            gw_cached.or_else(detect_default_gateway)
        };

        let mut samples = Vec::with_capacity(duration as usize);
        for i in 0..duration {
            let connection = provider.get_active_connection().map_err(|e| e.to_string())?;
            let (gateway_ping, internet_ping) = if mode == ProviderMode::Mock {
                (
                    Some(mock_ping_stats("192.168.0.1", 3.5, 1.5, base_tick + i as u64)),
                    Some(mock_ping_stats("1.1.1.1", 22.0, 5.5, base_tick + i as u64)),
                )
            } else {
                let gw_stats = gw.as_deref().map(|host| ping_host(host, 1, 500));
                let net_stats = Some(ping_host("1.1.1.1", 1, 600));
                (gw_stats, net_stats)
            };

            let timestamp_ms = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_millis() as u64)
                .unwrap_or(0);

            samples.push(SignalSample {
                timestamp_ms,
                connection,
                gateway_ping,
                internet_ping,
            });

            if i + 1 < duration {
                let delay_ms = if mode == ProviderMode::Mock { 250 } else { 700 };
                thread::sleep(Duration::from_millis(delay_ms));
            }
        }

        let id = format!(
            "spot-{}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_millis())
                .unwrap_or(0)
        );

        evaluate_spot(id, clean_label, duration, &samples)
            .ok_or_else(|| "Tidak ada sampel yang berhasil dikumpulkan.".to_string())
    })
    .await
    .map_err(|e| format!("Task error: {e}"))??;

    let comparison = {
        let mut spots = state.spots.lock().unwrap();
        spots.push(spot);
        compare_spots(spots.clone())
    };
    state.persist();
    Ok(comparison)
}

#[tauri::command]
pub fn get_spot_comparison(state: State<'_, Arc<AppState>>) -> SpotComparison {
    let spots = state.spots.lock().unwrap();
    compare_spots(spots.clone())
}

#[tauri::command]
pub fn delete_spot(state: State<'_, Arc<AppState>>, id: String) -> SpotComparison {
    let comparison = {
        let mut spots = state.spots.lock().unwrap();
        spots.retain(|s| s.id != id);
        compare_spots(spots.clone())
    };
    state.persist();
    comparison
}

#[tauri::command]
pub fn clear_spots(state: State<'_, Arc<AppState>>) -> SpotComparison {
    let comparison = {
        let mut spots = state.spots.lock().unwrap();
        spots.clear();
        compare_spots(spots.clone())
    };
    state.persist();
    comparison
}

#[tauri::command]
pub async fn scan_lan_security(
    state: State<'_, Arc<AppState>>,
    active_sweep: bool,
) -> Result<SecurityReport, String> {
    let mode = state.current_mode();
    let gw_cached = state.gateway.lock().unwrap().clone();
    let ssid_key = state.active_ssid_key(mode);
    let baseline = state.gateway_baselines.lock().unwrap().get(&ssid_key).cloned();

    let (report, detected_gw_mac) = tauri::async_runtime::spawn_blocking(move || {
        let (gw_ip, devices, is_mock) = if mode == ProviderMode::Mock {
            (
                Some("192.168.0.1".to_string()),
                mock_security_devices(),
                true,
            )
        } else {
            let gw = gw_cached.or_else(detect_default_gateway);
            let list = scan_lan_devices(gw.as_deref(), active_sweep);
            (gw, list, false)
        };

        let rep = build_security_report(devices, gw_ip, baseline, is_mock);
        let gw_mac = rep.gateway_mac.clone();
        (rep, gw_mac)
    })
    .await
    .map_err(|e| format!("Task error: {e}"))?;

    // Simpan baseline otomatis per SSID pada scan pertama bila belum ada
    let mut updated_baseline = None;
    {
        let mut base_guard = state.gateway_baselines.lock().unwrap();
        if !base_guard.contains_key(&ssid_key) {
            if let Some(mac) = detected_gw_mac {
                base_guard.insert(ssid_key, mac.clone());
                updated_baseline = Some(mac);
            }
        }
    }
    if let Some(mac) = updated_baseline {
        state.persist();
        return Ok(SecurityReport {
            baseline_gateway_mac: Some(mac),
            ..report
        });
    }

    Ok(report)
}

#[tauri::command]
pub fn reset_gateway_baseline(
    state: State<'_, Arc<AppState>>,
    new_mac: Option<String>,
) -> Option<String> {
    let mode = state.current_mode();
    let ssid_key = state.active_ssid_key(mode);
    let result = {
        let mut guard = state.gateway_baselines.lock().unwrap();
        if let Some(mac) = new_mac {
            guard.insert(ssid_key, mac.clone());
            Some(mac)
        } else {
            guard.remove(&ssid_key);
            None
        }
    };
    state.persist();
    result
}

#[tauri::command]
pub fn get_auto_protect_settings(state: State<'_, Arc<AppState>>) -> AutoProtectSettings {
    state.auto_protect.lock().unwrap().clone()
}

#[tauri::command]
pub fn set_auto_protect_settings(
    state: State<'_, Arc<AppState>>,
    settings: AutoProtectSettings,
) -> AutoProtectSettings {
    let clean = AutoProtectSettings {
        enabled: settings.enabled,
        interval_secs: settings.interval_secs.clamp(5, 120),
    };
    *state.auto_protect.lock().unwrap() = clean.clone();
    state.persist();
    clean
}

#[tauri::command]
pub async fn run_dns_benchmark(
    state: State<'_, Arc<AppState>>,
) -> Result<Vec<DnsBenchmarkItem>, String> {
    let is_mock = state.current_mode() == ProviderMode::Mock;
    tauri::async_runtime::spawn_blocking(move || benchmark_dns(is_mock))
        .await
        .map_err(|e| format!("Task error: {e}"))
}

#[tauri::command]
pub async fn apply_dns_server(
    primary: String,
    secondary: String,
    restore_dhcp: bool,
) -> Result<ActionResult, String> {
    tauri::async_runtime::spawn_blocking(move || apply_dns_windows(&primary, &secondary, restore_dhcp))
        .await
        .map_err(|e| format!("Task error: {e}"))
}

#[tauri::command]
pub async fn flush_dns() -> Result<ActionResult, String> {
    tauri::async_runtime::spawn_blocking(flush_dns_cache)
        .await
        .map_err(|e| format!("Task error: {e}"))
}
