# CETAR // Desktop Soundboard

Aplikasi soundboard desktop untuk Windows 10/11 (Tauri 2 + Rust + React + TypeScript) yang memutar klip audio melalui klik atau shortcut global ke speaker/headphone (Monitor) sekaligus ke voice chat (Discord, OBS, Zoom, game) melalui virtual microphone (VB-CABLE).

- **Offline sepenuhnya**: tanpa akun, tanpa cloud, tanpa telemetri.
- **Audio core lock-free di Rust**: `cpal` + `symphonia` (MP3, WAV, OGG, FLAC, M4A), LRU clip cache (batas 128 MB), mixing real-time tanpa alokasi/mutex di callback audio, serta ring buffer SPSC untuk passthrough mikrofon.
- **Desain terminal-native**: mengikuti [docs/design.md](docs/design.md) — kanvas krem hangat (`#fdfcfc`), tinta nyaris hitam (`#201d1d`), tipografi 100% monospace, radius 4px, tanpa bayangan atau gradien.

## Fitur Utama (v1.0)

- Grid soundboard dengan indikator status putar, pencarian nama/`#tag`, tab kategori, dan favorit.
- Impor klip lewat file picker maupun drag-and-drop (file asli pengguna tidak pernah diubah/dihapus).
- 5 mode putar per suara: `Restart`, `Overlap`, `Toggle`, `Loop`, dan `Hold-to-Play`.
- Shortcut global per suara & `Stop All` (didaftarkan di Rust agar tetap bekerja saat game fokus), lengkap dengan deteksi konflik.
- Output ganda (`Monitor` + `Virtual Mic` VB-CABLE) dengan kontrol volume terpisah, tombol tes nada, normalisasi loudness non-destruktif (`-14 LUFS`), dan passthrough mikrofon (`Mic Mix`).
- Multi-profil board & shortcut, serta System Tray (minimize ke tray tanpa mematikan shortcut global).

## Panduan Setup Virtual Mic (VB-CABLE)

1. Pasang driver [VB-Audio Virtual Cable](https://vb-audio.com/Cable/).
2. Buka **Cetar → Settings → Audio & Virtual Mic**, klik `[↻] Rescan`.
3. Pilih **`CABLE Input (VB-Audio Virtual Cable)`** pada **Virtual Mic Output**.
4. Pilih headphone/speaker Anda pada **Monitor Output**.
5. Di Discord / OBS / Zoom / game, pilih **`CABLE Output (VB-Audio Virtual Cable)`** sebagai perangkat input mikrofon.
6. Aktifkan **Mic Mix** jika ingin menggabungkan suara mikrofon fisik Anda dengan soundboard.

## Pengembangan Lokal

```bash
pnpm install
pnpm lint
pnpm format:check
pnpm typecheck
pnpm test
pnpm build

cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml

pnpm tauri dev
```
