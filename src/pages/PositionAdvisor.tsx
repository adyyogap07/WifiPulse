import { useEffect, useState } from "react";
import {
  AlertTriangle,
  Crown,
  MapPin,
  Play,
  Sparkles,
  Trash2,
} from "lucide-react";
import {
  clearSpots,
  deleteSpot,
  getSpotComparison,
  measureSpot,
} from "../api";
import { bandLabel, rssiColor, type SpotComparison } from "../types";

export default function PositionAdvisor() {
  const [label, setLabel] = useState("");
  const [durationSecs, setDurationSecs] = useState(6);
  const [measuring, setMeasuring] = useState(false);
  const [comparison, setComparison] = useState<SpotComparison>({
    bestSpotId: null,
    spots: [],
    advice: [],
  });
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    getSpotComparison()
      .then(setComparison)
      .catch((err) => setError(String(err)));
  }, []);

  const handleMeasure = async (e: React.FormEvent) => {
    e.preventDefault();
    const trimmed = label.trim();
    if (!trimmed) {
      setError("Masukkan nama lokasi terlebih dahulu (misal: Meja Kerja).");
      return;
    }

    setMeasuring(true);
    setError(null);
    try {
      const updated = await measureSpot(trimmed, durationSecs);
      setComparison(updated);
      setLabel("");
    } catch (err) {
      setError(typeof err === "string" ? err : String(err));
    } finally {
      setMeasuring(false);
    }
  };

  const handleDelete = async (id: string) => {
    const updated = await deleteSpot(id);
    setComparison(updated);
  };

  const handleClear = async () => {
    const updated = await clearSpots();
    setComparison(updated);
  };

  return (
    <div className="space-y-5">
      <div>
        <h2 className="text-xl font-semibold text-white">Saran Posisi Terbaik (Walk &amp; Measure)</h2>
        <p className="text-sm text-slate-400">
          Ukur beberapa titik di rumah atau kamar untuk menemukan lokasi dengan sinyal terkuat dan paling stabil.
        </p>
      </div>

      {/* Measure Form */}
      <form
        onSubmit={handleMeasure}
        className="flex flex-wrap items-end gap-3 rounded-xl border border-slate-800 bg-slate-900/70 p-4"
      >
        <div className="min-w-[220px] flex-1">
          <label className="mb-1.5 block text-xs font-medium text-slate-300">
            Nama Lokasi / Titik Pengukuran
          </label>
          <input
            type="text"
            value={label}
            onChange={(e) => setLabel(e.target.value)}
            placeholder="Contoh: Meja Kerja, Dekat Jendela, Kamar..."
            disabled={measuring}
            className="w-full rounded-lg border border-slate-700 bg-slate-950/60 px-3 py-2 text-sm text-white placeholder-slate-500 focus:border-cyan-500 focus:outline-none disabled:opacity-60"
          />
        </div>

        <div className="w-40">
          <label className="mb-1.5 block text-xs font-medium text-slate-300">
            Jumlah Sampel
          </label>
          <select
            value={durationSecs}
            onChange={(e) => setDurationSecs(Number(e.target.value))}
            disabled={measuring}
            className="w-full rounded-lg border border-slate-700 bg-slate-950/60 px-3 py-2 text-sm text-slate-200 focus:border-cyan-500 focus:outline-none disabled:opacity-60"
          >
            <option value={4}>Cepat (4 sampel)</option>
            <option value={6}>Standar (6 sampel)</option>
            <option value={10}>Akurat (10 sampel)</option>
          </select>
        </div>

        <button
          type="submit"
          disabled={measuring}
          className="inline-flex items-center gap-2 rounded-lg bg-emerald-500 px-4 py-2 text-sm font-semibold text-slate-950 transition hover:bg-emerald-400 disabled:opacity-60"
        >
          <Play className="h-4 w-4" />
          {measuring ? "Mengukur..." : "Ukur Titik Ini"}
        </button>

        {comparison.spots.length > 0 && (
          <button
            type="button"
            onClick={handleClear}
            disabled={measuring}
            className="inline-flex items-center gap-1.5 rounded-lg border border-slate-700 px-3 py-2 text-sm text-slate-300 transition hover:border-rose-500/60 hover:text-rose-300"
          >
            <Trash2 className="h-4 w-4" />
            Hapus Semua
          </button>
        )}
      </form>

      {error && (
        <div className="flex items-start gap-3 rounded-xl border border-amber-500/30 bg-amber-500/10 p-4 text-sm text-amber-200">
          <AlertTriangle className="mt-0.5 h-5 w-5 shrink-0 text-amber-400" />
          <p>{error}</p>
        </div>
      )}

      {/* Overall Recommendation */}
      {comparison.advice.length > 0 && (
        <div className="rounded-xl border border-emerald-500/30 bg-emerald-500/10 p-4">
          <div className="mb-1.5 flex items-center gap-2 text-sm font-semibold text-emerald-300">
            <Sparkles className="h-4 w-4" />
            Kesimpulan &amp; Rekomendasi
          </div>
          <ul className="space-y-1 text-sm text-emerald-100/90">
            {comparison.advice.map((line, i) => (
              <li key={i}>• {line}</li>
            ))}
          </ul>
        </div>
      )}

      {/* Spots Ranking */}
      <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
        {comparison.spots.map((spot, idx) => {
          const isBest = spot.id === comparison.bestSpotId;
          return (
            <div
              key={spot.id}
              className={`rounded-xl border p-4 transition ${
                isBest
                  ? "border-emerald-500/60 bg-slate-900/90 shadow-lg shadow-emerald-500/5"
                  : "border-slate-800 bg-slate-900/70"
              }`}
            >
              <div className="flex items-start justify-between gap-2">
                <div className="flex items-center gap-2">
                  <span
                    className={`flex h-7 w-7 items-center justify-center rounded-lg text-xs font-bold ${
                      isBest
                        ? "bg-emerald-500/20 text-emerald-300"
                        : "bg-slate-800 text-slate-300"
                    }`}
                  >
                    {isBest ? <Crown className="h-4 w-4" /> : `#${idx + 1}`}
                  </span>
                  <div>
                    <h3 className="font-semibold text-white">{spot.label}</h3>
                    <p className="text-xs text-slate-400">
                      {bandLabel(spot.band)} · Ch {spot.channel} · {spot.sampleCount} sampel
                    </p>
                  </div>
                </div>

                <div className="flex items-center gap-2">
                  <div className="text-right">
                    <div className="text-2xl font-bold tabular-nums text-white">
                      {spot.score}
                      <span className="text-xs font-normal text-slate-400">/100</span>
                    </div>
                    <div className="text-[11px] font-medium text-emerald-400">{spot.grade}</div>
                  </div>
                  <button
                    onClick={() => handleDelete(spot.id)}
                    className="rounded-md p-1.5 text-slate-500 transition hover:bg-slate-800 hover:text-rose-400"
                    title="Hapus titik ini"
                  >
                    <Trash2 className="h-4 w-4" />
                  </button>
                </div>
              </div>

              {/* Score bar */}
              <div className="mt-3 h-2 w-full overflow-hidden rounded-full bg-slate-800">
                <div
                  className={`h-full rounded-full transition-all ${
                    spot.score >= 80
                      ? "bg-emerald-400"
                      : spot.score >= 60
                      ? "bg-cyan-400"
                      : spot.score >= 45
                      ? "bg-amber-400"
                      : "bg-rose-400"
                  }`}
                  style={{ width: `${spot.score}%` }}
                />
              </div>

              {/* Stats */}
              <div className="mt-3 grid grid-cols-3 gap-2 rounded-lg bg-slate-950/60 p-2.5 text-center text-xs">
                <div>
                  <div className="text-slate-400">Rata-rata RSSI</div>
                  <div className={`mt-0.5 font-semibold tabular-nums ${rssiColor(spot.avgRssiDbm)}`}>
                    {spot.avgRssiDbm} dBm
                  </div>
                </div>
                <div>
                  <div className="text-slate-400">Stabilitas (±)</div>
                  <div className="mt-0.5 font-semibold tabular-nums text-slate-200">
                    {spot.rssiStddev} dB
                  </div>
                </div>
                <div>
                  <div className="text-slate-400">Ping / Loss</div>
                  <div className="mt-0.5 font-semibold tabular-nums text-slate-200">
                    {spot.avgPingMs != null ? `${spot.avgPingMs} ms` : "—"} / {spot.packetLossPct}%
                  </div>
                </div>
              </div>

              {spot.notes.length > 0 && (
                <ul className="mt-3 space-y-1 text-xs text-slate-400">
                  {spot.notes.map((n, i) => (
                    <li key={i} className="flex items-start gap-1.5">
                      <MapPin className="mt-0.5 h-3.5 w-3.5 shrink-0 text-slate-500" />
                      <span>{n}</span>
                    </li>
                  ))}
                </ul>
              )}
            </div>
          );
        })}
      </div>
    </div>
  );
}
