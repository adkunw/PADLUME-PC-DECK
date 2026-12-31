# PADLUME — Roadmap & Checklist Pengembangan

Dokumen ini menjadi acuan detail dan *checklist* untuk seluruh tahapan pengembangan aplikasi **PADLUME (PC Control Panel)**.

---

## Fase 1 — PC Backend Core (Rust)
**Tujuan:** Membangun fondasi server lokal di Windows yang ringan, berjalan di *System Tray*, dan siap melayani Web UI maupun Android Client.

- [x] **1.1. Setup Project Rust (`padlume-pc`)**
  - Inisialisasi Cargo workspace/package dengan `tokio`, `axum`, `serde`, `serde_json`, `tray-icon`, `tao`.
- [x] **1.2. System Tray & Lifecycle**
  - Menampilkan ikon PADLUME di Windows System Tray.
  - Menu klik kanan: *Open Configurator (Browser)*, *Copy Connection URL / IP*, *Restart ADB Reverse*, *Exit*.
- [x] **1.3. HTTP & WebSocket Server (`axum`)**
  - Serve file statis Web UI pada `http://127.0.0.1:PORT` (dan `0.0.0.0:PORT` untuk akses LAN).
  - Endpoint WebSocket `/ws` untuk komunikasi *real-time* dua arah dengan Android Client.
- [x] **1.4. Manajemen Konfigurasi (`layout.json`)**
  - Membaca dan menyimpan struktur grid & widget ke file `layout.json` lokal.
  - *Broadcast* otomatis ke semua client Android yang terhubung setiap kali `layout.json` diperbarui.
- [x] **1.5. Mode Koneksi USB (`adb reverse`)**
  - Utilitas untuk menjalankan `adb reverse tcp:PORT tcp:PORT` agar Android dapat terhubung lewat kabel USB ke `127.0.0.1:PORT`.

---

## Fase 2 — Web UI Configurator
**Tujuan:** Menyediakan antarmuka web lokal di browser PC untuk mengatur tata letak, ukuran, dan fungsi widget secara visual.

- [x] **2.1. Implementasi Brand Identity PADLUME**
  - Tema *Midnight Navy* (`#101B2D`), *Surface Navy* (`#192940`), aksen *Electric Turquoise* (`#03F1D8`), *Electric Blue* (`#0C85FC`), dan *Vivid Purple* (`#451DEC`).
  - Tipografi **Poppins** (judul), **Inter** (UI), **JetBrains Mono** (nilai teknis).
- [x] **2.2. Grid Editor (`GridStack.js`)**
  - Mendukung *drag-and-drop* untuk memindahkan posisi widget.
  - Mendukung *resize* ukuran widget (`1x1`, `2x1`, `1x2`, `2x2`, dll).
- [x] **2.3. Panel Konfigurasi Widget**
  - Tambah / hapus widget.
  - Pilih tipe widget: *Launch App*, *Global Hotkey*, *Audio Switcher*, *CPU Usage*, *CPU Temp*, *Drive R/W*, *Clock*, *Timer*.
  - Atur label, warna aksen, ikon, dan parameter aksi (misal: path `.exe`, kombinasi tombol).
- [x] **2.4. Sinkronisasi & Status Koneksi**
  - Tombol **Save & Sync** ke backend Rust (`POST /api/layout`).
  - Menampilkan alamat IP LAN & status koneksi Android.

---

## Fase 3 — Integrasi Fitur Windows
**Tujuan:** Menghubungkan perintah dari Android dengan aksi nyata di Windows serta mengumpulkan data telemetri hardware secara *real-time*.

- [x] **3.1. Shortcut & Macro**
  - **Launch App:** Menjalankan aplikasi/file Windows via `std::process::Command`.
  - **Global Hotkey:** Simulasi penekanan tombol/kombinasi keyboard via `enigo` / Win32 `SendInput`.
- [x] **3.2. Audio Output Device Switcher**
  - Mendeteksi daftar *audio playback devices* aktif di Windows.
  - Mengganti *Default Audio Output Device* dari perintah WebSocket.
- [x] **3.3. Hardware Monitoring (`sysinfo` & PDH/WMI)**
  - Membaca **CPU Usage (%)** secara berkala.
  - Membaca kecepatan **Drive Read / Write (MB/s)**.
- [x] **3.4. Integrasi HWiNFO Shared Memory**
  - Membaca *Memory-Mapped File* HWiNFO untuk mendapatkan **CPU Temperature (°C)** dan sensor tambahan dengan latensi minimal.
- [x] **3.5. Telemetry Broadcaster**
  - Mengirim paket JSON `telemetry` ke Android setiap ~1000ms melalui WebSocket.

---

## Fase 4 — Android 5.1 Client (Kotlin)
**Tujuan:** Membangun aplikasi Android ringan yang kompatibel dengan **Android 5.1 (API 22)** sebagai panel kontrol layar sentuh.

- [x] **4.1. Setup Project Android (`padlume-android`)**
  - Konfigurasi `minSdk = 22`, Kotlin, `OkHttp` untuk WebSocket, dan `Gson`/`org.json` untuk parsing JSON.
- [x] **4.2. Layar Koneksi & Auto-Reconnect**
  - Input IP:Port (mode Wi-Fi) atau tombol cepat `127.0.0.1:PORT` (mode USB `adb reverse`).
  - Mekanisme *auto-reconnect* jika koneksi terputus.
- [x] **4.3. Dynamic GridLayout Renderer**
  - Merender widget secara dinamis ke `GridLayout` sesuai koordinat `(x, y)` dan ukuran `(w, h)` dari `layout.json`.
  - Menerapkan palet warna dan tipografi PADLUME.
- [x] **4.4. Interaksi & Live Telemetry**
  - Mengirim pesan `action` ke PC saat tombol ditekan (dengan *visual feedback*).
  - Memperbarui tampilan widget sensor (CPU %, CPU Temp, Drive R/W) secara *real-time*.
- [x] **4.5. Mode Panel Dedicated**
  - Mengaktifkan *Immersive Fullscreen Mode* dan `FLAG_KEEP_SCREEN_ON`.

---

## Fase 5 — Integrasi, Asset Icon & Polishing
**Tujuan:** Menyempurnakan tampilan, aset branding, dan stabilitas aplikasi di kedua platform.

- [x] **5.1. Asset Icon Produksi**
  - Membuat `mipmap` icon untuk Android (`mdpi` hingga `xxxhdpi`).
  - Membuat `favicon` untuk Web UI (`favicon.png`).
- [ ] **5.2. Pengujian End-to-End**
  - Uji coba mode Wireless (Wi-Fi) dan Wired (USB `adb reverse`).
  - Uji coba seluruh fitur: shortcut, hotkey, audio switcher, CPU %, CPU Temp (HWiNFO), Drive R/W.
- [x] **5.3. Optimasi & Dokumentasi Akhir**
  - Memastikan penggunaan RAM di PC tetap ringan (< 50 MB).
  - Finalisasi README dan panduan penggunaan.
