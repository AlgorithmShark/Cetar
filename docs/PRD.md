# PRD: Aplikasi Soundboard Desktop

Status: Draft v1.0 · 27 Desember 2026

## 1. Ringkasan
Aplikasi desktop untuk memutar klip suara lewat klik atau shortcut global, ke speaker/headphone pengguna sekaligus ke voice chat melalui virtual microphone.

**Stack:** Tauri 2, Rust (audio, hotkey, penyimpanan), React + TypeScript (UI).

## 2. Asumsi
- Target v1.0 adalah **Windows 10/11 64-bit**. macOS dan Linux menyusul.
- Virtual mic memakai driver pihak ketiga (VB-CABLE). Aplikasi tidak membuat driver sendiri.
- Aplikasi offline, tanpa akun, tanpa telemetri.
- Desain visual sepenuhnya mengikuti `docs/design.md`. Dokumen ini hanya mengatur fungsi.

## 3. Target pengguna
| Persona | Kebutuhan utama |
|---|---|
| Gamer | Shortcut bekerja saat game fokus, ringan, suara masuk voice chat |
| Streamer | Volume terpisah, stop all, suara tidak saling menabrak |
| Host rapat / podcast | Tombol besar, pencarian cepat, playback yang bisa diandalkan |

## 4. Tujuan dan metrik
| Tujuan | Target |
|---|---|
| Latensi tekan shortcut → suara (klip sudah di-cache) | < 50 ms |
| Waktu dari buka aplikasi sampai siap | < 2 detik |
| RAM saat idle dengan 100 klip | < 200 MB |
| Pengguna baru memutar suara pertama | < 1 menit |

Angka ini adalah target awal dan harus diverifikasi lewat pengukuran.

## 5. Fitur

### P0: wajib (MVP)
| ID | Fitur | Kriteria penerimaan |
|---|---|---|
| F-01 | Grid soundboard | Klik tile memutar suara; tile menunjukkan status sedang diputar |
| F-02 | Impor suara | File picker dan drag-and-drop; mendukung MP3, WAV, OGG, FLAC, M4A; file rusak ditolak dengan pesan jelas |
| F-03 | Kelola suara | Ubah nama, warna/ikon, urutan, hapus (dengan konfirmasi) |
| F-04 | Shortcut global | Tetap bekerja saat aplikasi tidak fokus; konflik ditolak dengan pesan; tersimpan setelah restart |
| F-05 | Stop All | Tombol dan shortcut khusus; semua suara berhenti |
| F-06 | Volume | Master dan per suara |
| F-07 | Pilih output | Pengguna memilih perangkat monitor (headphone/speaker) |
| F-08 | Persistensi | Pustaka dan pengaturan tersimpan lokal |

### P1: v1.0
| ID | Fitur | Kriteria penerimaan |
|---|---|---|
| F-09 | Virtual mic | Suara terkirim ke VB-CABLE dan monitor secara bersamaan; ada panduan setup |
| F-10 | Mix mikrofon | Suara mikrofon asli digabung dengan soundboard; bisa dimatikan |
| F-11 | Volume terpisah | Level monitor dan virtual mic diatur sendiri-sendiri |
| F-12 | Mode putar | Per suara: restart, overlap, toggle stop, loop, hold-to-play |
| F-13 | Kategori dan pencarian | Tab/folder, favorit, pencarian nama dan tag |
| F-14 | Profil | Beberapa set board dan shortcut yang bisa ditukar |
| F-15 | System tray | Minimize ke tray, shortcut tetap aktif |
| F-16 | Normalisasi volume | Klip disamakan kerasnya tanpa mengubah file asli |

### P2: setelah v1.0
| ID | Fitur |
|---|---|
| F-17 | Trim dan fade in/out (non-destruktif) |
| F-18 | Rekam suara dari mikrofon atau audio sistem |
| F-19 | Auto push-to-talk saat suara diputar |
| F-20 | Impor/ekspor paket soundboard (.zip) |
| F-21 | Remote dari HP lewat jaringan lokal (QR code) |
| F-22 | Overlay pencarian cepat |
| F-23 | Integrasi Stream Deck / MIDI |

### Di luar cakupan v1.0
Voice changer, marketplace suara, sinkronisasi cloud, aplikasi mobile, format WMA dan Opus.

## 6. Alur utama
1. **Pertama kali:** buka aplikasi → pilih output → impor suara → klik untuk tes.
2. **Set shortcut:** menu tile → Set Shortcut → tekan kombinasi → simpan.
3. **Voice chat:** pasang VB-CABLE → pilih "CABLE Input" sebagai output virtual di aplikasi → pilih "CABLE Output" sebagai mikrofon di Discord/game.

## 7. Arsitektur
```
React UI ── invoke / event ── Tauri commands
                                   │
          ┌────────────────┬───────┴────────┬──────────────┐
      Audio engine      Hotkey manager    Library       Settings
   (decode, cache, mix)  (global-shortcut)  (metadata)
          │
     ┌────┴─────┐
  Monitor    Virtual mic ◄── input mikrofon
```

- **Audio:** `cpal` untuk perangkat, `rodio` dan/atau `symphonia` untuk decode dan playback. Diputuskan lewat spike di M1.
- **Hotkey:** `tauri-plugin-global-shortcut`, didaftarkan dari sisi Rust agar tidak bergantung pada webview.
- **State UI:** Zustand.
- **Penyimpanan:** JSON berversi di app data directory, ditulis secara atomik. File audio disalin ke folder pustaka aplikasi.

## 8. Model data
```ts
type PlayMode = "restart" | "overlap" | "toggle" | "loop" | "hold";

interface Sound {
  id: string;
  name: string;
  fileName: string;      // relatif terhadap folder pustaka
  durationMs: number;
  volume: number;        // 0.0–1.0
  playMode: PlayMode;
  color?: string;
  icon?: string;
  tags: string[];
  favorite: boolean;
}

interface Profile {
  id: string;
  name: string;
  soundIds: string[];                 // urutan tile
  hotkeys: Record<string, string>;    // accelerator -> soundId
}

interface Settings {
  schemaVersion: number;
  activeProfileId: string;
  monitorDevice: string | null;
  virtualDevice: string | null;
  micDevice: string | null;
  masterVolume: number;
  virtualVolume: number;
  stopAllHotkey: string | null;
  minimizeToTray: boolean;
}
```

## 9. Kebutuhan non-fungsional
- **Keandalan:** perangkat audio dicabut tidak membuat crash; aplikasi beralih ke default dan memberi tahu.
- **Keamanan:** permission Tauri minimal, CSP ketat, path file divalidasi di Rust.
- **Privasi:** audio mikrofon tidak pernah disimpan atau dikirim kecuali pengguna merekam secara sengaja.
- **Aksesibilitas:** semua aksi bisa dilakukan dengan keyboard; kontras mengikuti WCAG AA.

## 10. Risiko
| Risiko | Mitigasi |
|---|---|
| Virtual mic butuh driver pihak ketiga | Deteksi otomatis dan panduan setup; aplikasi tetap berguna tanpanya |
| Latensi atau drift saat mixing mik | Spike awal di M1, ring buffer, resampling |
| Shortcut bentrok dengan game/aplikasi lain | Tangani error pendaftaran, sarankan kombinasi dengan modifier |
| Game berjalan sebagai admin atau anti-cheat memblokir input | Uji di game populer, dokumentasikan batasannya |
| Peringatan SmartScreen pada installer tanpa tanda tangan | Rencanakan code signing sebelum rilis publik |
