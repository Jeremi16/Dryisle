# 07 — Packaging, installer, update

- Ikuti mekanisme upstream (`src/package.rs`, `src/updating.rs`, `src/win/updates.rs`): installer per-user tanpa admin, autostart, uninstall lewat Settings → Apps.
- Ganti semua URL release ke repo `https://github.com/Jeremi16/Dryisle` (owner `Jeremi16`, repo `Dryisle`). Verifikasi SHA-256 tetap dipakai.
- Nama artefak: `dryisle-<version>-windows-x64-setup.exe`.
- `.github/workflows/release.yml`: buang job Linux, sisakan build Windows (`windows-latest`, target MSVC), upload exe + `.sha256`.
- `ci.yml`: `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test --workspace` di Windows.
- Versi mulai dari `0.1.0` (terpisah dari versi Isle). Catat versi upstream yang di-fork di `CHANGELOG.md`.
- Unsigned: dokumentasikan peringatan SmartScreen (More info → Run anyway) di README.

## Selesai bila
Tag `v0.1.0` → workflow menghasilkan setup exe; install bersih di user baru jalan, autostart, uninstall bersih.
