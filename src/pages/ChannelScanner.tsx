import { useCallback, useEffect, useState } from "react";
import {
  AlertTriangle,
  CheckCircle2,
  Radar,
  RefreshCw,
  Sparkles,
} from "lucide-react";
import {
  Bar,
  BarChart,
  CartesianGrid,
  Cell,
  ResponsiveContainer,
  Tooltip,
  XAxis,
  YAxis,
} from "recharts";
import { scanChannelReport } from "../api";
import {
  bandLabel,
  rssiColor,
  type BandAnalysis,
  type ChannelReport,
  type ProviderMode,
} from "../types";

interface ChannelScannerProps {
  mode: ProviderMode;
}

export default function ChannelScanner({ mode }: ChannelScannerProps) {
  const [report, setReport] = useState<ChannelReport | null>(null);
  const [activeBand, setActiveBand] = useState<"2.4" | "5">("2.4");
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const runScan = useCallback(async (triggerRescan: boolean) => {
    setLoading(true);
    setError(null);
    try {
      const data = await scanChannelReport(triggerRescan);
      setReport(data);
    } catch (err) {
      setError(typeof err === "string" ? err : String(err));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    runScan(false);
  }, [mode, runScan]);

  const analysis: BandAnalysis | null = report
    ? activeBand === "2.4"
      ? report.band24
      : report.band5
    : null;

  return (
    <div className="space-y-5">
      {/* Header */}
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h2 className="text-xl font-semibold text-white">Scan Channel &amp; Interferensi</h2>
          <p className="text-sm text-slate-400">
            Lihat kepadatan channel Wi-Fi sekitar dan temukan channel paling sepi untuk router.
          </p>
        </div>

        <button
          onClick={() => runScan(true)}
          disabled={loading}
          className="inline-flex items-center gap-2 rounded-lg bg-cyan-500 px-4 py-2 text-sm font-semibold text-slate-950 transition hover:bg-cyan-400 disabled:opacity-60"
        >
          <RefreshCw className={`h-4 w-4 ${loading ? "animate-spin" : ""}`} />
          {loading ? "Memindai..." : "Scan Ulang Sekitar"}
        </button>
      </div>

      {error && (
        <div className="flex items-start gap-3 rounded-xl border border-rose-500/30 bg-rose-500/10 p-4 text-sm text-rose-200">
          <AlertTriangle className="mt-0.5 h-5 w-5 shrink-0 text-rose-400" />
          <p>{error}</p>
        </div>
      )}

      {report?.warning && (
        <div className="flex items-start gap-3 rounded-xl border border-amber-500/30 bg-amber-500/10 p-4 text-sm text-amber-200">
          <AlertTriangle className="mt-0.5 h-5 w-5 shrink-0 text-amber-400" />
          <div>
            <p className="font-medium">Catatan Pemindaian Windows</p>
            <p className="mt-0.5 text-amber-200/85">{report.warning}</p>
          </div>
        </div>
      )}

      {/* Band Switcher + Summary */}
      {report && (
        <>
          <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
            <button
              onClick={() => setActiveBand("2.4")}
              className={`rounded-xl border p-4 text-left transition ${
                activeBand === "2.4"
                  ? "border-cyan-500/70 bg-cyan-500/10"
                  : "border-slate-800 bg-slate-900/70 hover:border-slate-700"
              }`}
            >
              <div className="flex items-center justify-between">
                <span className="text-sm font-semibold text-white">Band 2.4 GHz</span>
                <span className="rounded-full bg-slate-800 px-2.5 py-0.5 text-xs text-slate-300">
                  {report.band24.totalAps} AP
                </span>
              </div>
              <p className="mt-2 text-xs text-slate-300">{report.band24.recommendation}</p>
            </button>

            <button
              onClick={() => setActiveBand("5")}
              className={`rounded-xl border p-4 text-left transition ${
                activeBand === "5"
                  ? "border-cyan-500/70 bg-cyan-500/10"
                  : "border-slate-800 bg-slate-900/70 hover:border-slate-700"
              }`}
            >
              <div className="flex items-center justify-between">
                <span className="text-sm font-semibold text-white">Band 5 GHz</span>
                <span className="rounded-full bg-slate-800 px-2.5 py-0.5 text-xs text-slate-300">
                  {report.band5.totalAps} AP
                </span>
              </div>
              <p className="mt-2 text-xs text-slate-300">{report.band5.recommendation}</p>
            </button>
          </div>

          {/* Channel Congestion Chart */}
          {analysis && (
            <div className="rounded-xl border border-slate-800 bg-slate-900/70 p-4">
              <div className="mb-3 flex flex-wrap items-center justify-between gap-2">
                <div className="flex items-center gap-2">
                  <Radar className="h-4 w-4 text-cyan-400" />
                  <h3 className="text-sm font-semibold text-white">
                    Skor Interferensi per Channel ({activeBand === "2.4" ? "2.4 GHz" : "5 GHz"})
                  </h3>
                </div>
                <div className="flex flex-wrap items-center gap-3 text-xs text-slate-400">
                  <span className="inline-flex items-center gap-1.5">
                    <span className="h-2.5 w-2.5 rounded-sm bg-emerald-400" /> Channel Rekomendasi
                  </span>
                  <span className="inline-flex items-center gap-1.5">
                    <span className="h-2.5 w-2.5 rounded-sm bg-cyan-400" /> Channel Aktif
                  </span>
                  <span className="inline-flex items-center gap-1.5">
                    <span className="h-2.5 w-2.5 rounded-sm bg-rose-400" /> Padat (≥60)
                  </span>
                </div>
              </div>

              <div className="h-64 w-full">
                <ResponsiveContainer width="100%" height="100%">
                  <BarChart data={analysis.channels} margin={{ top: 10, right: 12, left: -12, bottom: 4 }}>
                    <CartesianGrid strokeDasharray="3 3" stroke="#1e293b" />
                    <XAxis
                      dataKey="channel"
                      stroke="#64748b"
                      tick={{ fontSize: 12 }}
                      tickFormatter={(v) => `Ch ${v}`}
                    />
                    <YAxis domain={[0, 100]} stroke="#64748b" tick={{ fontSize: 11 }} />
                    <Tooltip
                      cursor={{ fill: "#1e293b", opacity: 0.4 }}
                      contentStyle={{
                        backgroundColor: "#0f172a",
                        borderColor: "#334155",
                        borderRadius: 8,
                        fontSize: 12,
                      }}
                      formatter={(value: number, _name, item) => [
                        `${value.toFixed(1)} / 100 (${item.payload.rating}, ${item.payload.apCount} AP)`,
                        "Interferensi",
                      ]}
                      labelFormatter={(label) => `Channel ${label}`}
                    />
                    <Bar dataKey="interferenceScore" radius={[6, 6, 0, 0]}>
                      {analysis.channels.map((entry) => {
                        let fill = "#475569";
                        if (entry.channel === analysis.bestChannel) {
                          fill = "#34d399";
                        } else if (entry.channel === analysis.currentChannel) {
                          fill = "#22d3ee";
                        } else if (entry.interferenceScore >= 60) {
                          fill = "#fb7185";
                        } else if (entry.interferenceScore >= 30) {
                          fill = "#fbbf24";
                        } else if (entry.isRecommendedStandard) {
                          fill = "#60a5fa";
                        }
                        return <Cell key={`cell-${entry.channel}`} fill={fill} />;
                      })}
                    </Bar>
                  </BarChart>
                </ResponsiveContainer>
              </div>
              {activeBand === "2.4" && (
                <p className="mt-2 text-xs text-slate-400">
                  Tip: Pada 2.4 GHz, hanya gunakan channel <strong className="text-slate-200">1, 6, atau 11</strong> agar tidak saling tumpang tindih dengan jaringan lain.
                </p>
              )}
            </div>
          )}

          {/* Advice */}
          <div className="rounded-xl border border-slate-800 bg-slate-900/70 p-4">
            <div className="mb-2 flex items-center gap-2 text-sm font-semibold text-white">
              <Sparkles className="h-4 w-4 text-emerald-400" />
              Saran Optimasi Channel
            </div>
            <ul className="space-y-1.5 text-sm text-slate-300">
              {report.overallAdvice.map((tip, idx) => (
                <li key={idx} className="flex items-start gap-2">
                  <CheckCircle2 className="mt-0.5 h-4 w-4 shrink-0 text-emerald-400" />
                  <span>{tip}</span>
                </li>
              ))}
            </ul>
          </div>

          {/* AP Table */}
          <div className="overflow-hidden rounded-xl border border-slate-800 bg-slate-900/70">
            <div className="border-b border-slate-800 px-4 py-3 text-sm font-semibold text-white">
              Daftar Jaringan Terdeteksi ({report.networks.length})
            </div>
            <div className="overflow-x-auto">
              <table className="w-full text-left text-sm">
                <thead className="bg-slate-800/50 text-xs uppercase text-slate-400">
                  <tr>
                    <th className="px-4 py-2.5">SSID</th>
                    <th className="px-4 py-2.5">BSSID</th>
                    <th className="px-4 py-2.5">Band</th>
                    <th className="px-4 py-2.5">Channel</th>
                    <th className="px-4 py-2.5">RSSI</th>
                    <th className="px-4 py-2.5">Kualitas</th>
                    <th className="px-4 py-2.5">Standar</th>
                  </tr>
                </thead>
                <tbody className="divide-y divide-slate-800/70">
                  {report.networks.length === 0 ? (
                    <tr>
                      <td colSpan={7} className="px-4 py-6 text-center text-slate-400">
                        Belum ada jaringan terdeteksi. Coba klik "Scan Ulang Sekitar".
                      </td>
                    </tr>
                  ) : (
                    report.networks.map((net) => (
                      <tr key={net.bssid} className={net.isConnected ? "bg-cyan-500/10" : "hover:bg-slate-800/40"}>
                        <td className="px-4 py-2.5 font-medium text-white">
                          <span className="inline-flex items-center gap-2">
                            {net.ssid}
                            {net.isConnected && (
                              <span className="rounded bg-cyan-500/20 px-1.5 py-0.5 text-[10px] font-semibold text-cyan-300">
                                AKTIF
                              </span>
                            )}
                          </span>
                        </td>
                        <td className="px-4 py-2.5 font-mono text-xs text-slate-400">{net.bssid}</td>
                        <td className="px-4 py-2.5 text-slate-300">{bandLabel(net.band)}</td>
                        <td className="px-4 py-2.5 text-slate-300">Ch {net.channel}</td>
                        <td className={`px-4 py-2.5 font-semibold tabular-nums ${rssiColor(net.rssiDbm)}`}>
                          {net.rssiDbm} dBm
                        </td>
                        <td className="px-4 py-2.5 text-slate-300 tabular-nums">{net.signalQualityPct}%</td>
                        <td className="px-4 py-2.5 text-xs text-slate-400">{net.phyType}</td>
                      </tr>
                    ))
                  )}
                </tbody>
              </table>
            </div>
          </div>
        </>
      )}
    </div>
  );
}
