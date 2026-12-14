# 01 — Setup fork dan rename

## Langkah
1. Clone upstream ke `Dryisle` (root repo ini):
   `git clone https://github.com/zickrian/isle` lalu salin isinya, atau tambahkan sebagai remote `upstream` supaya bisa merge nanti (disarankan).
2. Hapus dari workspace (`Cargo.toml` members) dan dari disk: `isle-daemon`, `isle-shelf`, `isle-whisper`,
   `gnome-extension/`, `tests/extension/`, `data/*.service`, `get.sh`, `packaging/` (Linux), `eslint.config.mjs`.
   Pertahankan: `isle-core`, `isle-assistant`, `isle-windows`, `data/fonts`.
   Cek dulu apakah `isle-windows` bergantung pada crate yang dihapus (`grep` di `crates/isle-windows/Cargo.toml`).
3. Rename crate `isle-windows` → `dryisle` (folder, `package.name`, nama binary).
   `default-members` diisi `["crates/isle-core", "crates/isle-assistant", "crates/dryisle"]`.
4. Ganti identitas supaya bisa jalan berdampingan dengan Isle asli:
   - `src/win/identity.rs`: AppUserModelID, nama mutex single-instance, nama window class.
   - `src/win/paths.rs`: folder data/config (`%APPDATA%\Dryisle`, `%LOCALAPPDATA%\Dryisle`).
   - Named pipe agents (`src/win/agents/pipe.rs`) dan hook command (`src/win/agents/hook.rs`): nama pipe baru.
   - Registry autostart / uninstall key (`src/package.rs`, `src/win/updates.rs`).
   - Icon dan resource di `build.rs`.
5. Target build: `x86_64-pc-windows-msvc` (native di mesin ini). Upstream memakai `-gnu`, jadi cek `.cargo/config.toml` dan `build.rs` (rc / embed-resource) agar jalan di MSVC.
6. README: deskripsi fork, kredit + link upstream, lisensi GPL-3.

## Verifikasi
- `cargo build -p dryisle --release` lolos.
- `cargo test --workspace` lolos.
- App jalan dan masih tampil sebagai notch di atas (belum ada perubahan perilaku), dan bisa jalan bersamaan dengan Isle asli tanpa konflik.
- Commit: `chore: fork isle-windows as dryisle`.
