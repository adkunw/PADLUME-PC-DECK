# Product Requirements Document (PRD): PC Deck

## 1. Ringkasan Proyek
**PC Deck** adalah aplikasi *macro pad* dan *hardware monitor* berbasis layar sentuh yang memanfaatkan smartphone **Android 5.1 (Lollipop, API 22)** sebagai panel kontrol eksternal untuk PC **Windows**. Aplikasi ini terinspirasi dari perangkat seperti *G.Skill WigiDash* atau *Elgato Stream Deck*, dengan tampilan *grid* modular yang dapat dikustomisasi (ukuran dan posisi widget) melalui browser di PC.

---

## 2. Tujuan & Target Pengguna
* **Tujuan:** Memanfaatkan HP Android lama (Android 5.1) menjadi panel kontrol PC yang responsif untuk menjalankan shortcut, mengganti output audio, dan memantau kondisi hardware secara *real-time*.
* **Target Sistem Operasi:**
  * **PC:** Windows 10 / Windows 11 (64-bit).
  * **Mobile:** Android 5.1 (API Level 22) ke atas.

---

## 3. Arsitektur Sistem & Tech Stack

| Komponen | Teknologi | Keterangan |
| :--- | :--- | :--- |
| **PC Backend & Tray** | **Rust** (`tokio`, `axum`, `tray-icon`, `sysinfo`, `enigo`, `windows-rs`) | Berjalan di *background* (System Tray), melayani HTTP untuk Web UI dan WebSocket untuk komunikasi *real-time* dengan Android. |
| **Sensor Suhu PC** | **HWiNFO Shared Memory** | Rust membaca *Memory-Mapped File* dari HWiNFO untuk mendapatkan suhu CPU dan sensor hardware secara akurat & ringan. |
| **PC Config UI** | **Web UI** (HTML/CSS/JS + **GridStack.js**) | Diakses melalui browser lokal (`http://localhost:PORT`) untuk mengatur layout *drag-and-drop* dan *resize* widget. |
| **Android Client** | **Native Android** (**Kotlin + XML Views**, `minSdk = 22`) | Menggunakan `GridLayout` untuk merender widget sesuai konfigurasi dari PC, serta **OkHttp** untuk koneksi WebSocket. |

---

## 4. Konektivitas (PC ↔ Android)
Aplikasi mendukung dua mode koneksi yang dapat digunakan secara bergantian:
1. **Wireless (Wi-Fi / LAN):**
   * Server Rust *listen* pada `0.0.0.0:PORT`.
   * Android terhubung menggunakan IP lokal PC (atau *scan QR code* dari Web UI).
2. **Wired (USB via `adb reverse`):**
   * Menggunakan kabel USB untuk koneksi stabil dengan *latency* rendah sekaligus mengisi daya HP.
   * PC menjalankan `adb reverse tcp:PORT tcp:PORT` sehingga Android cukup terhubung ke `127.0.0.1:PORT`.

---

## 5. Fitur Utama

### 5.1. Shortcut & Macro (Prioritas Utama)
* **Launch Application:** Membuka aplikasi atau file tertentu di Windows (misal: OBS, Spotify, HWiNFO, Browser).
* **Global Hotkeys / Macro:** Mengirimkan kombinasi tombol keyboard ke Windows (misal: `Ctrl+Shift+M`, `Win+D`, Media Play/Pause, Volume Up/Down).

### 5.2. Audio Output Device Switcher
* Menampilkan daftar perangkat output audio yang aktif di Windows (misal: *Speakers*, *Headset*, *Monitor Audio*).
* Mengganti *Default Audio Output Device* langsung dari satu ketukan di layar Android.

### 5.3. Hardware Monitoring (*Real-Time*)
* **CPU Usage (%):** Persentase penggunaan CPU secara keseluruhan.
* **CPU Temperature (°C):** Suhu CPU (*CPU Package* / *Core*) yang dibaca dari HWiNFO Shared Memory.
* **Drive Read/Write (MB/s):** Kecepatan baca/tulis disk secara *real-time*.
* **Informasi Tambahan (Opsional):** Penggunaan RAM, *Clock Speed* CPU/Memory.

### 5.4. Widget Utilitas
* **Jam & Tanggal:** Tampilan jam digital dan tanggal.
* **Stopwatch / Timer:** Pengatur waktu sederhana dengan tombol *Start* dan *Reset*.

### 5.5. Layout & Widget Editor (Browser Web UI)
* **Grid System:** Mendukung *drag-and-drop* untuk memindahkan posisi widget.
* **Resizable Widget:** Mengatur ukuran tiap widget dalam satuan *grid* (contoh: `1x1`, `2x1`, `1x2`, `2x2`).
* **Konfigurasi Widget:** Mengatur label, ikon/warna, jenis aksi (shortcut/audio/sensor), dan target parameter.
* **Auto-Sync:** Perubahan yang disimpan di Web UI otomatis disimpan ke `layout.json` dan langsung dikirim (*broadcast*) ke Android via WebSocket.

---

## 6. Protokol Komunikasi & Struktur Data (Draft)

### 6.1. Format Layout (`layout.json`)
```json
{
  "grid": { "columns": 6, "rows": 4 },
  "widgets": [
    {
      "id": "w1",
      "type": "clock",
      "x": 0, "y": 0, "w": 2, "h": 1,
      "config": { "format": "24h" }
    },
    {
      "id": "w2",
      "type": "shortcut_app",
      "x": 2, "y": 0, "w": 1, "h": 1,
      "config": { "label": "OBS", "path": "C:\\Program Files\\obs-studio\\bin\\64bit\\obs64.exe" }
    },
    {
      "id": "w3",
      "type": "sensor_cpu_temp",
      "x": 0, "y": 1, "w": 1, "h": 1,
      "config": { "label": "CPU TEMP", "unit": "C" }
    }
  ]
}
```

### 6.2. Pesan WebSocket
* **PC → Android (`layout_update`):** Mengirim seluruh objek `layout.json` saat koneksi awal atau saat ada perubahan dari Web UI.
* **PC → Android (`telemetry`):** Mengirim data sensor berkala (tiap 1000ms):
  ```json
  {
    "type": "telemetry",
    "cpu_usage": 24.5,
    "cpu_temp": 49.0,
    "disk_read_mb": 12.4,
    "disk_write_mb": 3.1,
    "active_audio": "Headset (USB Audio)"
  }
  ```
* **Android → PC (`action`):** Mengirim perintah saat widget ditekan:
  ```json
  {
    "type": "action",
    "widget_id": "w2"
  }
  ```

---

## 7. Kebutuhan Non-Fungsional
* **Performa PC:** Konsumsi RAM aplikasi Rust di *background* diusahakan < 50 MB.
* **Android 5.1 Compatibility:**
  * Menggunakan *Immersive Fullscreen Mode* dan `FLAG_KEEP_SCREEN_ON` agar layar tetap menyala sebagai panel.
  * *Auto-reconnect* WebSocket jika koneksi Wi-Fi/USB sempat terputus.

---

## 8. Rencana Tahapan Pengembangan (Milestones)
1. **Fase 1 — PC Backend Core (Rust):** Setup project Rust, System Tray, `axum` HTTP/WebSocket server, dan pembacaan `layout.json`.
2. **Fase 2 — Web UI Configurator:** Membuat halaman HTML + GridStack.js untuk *drag-and-drop*, *resize*, dan simpan konfigurasi ke Rust.
3. **Fase 3 — Integrasi Fitur Windows:** Implementasi *launch app*, *hotkey*, *audio device switcher*, *CPU/Disk stats*, dan *HWiNFO shared memory*.
4. **Fase 4 — Android 5.1 Client:** Setup project Kotlin (`minSdk 22`), *WebSocket client* (OkHttp), *dynamic GridLayout renderer*, dan mode *fullscreen*.
5. **Fase 5 — Pengujian & Polishing:** Uji coba koneksi Wi-Fi dan USB (`adb reverse`), optimasi *latency*, serta perbaikan tampilan.
