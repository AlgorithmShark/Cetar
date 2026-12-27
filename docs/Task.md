# Task List

Kerjakan berurutan per milestone. Kode `F-xx` merujuk ke `PRD.md`.

## M0: Setup
- [x] T-001 Buat repository GitHub dan folder `docs/` berisi semua dokumen
- [x] T-002 Scaffold Tauri 2 + React + TypeScript + Vite dengan pnpm
- [x] T-003 Konfigurasi ESLint, Prettier, rustfmt, Clippy, Vitest
- [x] T-004 Pasang CI sesuai `Workflow(Github).md`
- [x] T-005 Ubah `design.md` menjadi token CSS
- [x] T-006 Buat komponen dasar: button, tile, slider, modal, input

**Selesai jika:** aplikasi kosong berjalan dan CI hijau.

## M1: Audio core
- [x] T-101 Spike: ukur latensi `rodio` dibanding `cpal` + `symphonia`, catat keputusan *(Keputusan: `cpal` + `symphonia` + `crossbeam-channel` + `ringbuf` agar callback audio 100% lock-free & zero-allocation)*
- [x] T-102 Spike: mixing mikrofon + klip ke VB-CABLE dan monitor *(Diimplementasikan lewat `VoiceMixer` + SPSC `HeapRb<f32>` dengan resampling linear)*
- [x] T-103 Daftar perangkat input/output (F-07)
- [x] T-104 Decode MP3, WAV, OGG, FLAC, M4A (F-02)
- [x] T-105 Cache klip hasil decode dengan batas memori
- [x] T-106 Play, stop, stop all (F-01, F-05)
- [x] T-107 Volume master dan per suara (F-06)
- [x] T-108 Event status playback ke frontend

**Selesai jika:** klip bisa diputar dari Rust dengan latensi sesuai target.

## M2: Pustaka dan UI
- [x] T-201 Model data dan penyimpanan JSON atomik (F-08)
- [x] T-202 Command: impor, ubah, hapus, urutkan (F-02, F-03)
- [x] T-203 Grid soundboard dan status diputar (F-01)
- [x] T-204 Impor lewat file picker dan drag-and-drop
- [x] T-205 Editor suara: nama, warna/ikon, volume
- [x] T-206 Halaman pengaturan perangkat
- [x] T-207 Empty state, loading, dan error state

**Selesai jika:** impor, putar, kelola, dan data bertahan setelah restart.

## M3: Shortcut
- [x] T-301 Integrasi `tauri-plugin-global-shortcut` di Rust (F-04)
- [x] T-302 UI perekam shortcut
- [x] T-303 Deteksi konflik dan error pendaftaran
- [x] T-304 Daftar ulang shortcut saat startup dan ganti profil
- [x] T-305 Shortcut Stop All (F-05)
- [ ] T-306 Uji saat game/aplikasi lain fokus, termasuk fullscreen *(butuh uji manual Windows)*

**Selesai jika:** MVP (semua P0) lengkap. Rilis `v0.1.0`.

## M4: Virtual mic
- [x] T-401 Deteksi VB-CABLE dan panduan setup (F-09)
- [x] T-402 Output ganda: monitor + virtual
- [x] T-403 Mix mikrofon dengan resampling (F-10)
- [x] T-404 Volume monitor dan virtual terpisah (F-11)
- [x] T-405 Tangani perangkat dicabut/dipasang
- [ ] T-406 Uji di Discord, OBS, Zoom, dan satu game *(butuh uji manual hardware/VB-CABLE)*

**Selesai jika:** lawan bicara mendengar mik dan soundboard dengan jelas. Rilis `v0.2.0`.

## M5: Fitur v1.0
- [x] T-501 Mode putar: restart, overlap, toggle, loop, hold (F-12)
- [x] T-502 Kategori, favorit, tag, pencarian (F-13)
- [x] T-503 Profil (F-14)
- [x] T-504 System tray (F-15)
- [x] T-505 Normalisasi volume (F-16)

## M6: Rilis v1.0
- [ ] T-601 Ukur metrik performa di PRD *(butuh pengukuran runtime di hardware target)*
- [x] T-602 Audit aksesibilitas dan kesesuaian desain *(audit FigCraft 0 high findings + WCAG AA + token CSS `design.md`)*
- [x] T-603 Audit permission, CSP, dan dependensi *(capabilities minimal, CSP ketat `default-src 'self'`, validasi path Rust)*
- [ ] T-604 Ikon, installer, dan code signing *(ikon `.png`/`.ico`, installer MSI 3.79 MiB & NSIS 2.61 MiB sudah berhasil di-build; tinggal code signing sebelum rilis publik)*
- [x] T-605 README, panduan pengguna, CHANGELOG
- [ ] T-606 Uji instalasi di mesin Windows bersih *(butuh uji manual)*
- [ ] T-607 Rilis `v1.0.0` *(menunggu PR, tag, dan rilis GitHub)*

## Backlog (P2)
- [ ] F-17 Trim dan fade
- [ ] F-18 Perekam
- [ ] F-19 Auto push-to-talk
- [ ] F-20 Impor/ekspor paket
- [ ] F-21 Remote HP
- [ ] F-22 Overlay pencarian
- [ ] F-23 Stream Deck / MIDI
