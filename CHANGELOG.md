# Changelog

## [1.0.0] - 2026-12-27

### Added

- **M0 Setup**: Scaffold Tauri 2 + React + TypeScript + Vite + pnpm, ESLint strict, Prettier, Vitest, rustfmt, Clippy, GitHub Actions CI & Release workflows, Dependabot, PR template, CSS tokens dari `docs/design.md`, dan komponen UI dasar.
- **M1 Audio Core**: Enumerasi perangkat audio (`cpal`), decoder multi-format MP3/WAV/OGG/FLAC/M4A (`symphonia`), LRU clip cache berbatas memori, mixer real-time lock-free (`VoiceMixer`), play/stop/stop-all, volume master & per suara, serta event status playback ke frontend.
- **M2 Pustaka & UI**: Penyimpanan JSON atomik berversi (`schemaVersion: 1`) dengan backup `.bak`, validasi path anti-traversal, impor file picker & drag-and-drop, grid soundboard, editor suara, pengaturan perangkat, empty/loading/error state, serta konfirmasi hapus.
- **M3 Shortcut Global**: Integrasi `tauri-plugin-global-shortcut` di Rust, perekam shortcut di UI, deteksi konflik, re-sinkronisasi saat startup dan ganti profil, serta shortcut global `Stop All`.
- **M4 Virtual Mic**: Deteksi otomatis VB-CABLE dan panduan setup, output ganda (Monitor + Virtual Mic), mixing mikrofon lock-free lewat SPSC ring buffer dengan resampling linear, kontrol volume terpisah, serta fallback otomatis saat perangkat terputus.
- **M5 Fitur v1.0**: 5 mode putar (`restart`, `overlap`, `toggle`, `loop`, `hold`), kategori/tag/favorit/pencarian, multi-profil, System Tray (minimize ke tray), dan normalisasi loudness non-destruktif (`-14 LUFS`).
- **Desain FigCraft**: File desain lengkap (`docs/cetar-soundboard.figcraft`) dengan 37 variabel token, 6 component set, dan 5 layar desktop utama.
