# Workflow GitHub

## 1. Branching (trunk-based)
- `main`: selalu bisa di-build, diproteksi.
- Branch kerja berumur pendek: `<tipe>/T-xxx-deskripsi`, contoh `feat/T-301-global-hotkey`.
- Tipe: `feat`, `fix`, `chore`, `docs`, `refactor`, `test`.

## 2. Commit (Conventional Commits)
```
feat(hotkeys): daftarkan shortcut global per suara
fix(audio): cegah crash saat perangkat dicabut
```

## 3. Alur kerja
1. Buat Issue dari item `Task.md`.
2. Branch dari `main` terbaru.
3. Commit kecil dan jelas.
4. Buka Pull Request ke `main`.
5. CI hijau dan review selesai.
6. Squash merge, hapus branch.

Label: `P0`, `P1`, `P2`, `bug`, `audio`, `ui`, `hotkeys`. Milestone mengikuti M0–M6.

## 4. Proteksi `main`
Settings → Rules → Rulesets:
- Wajib lewat PR (minimal 1 approval; boleh 0 jika bekerja sendiri).
- Wajib status check `check` lolos.
- Larang force push dan penghapusan branch.

## 5. Template PR
Simpan sebagai `.github/pull_request_template.md`:
```markdown
## Ringkasan
Closes #

## Task / Fitur
T-xxx / F-xx

## Cara uji

## Checklist
- [ ] Sesuai design.md
- [ ] Lint, type check, test lolos
- [ ] Diuji di Windows
- [ ] Task.md diperbarui
```

## 6. CI: `.github/workflows/ci.yml`
Prasyarat di `package.json`: field `packageManager` (untuk pnpm) serta script `lint`, `format:check`, `typecheck`, `test`, dan `build`.

```yaml
name: CI
on:
  pull_request:
  push:
    branches: [main]

jobs:
  check:
    runs-on: windows-latest
    steps:
      - uses: actions/checkout@v4
      - uses: pnpm/action-setup@v4
      - uses: actions/setup-node@v4
        with:
          node-version: lts/*
          cache: pnpm
      - uses: dtolnay/rust-toolchain@stable
        with:
          components: rustfmt, clippy
      - uses: Swatinem/rust-cache@v2
        with:
          workspaces: src-tauri
      - run: pnpm install --frozen-lockfile
      - run: pnpm lint
      - run: pnpm format:check
      - run: pnpm typecheck
      - run: pnpm test
      - run: pnpm build
      - run: cargo fmt --manifest-path src-tauri/Cargo.toml --check
      - run: cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
      - run: cargo test --manifest-path src-tauri/Cargo.toml
```

## 7. Rilis: `.github/workflows/release.yml`
```yaml
name: Release
on:
  push:
    tags: ["v*"]

permissions:
  contents: write

jobs:
  release:
    runs-on: windows-latest
    steps:
      - uses: actions/checkout@v4
      - uses: pnpm/action-setup@v4
      - uses: actions/setup-node@v4
        with:
          node-version: lts/*
          cache: pnpm
      - uses: dtolnay/rust-toolchain@stable
      - uses: Swatinem/rust-cache@v2
        with:
          workspaces: src-tauri
      - run: pnpm install --frozen-lockfile
      - uses: tauri-apps/tauri-action@v0
        env:
          GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}
        with:
          tagName: ${{ github.ref_name }}
          releaseName: "Soundboard ${{ github.ref_name }}"
          releaseDraft: true
```

## 8. Langkah rilis
1. Samakan versi di `package.json`, `Cargo.toml`, dan `tauri.conf.json` (SemVer).
2. Perbarui `CHANGELOG.md`, merge lewat PR.
3. `git tag v0.1.0 && git push origin v0.1.0`
4. Uji installer dari draft release, lalu publish.

## 9. Dependabot: `.github/dependabot.yml`
```yaml
version: 2
updates:
  - package-ecosystem: npm
    directory: /
    schedule: { interval: weekly }
  - package-ecosystem: cargo
    directory: /src-tauri
    schedule: { interval: weekly }
  - package-ecosystem: github-actions
    directory: /
    schedule: { interval: weekly }
```
