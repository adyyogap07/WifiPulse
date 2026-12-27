# WifiPulse

Aplikasi desktop **Monitor, Analyzer, Keamanan LAN & Optimizer Wi-Fi** berbasis **Rust + Tauri v2 + React + TypeScript**.

WifiPulse membantu memantau kualitas sinyal Wi-Fi secara real-time, menganalisis kepadatan channel sekitar, mencari posisi ruangan dengan sinyal terbaik, memindai perangkat di jaringan lokal beserta deteksi **ARP spoofing / NetCut**, serta menguji dan menerapkan DNS tercepat.

> **Catatan teknis:** perangkat lunak tidak dapat menambah daya pancar radio fisik melebihi batas hardware/regulasi. WifiPulse berfokus pada **visibilitas, analisis, stabilitas, keamanan LAN, dan optimasi konfigurasi** yang benar-benar berdampak nyata pada koneksi.

---

## Fitur Utama

### 1. Monitor Sinyal Real-time
- Menampilkan metrik koneksi aktif: **SSID, BSSID, Band (2.4 / 5 / 6 GHz), Channel, Link Speed (Tx/Rx), RSSI (dBm), dan Kualitas (%)**.
- Grafik time-series langsung untuk kekuatan sinyal (**dBm**) dan latensi ping ke **router (gateway)** vs **internet (`1.1.1.1`)**.
- Kontrol interval polling (`1 / 1.5 / 3 / 5 detik`), jeda (*pause/resume*), dan reset grafik.

### 2. Scan Channel & Analisis Interferensi
- Memindai jaringan Wi-Fi sekitar pada band **2.4 GHz** dan **5 GHz**.
- Menghitung skor interferensi/overlap tiap channel (menyoroti channel non-overlapping **1, 6, 11** pada 2.4 GHz).
- Memberikan rekomendasi channel paling sepi untuk pengaturan router.

### 3. Saran Posisi Terbaik (*Walk & Measure*)
- Ukur beberapa titik lokasi (contoh: *Meja Kerja*, *Kamar Tidur*, *Dekat Jendela*).
- Menghitung **skor posisi (0–100)** berdasarkan rata-rata RSSI, stabilitas/fluktuasi sinyal, ping, dan packet loss.
- Membandingkan seluruh lokasi dan menandai titik terbaik secara otomatis.

### 4. Keamanan & LAN (Detektor NetCut / ARP Spoofing)
- **Scan Cepat (ARP Cache):** membaca tabel ARP Windows secara langsung lewat Win32 `GetIpNetTable` (tanpa hak Administrator).
- **Scan Penuh Subnet `/24`:** menyapu subnet gateway secara paralel memakai Win32 `SendARP` untuk menemukan perangkat yang sedang aktif.
- **Lookup Vendor (OUI):** mengenali merek perangkat populer (TP-Link, Apple, Xiaomi, Samsung, Huawei, ASUS, MikroTik, Ubiquiti, Espressif/IoT, Intel, Realtek, MediaTek, dll.).
- **Detektor ARP Spoofing / NetCut:** mendeteksi perubahan MAC gateway dari baseline yang dipercaya serta duplikasi MAC antar IP berbeda.
- **Proteksi Otomatis (Background Alert):** pemantauan berkala di background (`10 / 15 / 30 / 60 detik`) dengan **notifikasi desktop Windows** dan banner peringatan merah di dalam aplikasi.

### 5. Network Optimizer
- **DNS Benchmark nyata (UDP:53):** mengukur waktu respon langsung ke Cloudflare (`1.1.1.1`), Google DNS (`8.8.8.8`), Quad9 (`9.9.9.9`), AdGuard DNS (`94.140.14.14`), dan OpenDNS (`208.67.222.222`).
- **Terapkan DNS / Reset ke DHCP:** mengubah DNS adapter Wi-Fi aktif (melalui prompt UAC Administrator) atau mengembalikannya ke otomatis dari router.
- **Flush DNS:** membersihkan cache DNS Windows (`ipconfig /flushdns`).

### Fitur Pendukung
- **Simpan Data Lokal:** riwayat titik *Walk & Measure*, **baseline MAC gateway per SSID**, dan pengaturan proteksi otomatis disimpan di `%APPDATA%\WifiPulse\state.json`.
- **Mode Simulasi (Mock):** tombol **Sumber Data** di kiri bawah sidebar memungkinkan pengujian tampilan penuh tanpa tergantung adapter Wi-Fi aktif.

---

## Prasyarat

Sebelum menjalankan atau melakukan build dari source code di **Windows 10/11**, pastikan sudah terinstal:

1. **Git** — [git-scm.com](https://git-scm.com/)
2. **Node.js (v18+ disarankan)** & `npm` — [nodejs.org](https://nodejs.org/)
3. **Rust & Cargo** (melalui `rustup`) — [rustup.rs](https://rustup.rs/)
4. **Microsoft Edge WebView2 Runtime** (umumnya sudah terpasang di Windows 10/11)
5. **Toolchain C/C++ untuk linking Rust:**
   - Proyek ini menggunakan `rust-toolchain.toml` yang mem-pin toolchain **`1.100.1-x86_64-pc-windows-gnu`** (membutuhkan **MinGW-W64 `gcc`** di `PATH`, misalnya dari WinLibs).
   - Jika kamu memakai toolchain MSVC (`x86_64-pc-windows-msvc` dengan Visual Studio C++ Build Tools), sesuaikan atau hapus file `rust-toolchain.toml` lalu sesuaikan `crate-type` sesuai kebutuhan.

---

## Instalasi & Menjalankan (Dari Source Code)

### 1. Clone repository
```powershell
git clone https://github.com/adyyogap07/WifiPulse.git
cd WifiPulse
```

### 2. Install dependency frontend
```powershell
npm install
```

### 3. Jalankan mode development (Desktop App)
```powershell
npm run tauri dev
```
> **Penting:** tunggu sampai **jendela aplikasi desktop WifiPulse** terbuka otomatis. Jangan membuka `http://localhost:1420` langsung di browser biasa (Chrome/Edge), karena backend Rust/Tauri hanya terhubung di dalam jendela aplikasi desktop.

### 4. Build versi rilis (Installer / Executable)
```powershell
npm run tauri build
```
Hasil build binary dan installer akan tersedia di folder:
```text
target/release/bundle/
```

### 5. Menjalankan Unit Test (`wifi-core`)
```powershell
cargo test -p wifi-core
```

---

## Troubleshooting

- **Error `Cannot read properties of undefined (reading 'invoke')`:** artinya halaman dibuka di browser biasa (`localhost:1420`). Tutup tab browser tersebut dan jalankan `npm run tauri dev` lalu gunakan jendela desktop WifiPulse.
- **Daftar jaringan di tab *Scan Channel* hanya menampilkan 0–1 Wi-Fi:** di Windows 11, pemindaian BSSID sekitar membutuhkan izin **Location Services**. Aktifkan di `Settings → Privacy & security → Location`.
- **Gagal menerapkan DNS di tab *Optimizer*:** pastikan menyetujui dialog **Administrator (UAC)** saat Windows meminta izin.
- **Pindah jaringan Wi-Fi dan muncul status *BAHAYA*:** bila kamu memang baru berpindah router atau mengganti perangkat router, buka tab **Keamanan & LAN** lalu klik **Reset Baseline** agar MAC router baru disimpan sebagai acuan aman.

---

## Struktur Workspace

```text
WifiPulse/
├── crates/
│   └── wifi-core/        # Pure Rust core library (reusable untuk desktop & mobile nanti)
│       └── src/
│           ├── model.rs      # Data model lintas platform
│           ├── provider/     # Trait WifiProvider (Windows Native Wifi API + Mock)
│           ├── probe.rs      # Deteksi gateway & ICMP ping/jitter/loss
│           ├── analyzer.rs   # Skor interferensi & rekomendasi channel
│           ├── position.rs   # Penilaian lokasi Walk & Measure
│           ├── security.rs   # LAN device scanner (ARP/SendARP) & detektor ARP spoofing
│           └── optimizer.rs  # DNS benchmark (UDP:53), set DNS, flush DNS
├── src-tauri/            # Bridge Tauri v2, storage lokal, notifikasi, background monitor
│   └── src/
│       ├── commands.rs
│       ├── notify.rs
│       ├── storage.rs
│       └── lib.rs
└── src/                  # Frontend React + TypeScript + Tailwind CSS + Recharts
    ├── pages/
    │   ├── SignalMonitor.tsx
    │   ├── ChannelScanner.tsx
    │   ├── PositionAdvisor.tsx
    │   ├── SecurityMonitor.tsx
    │   └── NetworkOptimizer.tsx
    ├── api.ts
    ├── types.ts
    └── App.tsx
```

---

## Roadmap Berikutnya
- Dukungan backend native **macOS / Linux** pada `wifi-core`.
- Ekspansi ke **Mobile (Android)** menggunakan Tauri v2 Mobile dan core Rust yang sama.
- Ekspor laporan pengukuran sinyal & keamanan ke CSV/JSON.

## Lisensi
MIT
