import { useCallback, useEffect, useState } from "react";
import {
  AlertTriangle,
  CheckCircle2,
  Laptop,
  Radar,
  RefreshCw,
  Router,
  ShieldAlert,
  ShieldCheck,
} from "lucide-react";
import {
  getAutoProtectSettings,
  resetGatewayBaseline,
  scanLanSecurity,
  setAutoProtectSettings,
} from "../api";
import type {
  AutoProtectSettings,
  ProviderMode,
  SecurityReport,
  SecurityStatus,
} from "../types";

interface SecurityMonitorProps {
  mode: ProviderMode;
}

function statusMeta(status: SecurityStatus) {
  switch (status) {
    case "aman":
      return {
        label: "AMAN",
        box: "border-emerald-500/40 bg-emerald-500/10 text-emerald-200",
        badge: "bg-emerald-500/20 text-emerald-300",
        icon: <ShieldCheck className="h-6 w-6 text-emerald-400" />,
      };
    case "peringatan":
      return {
        label: "PERINGATAN",
        box: "border-amber-500/40 bg-amber-500/10 text-amber-200",
        badge: "bg-amber-500/20 text-amber-300",
        icon: <AlertTriangle className="h-6 w-6 text-amber-400" />,
      };
    case "bahaya":
      return {
        label: "BAHAYA — INDIKASI ARP SPOOFING",
        box: "border-rose-500/50 bg-rose-500/15 text-rose-200",
        badge: "bg-rose-500/25 text-rose-300",
        icon: <ShieldAlert className="h-6 w-6 text-rose-400" />,
      };
  }
}

export default function SecurityMonitor({ mode }: SecurityMonitorProps) {
  const [report, setReport] = useState<SecurityReport | null>(null);
  const [loading, setLoading] = useState(false);
  const [sweeping, setSweeping] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [autoProtect, setAutoProtect] = useState<AutoProtectSettings>({
    enabled: true,
    intervalSecs: 15,
  });

  useEffect(() => {
    getAutoProtectSettings()
      .then(setAutoProtect)
      .catch(() => {});
  }, []);

  const updateAutoProtect = async (next: AutoProtectSettings) => {
    setAutoProtect(next);
    try {
      const saved = await setAutoProtectSettings(next);
      setAutoProtect(saved);
    } catch {
      // ignore if outside Tauri
    }
  };

  const runScan = useCallback(async (activeSweep: boolean) => {
    setError(null);
    if (activeSweep) {
      setSweeping(true);
    } else {
      setLoading(true);
    }
    try {
      const data = await scanLanSecurity(activeSweep);
      setReport(data);
    } catch (err) {
      setError(typeof err === "string" ? err : String(err));
    } finally {
      setLoading(false);
      setSweeping(false);
    }
  }, []);

  useEffect(() => {
    runScan(false);
  }, [mode, runScan]);

  const handleResetBaseline = async () => {
    if (!report?.gatewayMac) return;
    try {
      await resetGatewayBaseline(report.gatewayMac);
      await runScan(false);
    } catch (err) {
      setError(typeof err === "string" ? err : String(err));
    }
  };

  const meta = report ? statusMeta(report.status) : null;

  return (
    <div className="space-y-5">
      {/* Header */}
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h2 className="text-xl font-semibold text-white">
            Keamanan LAN &amp; Detektor NetCut
          </h2>
          <p className="text-sm text-slate-400">
            Pantau perangkat yang terhubung di jaringan lokal dan deteksi anomali ARP spoofing.
          </p>
        </div>

        <div className="flex flex-wrap items-center gap-2">
          <button
            onClick={() => runScan(false)}
            disabled={loading || sweeping}
            className="inline-flex items-center gap-1.5 rounded-lg border border-slate-700 bg-slate-800/80 px-3.5 py-2 text-sm font-medium text-slate-200 transition hover:border-cyan-500/60 hover:text-white disabled:opacity-60"
          >
            <RefreshCw className={`h-4 w-4 ${loading ? "animate-spin" : ""}`} />
            Scan Cepat (ARP)
          </button>

          <button
            onClick={() => runScan(true)}
            disabled={loading || sweeping}
            className="inline-flex items-center gap-1.5 rounded-lg bg-cyan-500 px-4 py-2 text-sm font-semibold text-slate-950 transition hover:bg-cyan-400 disabled:opacity-60"
          >
            <Radar className={`h-4 w-4 ${sweeping ? "animate-spin" : ""}`} />
            {sweeping ? "Menyapu Subnet..." : "Scan Penuh /24"}
          </button>
        </div>
      </div>

      {error && (
        <div className="flex items-start gap-3 rounded-xl border border-rose-500/30 bg-rose-500/10 p-4 text-sm text-rose-200">
          <AlertTriangle className="mt-0.5 h-5 w-5 shrink-0 text-rose-400" />
          <p>{error}</p>
        </div>
      )}

      {/* Auto-Protect Background Monitor */}
      <div className="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-slate-800 bg-slate-900/70 px-4 py-3">
        <div className="flex items-center gap-3">
          <ShieldCheck
            className={`h-5 w-5 ${autoProtect.enabled ? "text-emerald-400" : "text-slate-500"}`}
          />
          <div>
            <p className="text-sm font-medium text-white">
              Proteksi Otomatis (Background Alert)
            </p>
            <p className="text-xs text-slate-400">
              Pantau MAC gateway berkala &amp; kirim notifikasi Windows jika ada indikasi ARP spoofing / NetCut.
            </p>
          </div>
        </div>

        <div className="flex items-center gap-2.5">
          <select
            value={autoProtect.intervalSecs}
            onChange={(e) =>
              updateAutoProtect({
                ...autoProtect,
                intervalSecs: Number(e.target.value),
              })
            }
            disabled={!autoProtect.enabled}
            className="rounded-lg border border-slate-700 bg-slate-800/80 px-2.5 py-1.5 text-xs text-slate-200 focus:border-cyan-500 focus:outline-none disabled:opacity-50"
          >
            <option value={10}>Tiap 10 dtk</option>
            <option value={15}>Tiap 15 dtk</option>
            <option value={30}>Tiap 30 dtk</option>
            <option value={60}>Tiap 60 dtk</option>
          </select>

          <button
            onClick={() =>
              updateAutoProtect({
                ...autoProtect,
                enabled: !autoProtect.enabled,
              })
            }
            className={`rounded-lg px-3 py-1.5 text-xs font-semibold transition ${
              autoProtect.enabled
                ? "bg-emerald-500/20 text-emerald-300 ring-1 ring-inset ring-emerald-500/40 hover:bg-emerald-500/30"
                : "bg-slate-800 text-slate-400 hover:text-slate-200"
            }`}
          >
            {autoProtect.enabled ? "Aktif" : "Nonaktif"}
          </button>
        </div>
      </div>

      {report && meta && (
        <>
          {/* Security Status Banner */}
          <div className={`rounded-xl border p-4 ${meta.box}`}>
            <div className="flex flex-wrap items-start justify-between gap-4">
              <div className="flex items-start gap-3">
                <div className="mt-0.5 shrink-0">{meta.icon}</div>
                <div>
                  <div className="flex flex-wrap items-center gap-2">
                    <span className={`rounded-full px-2.5 py-0.5 text-xs font-bold ${meta.badge}`}>
                      {meta.label}
                    </span>
                    {report.isMock && (
                      <span className="rounded bg-amber-500/20 px-2 py-0.5 text-[10px] font-semibold text-amber-300">
                        SIMULASI
                      </span>
                    )}
                  </div>
                  <div className="mt-2 grid grid-cols-1 gap-x-6 gap-y-1 text-xs sm:grid-cols-3">
                    <div>
                      <span className="opacity-70">Gateway IP:</span>{" "}
                      <span className="font-mono font-semibold">{report.gatewayIp ?? "—"}</span>
                    </div>
                    <div>
                      <span className="opacity-70">MAC Saat Ini:</span>{" "}
                      <span className="font-mono font-semibold">{report.gatewayMac ?? "—"}</span>
                    </div>
                    <div>
                      <span className="opacity-70">Baseline MAC:</span>{" "}
                      <span className="font-mono font-semibold">
                        {report.baselineGatewayMac ?? "—"}
                      </span>
                    </div>
                  </div>
                </div>
              </div>

              {report.gatewayMac && (
                <button
                  onClick={handleResetBaseline}
                  className="rounded-lg border border-white/20 bg-slate-950/40 px-3 py-1.5 text-xs font-medium text-white transition hover:bg-slate-950/70"
                  title="Simpan MAC gateway saat ini sebagai acuan aman"
                >
                  Reset Baseline
                </button>
              )}
            </div>
          </div>

          {/* Alerts */}
          {report.alerts.length > 0 && (
            <div className="space-y-2.5">
              {report.alerts.map((alert, idx) => (
                <div
                  key={idx}
                  className={`flex items-start gap-3 rounded-xl border p-4 text-sm ${
                    alert.severity === "bahaya"
                      ? "border-rose-500/40 bg-rose-500/10 text-rose-100"
                      : "border-amber-500/40 bg-amber-500/10 text-amber-100"
                  }`}
                >
                  <ShieldAlert className="mt-0.5 h-5 w-5 shrink-0" />
                  <div>
                    <p className="font-semibold">{alert.title}</p>
                    <p className="mt-0.5 text-xs opacity-90">{alert.detail}</p>
                  </div>
                </div>
              ))}
            </div>
          )}

          {/* Advice */}
          <div className="rounded-xl border border-slate-800 bg-slate-900/70 p-4">
            <ul className="space-y-1.5 text-sm text-slate-300">
              {report.advice.map((line, i) => (
                <li key={i} className="flex items-start gap-2">
                  <CheckCircle2 className="mt-0.5 h-4 w-4 shrink-0 text-cyan-400" />
                  <span>{line}</span>
                </li>
              ))}
            </ul>
          </div>

          {/* Devices Table */}
          <div className="overflow-hidden rounded-xl border border-slate-800 bg-slate-900/70">
            <div className="flex items-center justify-between border-b border-slate-800 px-4 py-3">
              <h3 className="text-sm font-semibold text-white">
                Perangkat di Jaringan Lokal ({report.devices.length})
              </h3>
              <span className="text-xs text-slate-400">
                Terdeteksi via tabel ARP &amp; SendARP
              </span>
            </div>

            <div className="overflow-x-auto">
              <table className="w-full text-left text-sm">
                <thead className="bg-slate-800/50 text-xs uppercase text-slate-400">
                  <tr>
                    <th className="px-4 py-2.5">Perangkat / Vendor</th>
                    <th className="px-4 py-2.5">IP Address</th>
                    <th className="px-4 py-2.5">MAC Address</th>
                    <th className="px-4 py-2.5">Tipe Entri</th>
                  </tr>
                </thead>
                <tbody className="divide-y divide-slate-800/70">
                  {report.devices.length === 0 ? (
                    <tr>
                      <td colSpan={4} className="px-4 py-6 text-center text-slate-400">
                        Belum ada perangkat terdeteksi. Coba klik "Scan Penuh /24".
                      </td>
                    </tr>
                  ) : (
                    report.devices.map((dev) => (
                      <tr
                        key={`${dev.ip}-${dev.mac}`}
                        className={dev.isGateway ? "bg-cyan-500/10" : "hover:bg-slate-800/40"}
                      >
                        <td className="px-4 py-2.5 font-medium text-white">
                          <span className="inline-flex items-center gap-2">
                            {dev.isGateway ? (
                              <Router className="h-4 w-4 text-cyan-400" />
                            ) : (
                              <Laptop className="h-4 w-4 text-slate-400" />
                            )}
                            <span>{dev.vendor}</span>
                            {dev.isGateway && (
                              <span className="rounded bg-cyan-500/20 px-1.5 py-0.5 text-[10px] font-semibold text-cyan-300">
                                ROUTER
                              </span>
                            )}
                          </span>
                        </td>
                        <td className="px-4 py-2.5 font-mono text-xs text-slate-200">{dev.ip}</td>
                        <td className="px-4 py-2.5 font-mono text-xs text-slate-400">{dev.mac}</td>
                        <td className="px-4 py-2.5 text-xs capitalize text-slate-400">
                          {dev.entryType}
                        </td>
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
