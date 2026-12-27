# WifiPulse

Aplikasi desktop **Monitor, Analyzer, Keamanan LAN & Optimizer Wi-Fi** berbasis **Rust + Tauri v2 + React + TypeScript**.

> Catatan: Arsitektur memisahkan logika inti ke dalam crate `crates/wifi-core` agar nantinya mudah dipakai ulang untuk platform lain (macOS, Linux, dan mobile Android/iOS).

## Fitur Utama
- **Monitor Sinyal Real-time:** grafik RSSI (dBm), kualitas sinyal (%), link speed (Tx/Rx), band/channel, serta latensi ping ke router (gateway) dan internet (`1.1.1.1`).
- **Scan Channel & Interferensi:** memindai AP sekitar (2.4 GHz & 5 GHz), skor kepadatan/overlap channel (highlight channel 1, 6, 11 di 2.4 GHz), dan rekomendasi channel paling sepi.
- **Saran Posisi Terbaik (*Walk & Measure*):** ukur beberapa titik ruangan, hitung skor komposit 0–100 (RSSI, stabilitas, ping, packet loss), dan simpan riwayat ke penyimpanan lokal.
- **Keamanan & LAN (Detektor NetCut / ARP Spoofing):**
  - Scan cepat tabel ARP (`GetIpNetTable`) & scan penuh subnet `/24` (`SendARP` paralel, tanpa admin).
  - Lookup vendor perangkat (OUI) populer.
  - Deteksi perubahan MAC gateway & duplikasi MAC antar IP.
  - **Proteksi Otomatis (Background Alert):** pemantauan berkala di background dengan notifikasi Windows & alert di dalam aplikasi.
- **Network Optimizer:** benchmark latensi DNS nyata (UDP:53) untuk Cloudflare, Google DNS, Quad9, AdGuard DNS, dan OpenDNS; terapkan DNS / reset ke DHCP (dengan prompt UAC); serta `Flush DNS`.
- **Simpan Data Lokal:** riwayat lokasi, baseline MAC gateway per SSID, dan pengaturan proteksi otomatis disimpan di `%APPDATA%\WifiPulse\state.json`.
- **Mode Simulasi (Mock):** toggle sumber data di sidebar kiri bawah untuk menguji UI tanpa adapter Wi-Fi aktif.

## Menjalankan Proyek (Windows)

Pastikan sudah terinstal **Node.js**, **Rust**, dan **WebView2**. Proyek ini juga menyertakan `rust-toolchain.toml` (`1.100.1-x86_64-pc-windows-gnu`).

```powershell
npm install
npm run tauri dev
```

Untuk build produksi:

```powershell
npm run build
npm run tauri build
```

Untuk menjalankan unit test core library:

```powershell
cargo test -p wifi-core
```

## Struktur Workspace

```text
wifi-analyzer/
├── crates/wifi-core/     # Pure Rust core library (Wi-Fi, probe, analyzer, security, optimizer)
├── src-tauri/            # Bridge Tauri v2, storage lokal, notifikasi, background monitor
└── src/                  # Frontend React + TypeScript + Tailwind + Recharts
```
