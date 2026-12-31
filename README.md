# PADLUME — PC Control Panel

**PADLUME** adalah aplikasi *PC Control Panel & Hardware Monitoring* yang mengubah smartphone **Android 5.1+** menjadi panel kontrol layar sentuh untuk **Windows**.

## Fitur Utama
* **Shortcut & Global Hotkey:** Jalankan aplikasi atau kirim kombinasi tombol keyboard (`Ctrl+Shift+M`, Media Keys, dll).
* **Audio Output Switcher:** Ganti *Default Audio Output Device* Windows (mendukung `SoundVolumeView.exe`).
* **Real-time Hardware Monitoring:** CPU Usage (%), Drive Read/Write (MB/s), dan CPU Temperature (°C) via **HWiNFO Shared Memory**.
* **Web UI Configurator:** Atur posisi (*drag-and-drop*) dan ukuran widget (`1x1`, `2x1`, `2x2`, dll) langsung dari browser PC.
* **Dual Connection:** Mendukung **Wireless (Wi-Fi LAN)** dan **Wired (USB `adb reverse`)**.

## Struktur Proyek
* `padlume-pc/` — Backend Rust (`axum`, `tray-icon`, `sysinfo`, `enigo`, `windows-rs`) + Web UI (`GridStack.js`).
* `padlume-android/` — Aplikasi Android Kotlin (`minSdk = 22`, `OkHttp`, `GridLayout`).
* `branding/` — Aset logo dan banner PADLUME.
* `PRD.md`, `BRAND_PRD.md`, `ROADMAP.md`, `ACTIVITY_LOG.md` — Dokumentasi proyek.

## Cara Menjalankan
1. **PC Backend:**
   ```powershell
   cd padlume-pc
   cargo run --release
   ```
   Klik kanan ikon **PADLUME** di Windows System Tray → **Open Configurator (Browser)** (`http://127.0.0.1:9527`).
2. **CPU Temperature (Opsional):**
   Jalankan **HWiNFO** dengan opsi *Shared Memory Support* aktif.
3. **Android Client:**
   Buka `padlume-android/` di Android Studio, build/install ke HP Android 5.1+, lalu hubungkan via **Wi-Fi** (masukkan IP LAN PC) atau **USB** (klik **Setup USB (ADB Reverse)** di PC lalu tekan **USB** di Android).
