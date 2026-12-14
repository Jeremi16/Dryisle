# 01 — Setup fork, identitas, updater aman

Nama file berikut sudah dicocokkan dengan zickrian/isle (crate `crates/isle-windows`, binary `isle` dari `[[bin]] name = "isle"`).

## Langkah
1. **Upstream sebagai remote, bukan salinan file.** Repo Dryisle sudah berisi `plan/`, `LICENSE`, `README.md`.
   ```
   git remote add upstream https://github.com/zickrian/isle.git
   git fetch upstream
   git merge upstream/main --allow-unrelated-histories
   ```
   Kalau `README.md` / `LICENSE` bentrok: pakai README Dryisle, dan pindahkan README Isle ke `docs/isle-README.md`. LICENSE sama-sama GPL-3, pakai yang mana saja.
   Catat commit upstream yang di-merge di `CHANGELOG.md`.
2. **Workspace saja, jangan hapus file.** Di root `Cargo.toml`:
   - `members`: keluarkan `crates/isle-daemon`, `crates/isle-shelf`, `crates/isle-whisper`. Folder dan filenya tetap ada.
   - `default-members = ["crates/isle-assistant", "crates/isle-core", "crates/isle-windows"]`.
   - Periksa dulu `crates/isle-windows/Cargo.toml`: dependensinya hanya `isle-assistant` dan `isle-core`, jadi aman.
   - `gnome-extension/`, `tests/extension/` dan `data/*.service` dibiarkan; CI Dryisle tidak menjalankannya.
3. **Folder crate tidak di-rename.** `crates/isle-windows` tetap. Yang diganti cukup:
   - `[[bin]] name = "isle"` → `"dryisle"`.
   - `description` crate.
4. **Identitas** supaya bisa jalan berdampingan dengan Isle asli:
   - `src/win/identity.rs`: AppUserModelID, mutex single-instance, window class.
   - `src/win/paths.rs`: folder data/config (`%APPDATA%\Dryisle`, `%LOCALAPPDATA%\Dryisle`).
   - `src/win/agents/pipe.rs`, `src/win/agents/hook.rs`: nama named pipe dan command hook untuk Claude Code/Codex.
   - `src/package.rs`: `NAME` identity package → `Jeremi16.Dryisle`. Catatan: membaca notifikasi semua app butuh identity package MSIX yang **di-sign** (lihat komentar di `package.rs`). Build unsigned tetap jalan, tapi tanpa fitur itu; ini dicatat di README.
   - `src/report.rs` (`ISSUES`), `src/win/settings_window.rs` (link repo/issues), `src/lyrics.rs` (User-Agent): arahkan ke `github.com/Jeremi16/Dryisle`.
   - Icon/resource di `build.rs`.
5. **Updater dimatikan sejak awal** (sebelum fase 07 selesai, build Dryisle tidak boleh mengunduh setup Isle):
   - `src/win/updates.rs:63-64` (`RELEASES`, `DOWNLOAD`): ganti ke `https://api.github.com/repos/Jeremi16/Dryisle/releases?per_page=30` dan `https://github.com/Jeremi16/Dryisle/releases/download`.
   - Tambahkan juga feature flag cargo `updater` (default **off**). Selama off, cek update tidak jalan dan UI Settings menampilkan "Update otomatis belum tersedia". Fase 07 menyalakannya setelah verifikasi minisign selesai.
   - `AGENT` (`"Isle/"`) → `"Dryisle/"`.
6. Target build: `x86_64-pc-windows-msvc`. `.cargo/config.toml` upstream sudah mengatur `+crt-static` untuk target ini, jadi tidak perlu diubah. Bagian `[env] GGML_*` hanya untuk whisper; dibiarkan tidak apa-apa.
7. Versi: `[workspace.package] version` tetap milik upstream. Versi Dryisle (`0.1.0`) ditulis di `crates/isle-windows/Cargo.toml` (override `version`), supaya merge upstream tidak bentrok.

## Verifikasi
- `cargo build -p isle-windows --release` → `target/release/dryisle.exe`.
- `cargo test --workspace` lolos.
- `grep -rn "zickrian/isle" crates/isle-windows/src` hanya menyisakan kredit/komentar, bukan URL fungsional.
- Jalan bersamaan dengan Isle asli tanpa konflik (mutex, pipe, folder data).
- Commit: `chore: set up Dryisle on top of upstream Isle`.

## Hasil (branch Jeremi-Fase01Setup)
Isle yang di-merge: `main` di `6d86c17` (Isle 1.8.6). Yang berbeda dari langkah di atas setelah dicocokkan dengan kode Isle:
- README Isle **tidak** dipindah ke `docs/`: README Dryisle dipakai di root, README Isle tetap ada di upstream.
  Catatan merge Dryisle ada di `CHANGELOG-DRYISLE.md`, bukan di `CHANGELOG.md` milik Isle, supaya merge tidak bentrok di sana.
- Mutex single-instance dan class window ada di `src/win/mod.rs` (bukan `identity.rs`, yang mengurus identity package MSIX),
  ditambah `src/win/space.rs` dan `src/win/copies.rs`. Entri autostart ada di `src/win/tray.rs`.
- Nama pipe agents ada di `src/agents.rs` (`pipe_name`), bukan `src/win/agents/pipe.rs`.
- URL updater ada di `src/win/updates.rs:51-52`. Feature `updater` (default off) memblokir `look`, `look_now` dan `install`;
  halaman About menampilkan "Automatic updates aren't available yet".
- Identity package: `NAME`, `APP_ID`, `FILE` dan publisher default di `src/package.rs` diganti, begitu juga
  `packaging/windows/identity/AppxManifest.xml` (ada test yang mencocokkan keduanya).
- Workflow Isle (`ci.yml` kecuali job `rust`, dan `release.yml`) diberi `if: github.repository == 'zickrian/isle'`,
  supaya tidak jalan atau merilis apa pun di repo Dryisle sebelum fase 07.
- Isle sendiri sudah berjalan di Windows 10 versi 2004 ke atas (cek build di `src/win/mod.rs`), jadi bagian Windows 10 di fase 00 perlu disesuaikan.

Belum beres di fase ini:
- Hook Claude Code/Codex: Isle dan Dryisle memakai tanda yang sama (`--agent-hook claude`, di `isle-core`), jadi kalau
  keduanya terpasang, mereka saling menimpa entri hook. Perlu diputuskan sebelum fase 04.
- Teks yang dilihat pengguna masih banyak menyebut "Isle" (hanya menu tray dan info file exe yang diganti).
- Installer (`packaging/windows/isle.iss`, winget) dan ikon masih milik Isle: fase 07.
