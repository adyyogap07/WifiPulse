import { useEffect, useMemo, useRef, useState } from "react";
import {
  Activity,
  Gauge,
  Pause,
  Play,
  Radio,
  Router,
  Trash2,
  Wifi,
  AlertTriangle,
} from "lucide-react";
import {
  Area,
  AreaChart,
  CartesianGrid,
  Line,
  LineChart,
  ResponsiveContainer,
  Tooltip,
  XAxis,
  YAxis,
} from "recharts";
import { getSignalSample } from "../api";
import {
  bandLabel,
  rssiBadge,
  rssiColor,
  type ProviderMode,
  type SignalSample,
} from "../types";

interface SignalMonitorProps {
  mode: ProviderMode;
  onLatestConnection?: (sample: SignalSample | null) => void;
}

const MAX_POINTS = 60;

export default function SignalMonitor({
  mode,
  onLatestConnection,
}: SignalMonitorProps) {
  const [samples, setSamples] = useState<SignalSample[]>([]);
  const [isPaused, setIsPaused] = useState(false);
  const [intervalMs, setIntervalMs] = useState(1500);
  const [error, setError] = useState<string | null>(null);
  const inFlight = useRef(false);

  useEffect(() => {
    setSamples([]);
    setError(null);
  }, [mode]);

  useEffect(() => {
    if (isPaused) return;

    let cancelled = false;

    const poll = async () => {
      if (inFlight.current) return;
      inFlight.current = true;
      try {
        const sample = await getSignalSample();
        if (cancelled) return;
        setError(null);
        setSamples((prev) => [...prev.slice(-(MAX_POINTS - 1)), sample]);
        onLatestConnection?.(sample);
      } catch (err) {
        if (!cancelled) {
          setError(typeof err === "string" ? err : String(err));
          onLatestConnection?.(null);
        }
      } finally {
        inFlight.current = false;
      }
    };

    poll();
    const id = window.setInterval(poll, intervalMs);
    return () => {
      cancelled = true;
      window.clearInterval(id);
    };
  }, [isPaused, intervalMs, mode, onLatestConnection]);

  const latest = samples[samples.length - 1] ?? null;

  const chartData = useMemo(
    () =>
      samples.map((s) => {
        const d = new Date(s.timestampMs);
        const time = d.toLocaleTimeString("id-ID", {
          hour12: false,
          minute: "2-digit",
          second: "2-digit",
        });
        return {
          time,
          rssi: s.connection.rssiDbm,
          quality: s.connection.signalQualityPct,
          gwPing: s.gatewayPing?.avgMs ?? null,
          netPing: s.internetPing?.avgMs ?? null,
        };
      }),
    [samples]
  );

  const avgRssi = useMemo(() => {
    if (samples.length === 0) return null;
    const sum = samples.reduce((acc, s) => acc + s.connection.rssiDbm, 0);
    return (sum / samples.length).toFixed(1);
  }, [samples]);

  return (
    <div className="space-y-5">
      {/* Toolbar */}
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h2 className="text-xl font-semibold text-white">Monitor Sinyal Real-time</h2>
          <p className="text-sm text-slate-400">
            Grafik RSSI (dBm), kualitas tautan, latensi ke router, dan koneksi internet.
          </p>
        </div>

        <div className="flex items-center gap-2">
          <select
            value={intervalMs}
            onChange={(e) => setIntervalMs(Number(e.target.value))}
            className="rounded-lg border border-slate-700 bg-slate-800/80 px-3 py-1.5 text-sm text-slate-200 focus:border-cyan-500 focus:outline-none"
          >
            <option value={1000}>Interval: 1 dtk</option>
            <option value={1500}>Interval: 1.5 dtk</option>
            <option value={3000}>Interval: 3 dtk</option>
            <option value={5000}>Interval: 5 dtk</option>
          </select>

          <button
            onClick={() => setIsPaused((p) => !p)}
            className="inline-flex items-center gap-1.5 rounded-lg border border-slate-700 bg-slate-800/80 px-3 py-1.5 text-sm font-medium text-slate-200 transition hover:border-cyan-500/60 hover:text-white"
          >
            {isPaused ? <Play className="h-4 w-4 text-emerald-400" /> : <Pause className="h-4 w-4 text-amber-400" />}
            {isPaused ? "Lanjutkan" : "Jeda"}
          </button>

          <button
            onClick={() => setSamples([])}
            className="inline-flex items-center gap-1.5 rounded-lg border border-slate-700 bg-slate-800/80 px-3 py-1.5 text-sm font-medium text-slate-300 transition hover:border-rose-500/60 hover:text-rose-300"
            title="Bersihkan grafik"
          >
            <Trash2 className="h-4 w-4" />
            Reset
          </button>
        </div>
      </div>

      {error && (
        <div className="flex items-start gap-3 rounded-xl border border-amber-500/30 bg-amber-500/10 p-4 text-sm text-amber-200">
          <AlertTriangle className="mt-0.5 h-5 w-5 shrink-0 text-amber-400" />
          <div>
            <p className="font-medium">Gagal membaca sinyal Wi-Fi</p>
            <p className="mt-0.5 text-amber-200/80">{error}</p>
          </div>
        </div>
      )}

      {/* KPI Cards */}
      <div className="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-4">
        <div className="rounded-xl border border-slate-800 bg-slate-900/70 p-4">
          <div className="flex items-center justify-between text-xs uppercase tracking-wide text-slate-400">
            <span>Kekuatan Sinyal</span>
            <Wifi className="h-4 w-4 text-cyan-400" />
          </div>
          <div className="mt-2 flex items-baseline gap-2">
            <span className={`text-3xl font-bold tabular-nums ${latest ? rssiColor(latest.connection.rssiDbm) : "text-slate-500"}`}>
              {latest ? `${latest.connection.rssiDbm} dBm` : "—"}
            </span>
          </div>
          <div className="mt-1 flex items-center justify-between text-xs text-slate-400">
            <span>{latest ? `${rssiBadge(latest.connection.rssiDbm)} (${latest.connection.signalQualityPct}%)` : "Menunggu data..."}</span>
            {avgRssi && <span>Rata2 {avgRssi}</span>}
          </div>
        </div>

        <div className="rounded-xl border border-slate-800 bg-slate-900/70 p-4">
          <div className="flex items-center justify-between text-xs uppercase tracking-wide text-slate-400">
            <span>Jaringan Aktif</span>
            <Radio className="h-4 w-4 text-emerald-400" />
          </div>
          <div className="mt-2 truncate text-lg font-semibold text-white">
            {latest ? latest.connection.ssid : "Tidak terhubung"}
          </div>
          <div className="mt-1 text-xs text-slate-400">
            {latest
              ? `${bandLabel(latest.connection.band)} · Ch ${latest.connection.channel} (${latest.connection.freqMhz} MHz)`
              : "—"}
          </div>
        </div>

        <div className="rounded-xl border border-slate-800 bg-slate-900/70 p-4">
          <div className="flex items-center justify-between text-xs uppercase tracking-wide text-slate-400">
            <span>Link Speed (Tx / Rx)</span>
            <Gauge className="h-4 w-4 text-violet-400" />
          </div>
          <div className="mt-2 text-2xl font-bold tabular-nums text-white">
            {latest ? `${latest.connection.rxRateMbps.toFixed(0)} Mbps` : "—"}
          </div>
          <div className="mt-1 text-xs text-slate-400">
            {latest ? `Tx ${latest.connection.txRateMbps.toFixed(0)} Mbps · ${latest.connection.phyType}` : "—"}
          </div>
        </div>

        <div className="rounded-xl border border-slate-800 bg-slate-900/70 p-4">
          <div className="flex items-center justify-between text-xs uppercase tracking-wide text-slate-400">
            <span>Ping &amp; Stabilitas</span>
            <Router className="h-4 w-4 text-amber-400" />
          </div>
          <div className="mt-2 flex items-baseline gap-3 tabular-nums">
            <span className="text-2xl font-bold text-white">
              {latest?.gatewayPing?.avgMs != null ? `${latest.gatewayPing.avgMs} ms` : "—"}
            </span>
            <span className="text-xs text-slate-400">router</span>
          </div>
          <div className="mt-1 text-xs text-slate-400">
            {latest?.internetPing?.avgMs != null
              ? `Internet ${latest.internetPing.avgMs} ms · Loss ${latest.internetPing.packetLossPct}%`
              : "Internet: menunggu ICMP..."}
          </div>
        </div>
      </div>

      {/* Charts */}
      <div className="grid grid-cols-1 gap-5 lg:grid-cols-2">
        <div className="rounded-xl border border-slate-800 bg-slate-900/70 p-4">
          <div className="mb-3 flex items-center justify-between">
            <div className="flex items-center gap-2">
              <Activity className="h-4 w-4 text-cyan-400" />
              <h3 className="text-sm font-semibold text-white">Grafik Kekuatan Sinyal (dBm)</h3>
            </div>
            <span className="text-xs text-slate-400">Lebih tinggi (mendekati -30) lebih kuat</span>
          </div>
          <div className="h-64 w-full">
            <ResponsiveContainer width="100%" height="100%">
              <AreaChart data={chartData} margin={{ top: 8, right: 12, left: -12, bottom: 0 }}>
                <defs>
                  <linearGradient id="rssiGrad" x1="0" y1="0" x2="0" y2="1">
                    <stop offset="5%" stopColor="#22d3ee" stopOpacity={0.35} />
                    <stop offset="95%" stopColor="#22d3ee" stopOpacity={0.02} />
                  </linearGradient>
                </defs>
                <CartesianGrid strokeDasharray="3 3" stroke="#1e293b" />
                <XAxis dataKey="time" stroke="#64748b" tick={{ fontSize: 11 }} minTickGap={24} />
                <YAxis domain={[-95, -30]} stroke="#64748b" tick={{ fontSize: 11 }} />
                <Tooltip
                  contentStyle={{
                    backgroundColor: "#0f172a",
                    borderColor: "#334155",
                    borderRadius: 8,
                    fontSize: 12,
                  }}
                />
                <Area
                  type="monotone"
                  dataKey="rssi"
                  name="RSSI (dBm)"
                  stroke="#22d3ee"
                  strokeWidth={2}
                  fill="url(#rssiGrad)"
                  isAnimationActive={false}
                />
              </AreaChart>
            </ResponsiveContainer>
          </div>
        </div>

        <div className="rounded-xl border border-slate-800 bg-slate-900/70 p-4">
          <div className="mb-3 flex items-center justify-between">
            <div className="flex items-center gap-2">
              <Router className="h-4 w-4 text-amber-400" />
              <h3 className="text-sm font-semibold text-white">Grafik Latensi / Ping (ms)</h3>
            </div>
            <span className="text-xs text-slate-400">Gateway vs Internet (1.1.1.1)</span>
          </div>
          <div className="h-64 w-full">
            <ResponsiveContainer width="100%" height="100%">
              <LineChart data={chartData} margin={{ top: 8, right: 12, left: -12, bottom: 0 }}>
                <CartesianGrid strokeDasharray="3 3" stroke="#1e293b" />
                <XAxis dataKey="time" stroke="#64748b" tick={{ fontSize: 11 }} minTickGap={24} />
                <YAxis stroke="#64748b" tick={{ fontSize: 11 }} />
                <Tooltip
                  contentStyle={{
                    backgroundColor: "#0f172a",
                    borderColor: "#334155",
                    borderRadius: 8,
                    fontSize: 12,
                  }}
                />
                <Line
                  type="monotone"
                  dataKey="gwPing"
                  name="Router (ms)"
                  stroke="#34d399"
                  strokeWidth={2}
                  dot={false}
                  connectNulls
                  isAnimationActive={false}
                />
                <Line
                  type="monotone"
                  dataKey="netPing"
                  name="Internet 1.1.1.1 (ms)"
                  stroke="#fbbf24"
                  strokeWidth={2}
                  dot={false}
                  connectNulls
                  isAnimationActive={false}
                />
              </LineChart>
            </ResponsiveContainer>
          </div>
        </div>
      </div>

      {/* Adapter Detail Footer */}
      {latest && (
        <div className="rounded-xl border border-slate-800 bg-slate-900/50 px-4 py-3 text-xs text-slate-400 flex flex-wrap gap-x-6 gap-y-1">
          <span>
            <strong className="text-slate-300">Adapter:</strong> {latest.connection.interfaceName}
          </span>
          <span>
            <strong className="text-slate-300">BSSID:</strong> {latest.connection.bssid}
          </span>
          {latest.gatewayPing && (
            <span>
              <strong className="text-slate-300">Gateway:</strong> {latest.gatewayPing.target} (jitter{" "}
              {latest.gatewayPing.jitterMs ?? 0} ms)
            </span>
          )}
        </div>
      )}
    </div>
  );
}
