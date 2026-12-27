export type WifiBand = "2.4ghz" | "5ghz" | "6ghz" | "unknown";
export type ProviderMode = "native" | "mock";

export interface WifiConnection {
  interfaceName: string;
  ssid: string;
  bssid: string;
  rssiDbm: number;
  signalQualityPct: number;
  channel: number;
  freqMhz: number;
  band: WifiBand;
  rxRateMbps: number;
  txRateMbps: number;
  phyType: string;
  isMock: boolean;
}

export interface WifiNetwork {
  ssid: string;
  bssid: string;
  rssiDbm: number;
  signalQualityPct: number;
  channel: number;
  freqMhz: number;
  band: WifiBand;
  phyType: string;
  isConnected: boolean;
}

export interface PingStats {
  target: string;
  avgMs: number | null;
  minMs: number | null;
  maxMs: number | null;
  jitterMs: number | null;
  packetLossPct: number;
  sent: number;
  received: number;
}

export interface SignalSample {
  timestampMs: number;
  connection: WifiConnection;
  gatewayPing: PingStats | null;
  internetPing: PingStats | null;
}

export interface ChannelScore {
  channel: number;
  band: WifiBand;
  apCount: number;
  overlappingCount: number;
  interferenceScore: number;
  strongestRssiDbm: number | null;
  isRecommendedStandard: boolean;
  rating: string;
}

export interface BandAnalysis {
  band: WifiBand;
  totalAps: number;
  currentChannel: number | null;
  bestChannel: number | null;
  currentInterference: number | null;
  bestInterference: number | null;
  channels: ChannelScore[];
  recommendation: string;
}

export interface ChannelReport {
  scannedAtMs: number;
  networks: WifiNetwork[];
  band24: BandAnalysis;
  band5: BandAnalysis;
  overallAdvice: string[];
  warning: string | null;
}

export interface SpotMeasurement {
  id: string;
  label: string;
  measuredAtMs: number;
  durationSecs: number;
  sampleCount: number;
  avgRssiDbm: number;
  minRssiDbm: number;
  maxRssiDbm: number;
  rssiStddev: number;
  avgQualityPct: number;
  avgPingMs: number | null;
  packetLossPct: number;
  band: WifiBand;
  channel: number;
  score: number;
  grade: string;
  notes: string[];
}

export interface SpotComparison {
  bestSpotId: string | null;
  spots: SpotMeasurement[];
  advice: string[];
}

export type SecurityStatus = "aman" | "peringatan" | "bahaya";

export interface LanDevice {
  ip: string;
  mac: string;
  vendor: string;
  isGateway: boolean;
  entryType: string;
}

export interface ArpAlert {
  severity: SecurityStatus;
  title: string;
  detail: string;
}

export interface SecurityReport {
  scannedAtMs: number;
  status: SecurityStatus;
  gatewayIp: string | null;
  gatewayMac: string | null;
  baselineGatewayMac: string | null;
  devices: LanDevice[];
  alerts: ArpAlert[];
  advice: string[];
  isMock: boolean;
}

export interface DnsBenchmarkItem {
  name: string;
  primary: string;
  secondary: string;
  description: string;
  latencyMs: number | null;
  reachable: boolean;
  isFastest: boolean;
}

export interface ActionResult {
  ok: boolean;
  message: string;
}

export interface AutoProtectSettings {
  enabled: boolean;
  intervalSecs: number;
}

export function bandLabel(band: WifiBand): string {
  switch (band) {
    case "2.4ghz":
      return "2.4 GHz";
    case "5ghz":
      return "5 GHz";
    case "6ghz":
      return "6 GHz";
    default:
      return "Unknown";
  }
}

export function rssiColor(rssi: number): string {
  if (rssi >= -55) return "text-emerald-400";
  if (rssi >= -67) return "text-cyan-400";
  if (rssi >= -75) return "text-amber-400";
  return "text-rose-400";
}

export function rssiBadge(rssi: number): string {
  if (rssi >= -55) return "Sangat Kuat";
  if (rssi >= -67) return "Baik";
  if (rssi >= -75) return "Cukup";
  return "Lemah";
}
