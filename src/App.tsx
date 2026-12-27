import { useCallback, useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import {
  Activity,
  MapPin,
  Radar,
  ShieldAlert,
  ShieldCheck,
  Wifi,
  X,
  Zap,
} from "lucide-react";
import { getProviderMode, setProviderMode } from "./api";
import ChannelScanner from "./pages/ChannelScanner";
import NetworkOptimizer from "./pages/NetworkOptimizer";
import PositionAdvisor from "./pages/PositionAdvisor";
import SecurityMonitor from "./pages/SecurityMonitor";
import SignalMonitor from "./pages/SignalMonitor";
import type { ArpAlert, ProviderMode, SignalSample } from "./types";

type Tab = "monitor" | "channels" | "position" | "security" | "optimizer";

export default function App() {
  const [tab, setTab] = useState<Tab>("monitor");
  const [mode, setMode] = useState<ProviderMode>("native");
  const [latest, setLatest] = useState<SignalSample | null>(null);
  const [liveAlert, setLiveAlert] = useState<ArpAlert | null>(null);

  useEffect(() => {
    getProviderMode()
      .then(setMode)
      .catch(() => setMode("native"));
  }, []);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    if (typeof window !== "undefined" && "__TAURI_INTERNALS__" in window) {
      listen<ArpAlert>("arp-alert", (event) => {
        setLiveAlert(event.payload);
      })
        .then((fn) => {
          unlisten = fn;
        })
        .catch(() => {});
    }
    return () => {
      unlisten?.();
    };
  }, []);

  const toggleMode = async () => {
    const next: ProviderMode = mode === "native" ? "mock" : "native";
    try {
      const applied = await setProviderMode(next);
      setMode(applied);
    } catch {
      setMode(next);
    }
  };

  const handleLatest = useCallback((sample: SignalSample | null) => {
    setLatest(sample);
  }, []);

  const navItems: { id: Tab; label: string; icon: React.ReactNode }[] = [
    { id: "monitor", label: "Monitor Sinyal", icon: <Activity className="h-4 w-4" /> },
    { id: "channels", label: "Scan Channel", icon: <Radar className="h-4 w-4" /> },
    { id: "position", label: "Saran Posisi", icon: <MapPin className="h-4 w-4" /> },
    { id: "security", label: "Keamanan & LAN", icon: <ShieldCheck className="h-4 w-4" /> },
    { id: "optimizer", label: "Optimizer", icon: <Zap className="h-4 w-4" /> },
  ];

  return (
    <div className="flex h-full min-h-screen flex-col bg-[#0b1120] text-slate-100 md:flex-row">
      {/* Sidebar */}
      <aside className="flex w-full shrink-0 flex-col border-b border-slate-800/80 bg-slate-950/70 p-4 md:w-64 md:border-b-0 md:border-r">
        <div className="flex items-center gap-2.5 px-1">
          <div className="flex h-9 w-9 items-center justify-center rounded-xl bg-gradient-to-br from-cyan-400 to-blue-600 text-slate-950 shadow-lg shadow-cyan-500/20">
            <Wifi className="h-5 w-5" />
          </div>
          <div>
            <h1 className="text-base font-bold tracking-tight text-white">WifiPulse</h1>
            <p className="text-[11px] text-slate-400">Monitor &amp; Analyzer Wi-Fi</p>
          </div>
        </div>

        <nav className="mt-6 flex flex-row gap-1.5 overflow-x-auto md:flex-col">
          {navItems.map((item) => {
            const active = tab === item.id;
            return (
              <button
                key={item.id}
                onClick={() => setTab(item.id)}
                className={`flex shrink-0 items-center gap-2.5 rounded-lg px-3 py-2 text-sm font-medium transition ${
                  active
                    ? "bg-cyan-500/15 text-cyan-300 ring-1 ring-inset ring-cyan-500/30"
                    : "text-slate-400 hover:bg-slate-800/60 hover:text-slate-200"
                }`}
              >
                {item.icon}
                {item.label}
              </button>
            );
          })}
        </nav>

        <div className="mt-auto hidden space-y-3 pt-6 md:block">
          {/* Status badge */}
          <div className="rounded-lg border border-slate-800 bg-slate-900/70 p-3 text-xs">
            <div className="flex items-center justify-between text-slate-400">
              <span>Status</span>
              <span
                className={`inline-flex items-center gap-1.5 font-medium ${
                  latest ? "text-emerald-400" : "text-slate-500"
                }`}
              >
                <span
                  className={`h-2 w-2 rounded-full ${
                    latest ? "bg-emerald-400" : "bg-slate-600"
                  }`}
                />
                {latest ? "Terhubung" : "Menunggu"}
              </span>
            </div>
            {latest && (
              <div className="mt-1 truncate font-medium text-slate-200">
                {latest.connection.ssid}
              </div>
            )}
          </div>

          {/* Native / Mock switch */}
          <button
            onClick={toggleMode}
            className={`w-full rounded-lg border px-3 py-2 text-xs font-medium transition ${
              mode === "mock"
                ? "border-amber-500/40 bg-amber-500/10 text-amber-300 hover:bg-amber-500/20"
                : "border-slate-700 bg-slate-900 text-slate-300 hover:border-cyan-500/50"
            }`}
          >
            Sumber Data: {mode === "mock" ? "Simulasi (Mock)" : "Wi-Fi Asli (Windows)"}
          </button>
        </div>
      </aside>

      {/* Main content */}
      <main className="flex-1 overflow-y-auto p-5 md:p-7">
        <div className="mx-auto max-w-6xl space-y-4">
          {liveAlert && (
            <div className="flex items-start justify-between gap-3 rounded-xl border border-rose-500/50 bg-rose-500/15 p-4 text-sm text-rose-100">
              <div className="flex items-start gap-3">
                <ShieldAlert className="mt-0.5 h-5 w-5 shrink-0 text-rose-400" />
                <div>
                  <p className="font-semibold">{liveAlert.title}</p>
                  <p className="mt-0.5 text-xs text-rose-200/90">{liveAlert.detail}</p>
                </div>
              </div>
              <button
                onClick={() => setLiveAlert(null)}
                className="rounded p-1 text-rose-300 hover:bg-rose-500/20"
              >
                <X className="h-4 w-4" />
              </button>
            </div>
          )}

          {tab === "monitor" && (
            <SignalMonitor mode={mode} onLatestConnection={handleLatest} />
          )}
          {tab === "channels" && <ChannelScanner mode={mode} />}
          {tab === "position" && <PositionAdvisor />}
          {tab === "security" && <SecurityMonitor mode={mode} />}
          {tab === "optimizer" && <NetworkOptimizer mode={mode} />}
        </div>
      </main>
    </div>
  );
}
