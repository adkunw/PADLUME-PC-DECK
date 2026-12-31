# PADLUME — Activity & Development Log

Dokumen ini mencatat setiap instruksi/perintah dari pengguna serta tindakan yang dilakukan pada proyek, lengkap dengan informasi waktu, repositori, dan branch.

* **Repository Remote (SSH):** `git@github.com:adkunw/PADLUME-PC-DECK.git`
* **Workspace Lokal:** `e:\Proj\PC Deck`

---

## Timeline Aktivitas

### 2026-12-31

| Waktu (WIB) | Perintah / Instruksi Pengguna | Tindakan yang Dilakukan | File / Target | Repo & Branch |
| :--- | :--- | :--- | :--- | :--- |
| 15:40 | Diskusi awal konsep PC Deck dengan Android 5.1, pilihan web vs desktop, dan teknologi. | Memberikan analisis arsitektur: Desktop App (Background Service/Tray) + WebSocket (Wi-Fi & USB `adb reverse`) + Native Android 5.1 (Kotlin/XML). | - | - |
| 15:45 | Menentukan koneksi ganda (wireless & wired), menanyakan penggunaan **Rust** di sisi PC, target Windows, dan fitur utama (shortcut, ganti audio output, suhu & % CPU, drive R/W). | Memetakan stack Rust (`tokio`, `axum`, `tray-icon`, `sysinfo`, `enigo`, `windows-rs`) serta opsi pembacaan suhu CPU via HWiNFO Shared Memory. | - | - |
| 15:48 | Memilih Opsi B (System Tray + Browser Web UI) dengan fitur *drag-and-drop* & *resize* widget, serta menanyakan responsivitas HWiNFO vs built-in. | Menjelaskan keunggulan HWiNFO Shared Memory untuk latensi/akurasi dan arsitektur **GridStack.js** untuk *drag-and-drop* + *resize* widget. | - | - |
| 15:50 | Meminta pembuatan file PRD untuk proyek ini. | Membuat dokumen PRD teknis awal proyek. | `PRD.md` | Lokal (`e:\Proj\PC Deck`) |
| 16:08 | Memberikan PRD Brand Identity **PADLUME** beserta 2 gambar referensi (logo & banner). | Meninjau spesifikasi brand, palet warna, tipografi, dan aset PADLUME. | - | - |
| 16:10 | Meminta menyimpan PRD Brand Identity serta file logo dan icon. | Menyimpan `BRAND_PRD.md` dan menyalin aset logo/banner ke folder `branding/logo/`. | `BRAND_PRD.md`, `branding/logo/padlume-icon-light.jpg`, `branding/logo/padlume-banner-dark.jpg` | Lokal (`e:\Proj\PC Deck`) |
| 16:11 | Menanyakan pembagian fase pengerjaan proyek. | Merangkum rencana pengerjaan menjadi 5 Fase terstruktur. | - | - |
| 16:13 | Meminta dokumen detail & checklist per fase, setup remote GitHub via SSH (`adkunw/PADLUME-PC-DECK`), dan dokumen log aktivitas/command. | 1. Inisialisasi Git & set remote `origin` ke `git@github.com:adkunw/PADLUME-PC-DECK.git`.<br>2. Membuat dokumen roadmap & checklist 5 fase.<br>3. Membuat dokumen log aktivitas ini. | `ROADMAP.md`, `ACTIVITY_LOG.md`, `.git/config` | `origin` (`git@github.com:adkunw/PADLUME-PC-DECK.git`) |
| 16:15 | Meminta menjalankan **Fase 1**. | 1. Menginstal Rustup dan Visual Studio 2022 C++ Build Tools.<br>2. Membuat project `padlume-pc` (`Cargo.toml`, `main.rs`, `server.rs`, `layout.rs`, `adb.rs`, `tray.rs`, `web/index.html`).<br>3. Verifikasi kompilasi dengan `cargo check` (berhasil tanpa error). | `padlume-pc/*`, `ROADMAP.md` | `origin` (`master`) |
| 16:36 | Meminta melanjutkan **Fase 2**. | Membuat Web UI Configurator PADLUME (`index.html`, `styles.css`, `app.js`) dengan tema Midnight Navy, GridStack.js (*drag-and-drop* & *resize* widget), *Widget Inspector*, dan tombol *Save & Sync* / *ADB Reverse*. | `padlume-pc/web/*`, `ROADMAP.md` | `origin` (`master`) |
| 16:47 | Meminta menjalankan **Fase 3**. | Menambahkan `actions.rs` (Launch App, Global Hotkey `enigo`, Audio Switcher) dan `telemetry.rs` (CPU %, Drive R/W `sysinfo`, CPU Temp via HWiNFO Shared Memory `Global\HWiNFO_SENS_SM2`), serta memverifikasi dengan `cargo check` (berhasil tanpa error). | `padlume-pc/Cargo.toml`, `padlume-pc/src/actions.rs`, `padlume-pc/src/telemetry.rs`, `padlume-pc/src/server.rs`, `padlume-pc/src/main.rs`, `ROADMAP.md` | `origin` (`master`) |
| 16:49 | Meminta melanjutkan **Fase 4**. | Membuat project Android 5.1 (`padlume-android` dengan `minSdk = 22`): Gradle scripts, `AndroidManifest.xml`, `activity_main.xml`, dan `MainActivity.kt` (OkHttp WebSocket, auto-reconnect, dynamic `GridLayout` renderer, live telemetry, Immersive Fullscreen & `FLAG_KEEP_SCREEN_ON`). | `padlume-android/*`, `ROADMAP.md` | `origin` (`master`) |
| 16:51 | Meminta menjalankan **Fase 5** (Asset Icon & Dokumentasi). | Membuat Android `mipmap` icons (`mdpi`–`xxxhdpi`), Web `favicon.png`, `.gitignore`, dan `README.md`. | `padlume-android/app/src/main/res/mipmap-*`, `padlume-pc/web/favicon.png`, `.gitignore`, `README.md`, `ROADMAP.md` | `origin` (`master`) |
| 16:52 | Meminta commit & push ke GitHub serta rencana pengujian **5.2**. | Melakukan `git add`, `git commit`, dan `git push -u origin master` ke `git@github.com:adkunw/PADLUME-PC-DECK.git`. | Seluruh repositori | `origin` (`master`) |
| 21:12 | Meminta commit & push seluruh pembaruan. | Menyelesaikan seluruh fitur tambahan (Audio Switcher built-in, Volume Slider + sync, Audio Mute, Media Controls, Lock PC, Snippet, Font Size, Sparkline Graph, Clock Format, Target Drive, `padlume-sensors` LibreHardwareMonitor, OTA Self-Update, Wi-Fi stability) lalu `git commit` dan `git push origin master`. | Seluruh repositori | `origin` (`master`) |
