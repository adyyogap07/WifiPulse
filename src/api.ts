import { invoke } from "@tauri-apps/api/core";
import type {
  ActionResult,
  AutoProtectSettings,
  ChannelReport,
  DnsBenchmarkItem,
  ProviderMode,
  SecurityReport,
  SignalSample,
  SpotComparison,
} from "./types";

function isTauriRuntime(): boolean {
  return (
    typeof window !== "undefined" &&
    ("__TAURI_INTERNALS__" in window || "__TAURI__" in window)
  );
}

function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  if (!isTauriRuntime()) {
    return Promise.reject(
      "Aplikasi ini dibuka di browser biasa (tanpa backend Rust/Tauri). Tutup tab browser ini, lalu jalankan lewat jendela desktop WifiPulse dengan perintah: npm run tauri dev"
    );
  }
  return invoke<T>(cmd, args);
}

export const getProviderMode = () => call<ProviderMode>("get_provider_mode");

export const setProviderMode = (mode: ProviderMode) =>
  call<ProviderMode>("set_provider_mode", { mode });

export const getSignalSample = () => call<SignalSample>("get_signal_sample");

export const scanChannelReport = (triggerRescan: boolean) =>
  call<ChannelReport>("scan_channel_report", { triggerRescan });

export const measureSpot = (label: string, durationSecs: number) =>
  call<SpotComparison>("measure_spot", { label, durationSecs });

export const getSpotComparison = () =>
  call<SpotComparison>("get_spot_comparison");

export const deleteSpot = (id: string) =>
  call<SpotComparison>("delete_spot", { id });

export const clearSpots = () => call<SpotComparison>("clear_spots");

export const scanLanSecurity = (activeSweep: boolean) =>
  call<SecurityReport>("scan_lan_security", { activeSweep });

export const resetGatewayBaseline = (newMac: string | null) =>
  call<string | null>("reset_gateway_baseline", { newMac });

export const getAutoProtectSettings = () =>
  call<AutoProtectSettings>("get_auto_protect_settings");

export const setAutoProtectSettings = (settings: AutoProtectSettings) =>
  call<AutoProtectSettings>("set_auto_protect_settings", { settings });

export const runDnsBenchmark = () =>
  call<DnsBenchmarkItem[]>("run_dns_benchmark");

export const applyDnsServer = (
  primary: string,
  secondary: string,
  restoreDhcp: boolean
) => call<ActionResult>("apply_dns_server", { primary, secondary, restoreDhcp });

export const flushDns = () => call<ActionResult>("flush_dns");
