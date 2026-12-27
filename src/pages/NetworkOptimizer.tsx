import { useCallback, useEffect, useState } from "react";
import {
  AlertTriangle,
  CheckCircle2,
  RefreshCw,
  RotateCcw,
  Trash2,
  Zap,
} from "lucide-react";
import { applyDnsServer, flushDns, runDnsBenchmark } from "../api";
import type { ActionResult, DnsBenchmarkItem, ProviderMode } from "../types";

interface NetworkOptimizerProps {
  mode: ProviderMode;
}

export default function NetworkOptimizer({ mode }: NetworkOptimizerProps) {
  const [items, setItems] = useState<DnsBenchmarkItem[]>([]);
  const [benchmarking, setBenchmarking] = useState(false);
  const [applying, setApplying] = useState<string | null>(null);
  const [feedback, setFeedback] = useState<ActionResult | null>(null);
  const [error, setError] = useState<string | null>(null);

  const runBench = useCallback(async () => {
    setBenchmarking(true);
    setError(null);
    try {
      const data = await runDnsBenchmark();
      setItems(data);
    } catch (err) {
      setError(typeof err === "string" ? err : String(err));
    } finally {
      setBenchmarking(false);
    }
  }, []);

  useEffect(() => {
    runBench();
  }, [mode, runBench]);

  const handleApply = async (item: DnsBenchmarkItem) => {
    setApplying(item.primary);
    setFeedback(null);
    setError(null);
    try {
      const res = await applyDnsServer(item.primary, item.secondary, false);
      setFeedback(res);
    } catch (err) {
      setError(typeof err === "string" ? err : String(err));
    } finally {
      setApplying(null);
    }
  };

  const handleRestoreDhcp = async () => {
    setApplying("dhcp");
    setFeedback(null);
    setError(null);
    try {
      const res = await applyDnsServer("", "", true);
      setFeedback(res);
    } catch (err) {
      setError(typeof err === "string" ? err : String(err));
    } finally {
      setApplying(null);
    }
  };

  const handleFlush = async () => {
    setApplying("flush");
    setFeedback(null);
    setError(null);
    try {
      const res = await flushDns();
      setFeedback(res);
    } catch (err) {
      setError(typeof err === "string" ? err : String(err));
    } finally {
      setApplying(null);
    }
  };

  const maxLatency = Math.max(
    ...items.map((i) => i.latencyMs ?? 0),
    50
  );

  return (
    <div className="space-y-5">
      {/* Header */}
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h2 className="text-xl font-semibold text-white">Network Optimizer</h2>
          <p className="text-sm text-slate-400">
            Uji kecepatan DNS nyata (UDP:53), terapkan DNS tercepat, atau bersihkan cache DNS.
          </p>
        </div>

        <div className="flex flex-wrap items-center gap-2">
          <button
            onClick={handleFlush}
            disabled={applying !== null}
            className="inline-flex items-center gap-1.5 rounded-lg border border-slate-700 bg-slate-800/80 px-3 py-2 text-sm font-medium text-slate-200 transition hover:border-cyan-500/60 disabled:opacity-60"
          >
            <Trash2 className="h-4 w-4 text-cyan-400" />
            Flush DNS
          </button>

          <button
            onClick={handleRestoreDhcp}
            disabled={applying !== null}
            className="inline-flex items-center gap-1.5 rounded-lg border border-slate-700 bg-slate-800/80 px-3 py-2 text-sm font-medium text-slate-200 transition hover:border-amber-500/60 disabled:opacity-60"
          >
            <RotateCcw className="h-4 w-4 text-amber-400" />
            Reset ke DHCP
          </button>

          <button
            onClick={runBench}
            disabled={benchmarking}
            className="inline-flex items-center gap-1.5 rounded-lg bg-cyan-500 px-4 py-2 text-sm font-semibold text-slate-950 transition hover:bg-cyan-400 disabled:opacity-60"
          >
            <RefreshCw className={`h-4 w-4 ${benchmarking ? "animate-spin" : ""}`} />
            {benchmarking ? "Menguji..." : "Uji Ulang DNS"}
          </button>
        </div>
      </div>

      {error && (
        <div className="flex items-start gap-3 rounded-xl border border-rose-500/30 bg-rose-500/10 p-4 text-sm text-rose-200">
          <AlertTriangle className="mt-0.5 h-5 w-5 shrink-0 text-rose-400" />
          <p>{error}</p>
        </div>
      )}

      {feedback && (
        <div
          className={`flex items-start gap-3 rounded-xl border p-4 text-sm ${
            feedback.ok
              ? "border-emerald-500/40 bg-emerald-500/10 text-emerald-200"
              : "border-amber-500/40 bg-amber-500/10 text-amber-200"
          }`}
        >
          {feedback.ok ? (
            <CheckCircle2 className="mt-0.5 h-5 w-5 shrink-0 text-emerald-400" />
          ) : (
            <AlertTriangle className="mt-0.5 h-5 w-5 shrink-0 text-amber-400" />
          )}
          <p>{feedback.message}</p>
        </div>
      )}

      {/* DNS Benchmark List */}
      <div className="space-y-3">
        {items.map((item) => {
          const pct =
            item.latencyMs != null
              ? Math.max(8, Math.min(100, (item.latencyMs / maxLatency) * 100))
              : 0;
          return (
            <div
              key={item.primary}
              className={`rounded-xl border p-4 transition ${
                item.isFastest
                  ? "border-emerald-500/60 bg-slate-900/90"
                  : "border-slate-800 bg-slate-900/70"
              }`}
            >
              <div className="flex flex-wrap items-center justify-between gap-4">
                <div className="min-w-[200px] flex-1">
                  <div className="flex items-center gap-2">
                    <Zap
                      className={`h-4 w-4 ${
                        item.isFastest ? "text-emerald-400" : "text-slate-400"
                      }`}
                    />
                    <span className="font-semibold text-white">{item.name}</span>
                    {item.isFastest && (
                      <span className="rounded-full bg-emerald-500/20 px-2 py-0.5 text-[10px] font-bold text-emerald-300">
                        TERCEPAT
                      </span>
                    )}
                  </div>
                  <p className="mt-0.5 text-xs text-slate-400">
                    {item.primary} / {item.secondary} · {item.description}
                  </p>
                </div>

                <div className="flex items-center gap-4">
                  <div className="w-28 text-right">
                    <div
                      className={`text-xl font-bold tabular-nums ${
                        !item.reachable
                          ? "text-rose-400"
                          : item.isFastest
                          ? "text-emerald-400"
                          : "text-white"
                      }`}
                    >
                      {item.latencyMs != null ? `${item.latencyMs} ms` : "Timeout"}
                    </div>
                  </div>

                  <button
                    onClick={() => handleApply(item)}
                    disabled={!item.reachable || applying !== null}
                    className={`rounded-lg px-3.5 py-2 text-xs font-semibold transition disabled:opacity-50 ${
                      item.isFastest
                        ? "bg-emerald-500 text-slate-950 hover:bg-emerald-400"
                        : "border border-slate-700 bg-slate-800 text-slate-200 hover:border-cyan-500/60"
                    }`}
                  >
                    {applying === item.primary ? "Menerapkan..." : "Terapkan DNS"}
                  </button>
                </div>
              </div>

              <div className="mt-3 h-1.5 w-full overflow-hidden rounded-full bg-slate-800">
                <div
                  className={`h-full rounded-full ${
                    item.isFastest ? "bg-emerald-400" : item.reachable ? "bg-cyan-500" : "bg-rose-500/50"
                  }`}
                  style={{ width: `${pct}%` }}
                />
              </div>
            </div>
          );
        })}
      </div>

      <div className="rounded-xl border border-slate-800 bg-slate-900/50 p-4 text-xs text-slate-400">
        <strong className="text-slate-200">Catatan:</strong> saat menekan{" "}
        <em>Terapkan DNS</em> atau <em>Reset ke DHCP</em>, Windows akan memunculkan dialog{" "}
        <strong>Administrator (UAC)</strong> karena perubahan alamat DNS adapter memerlukan hak akses sistem.
        Jika ingin kembali ke pengaturan awal router, cukup klik <strong>Reset ke DHCP</strong>.
      </div>
    </div>
  );
}
