# Rules: Aturan Pengembangan

Berlaku untuk developer dan AI coding agent.

## 1. Urutan sumber kebenaran
1. `docs/PRD.md`: apa yang dibangun.
2. `docs/design.md`: bagaimana tampilannya.
3. `docs/Rules.md`: bagaimana cara membangunnya.
4. `docs/Task.md`: urutan pengerjaan.

Jika dokumen bertentangan atau tidak menjawab, tanyakan dulu. Jangan menebak.

## 2. Desain
- Baca `docs/design.md` sebelum membuat atau mengubah UI.
- Jika `design.md` tidak ada, hentikan pekerjaan UI dan minta filenya.
- Warna, font, spacing, radius, dan shadow hanya berasal dari token `design.md`. Tidak ada nilai hardcode di komponen.
- Komponen atau state yang tidak diatur di `design.md` ditanyakan dulu.

## 3. Struktur proyek
```
├── .github/workflows/
├── docs/
├── src/                  # React
│   ├── components/
│   ├── features/         # board, library, hotkeys, settings
│   ├── stores/
│   ├── lib/              # wrapper invoke, util
│   └── styles/           # token dari design.md
└── src-tauri/
    ├── capabilities/
    └── src/
        ├── audio/
        ├── hotkeys/
        ├── library/
        ├── settings/
        ├── commands.rs
        ├── error.rs
        └── lib.rs
```

## 4. Rust
- Tanpa `unwrap()`, `expect()`, atau `panic!` di kode produksi.
- Error memakai `thiserror`; command mengembalikan `Result<T, AppError>` yang bisa diserialisasi.
- Command Tauri tipis; logika ada di modul.
- Audio callback tidak boleh melakukan I/O, mengunci mutex, atau mengalokasi memori. Komunikasi lewat channel atau ring buffer.
- Decode dan akses file tidak boleh memblokir main thread.
- `unsafe` hanya dengan komentar `// SAFETY:` dan review.
- Wajib lolos `cargo fmt --check` dan `cargo clippy --all-targets -- -D warnings`.

## 5. React dan TypeScript
- TypeScript `strict`; tanpa `any`.
- Hanya functional component.
- Semua `invoke` lewat `src/lib/tauri.ts` dengan tipe eksplisit.
- State global di Zustand; state lokal di komponen.
- Frontend tidak memutar audio dan tidak menangani shortcut global. Keduanya tugas Rust.
- Setiap listener event Tauri di-unlisten saat unmount.
- Wajib lolos lint, format, dan type check.

## 6. Keamanan
- Aktifkan hanya permission yang dipakai di `capabilities/`.
- CSP ketat; tidak memuat script, font, atau aset dari internet.
- Validasi semua path dan input di sisi Rust; tolak path traversal.
- Impor zip: batasi ukuran dan cegah zip-slip.
- Tidak ada secret di repository.

## 7. Data
- Semua file data punya `schemaVersion`; perubahan skema wajib disertai migrasi.
- Tulis secara atomik (file sementara lalu rename) dan simpan satu backup.
- Jangan pernah mengubah atau menghapus file asli milik pengguna.

## 8. Testing
- Unit test Rust untuk library, settings, migrasi, validasi shortcut, dan mixing.
- Vitest + Testing Library untuk komponen dan store.
- Bug fix wajib disertai test yang gagal sebelum perbaikan, bila bisa diotomasi.
- Perangkat audio dan shortcut global diuji manual dengan checklist.

## 9. Dependensi
- Pakai versi stabil terbaru dan commit `Cargo.lock` serta `pnpm-lock.yaml`.
- Dependensi baru harus punya alasan di deskripsi PR dan lisensi yang kompatibel.

## 10. Aturan untuk AI agent
- Kerjakan satu task per branch.
- Jangan menambah fitur di luar PRD.
- Verifikasi API ke dokumentasi resmi; jangan mengarang nama fungsi atau crate.
- Jangan menyatakan selesai sebelum semua pengecekan dijalankan dan lolos. Laporkan yang belum diuji.
- Jangan force push atau commit langsung ke `main`.

## 11. Definition of Done
- [ ] Kriteria penerimaan di PRD terpenuhi.
- [ ] Sesuai `design.md`.
- [ ] Lint, format, type check, dan test lolos.
- [ ] Diuji manual di Windows.
- [ ] Dokumentasi diperbarui bila perlu.
- [ ] `Task.md` dicentang.
