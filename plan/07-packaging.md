# 07 — Packaging, update ber-tanda tangan, CI

Bergantung pada: 01 (URL updater sudah diarahkan ke Dryisle, feature `updater` default off).
Repo: `https://github.com/Jeremi16/Dryisle`.

## Installer
- Ikuti mekanisme upstream (`src/package.rs`, `src/updating.rs`, `src/win/updates.rs`, `packaging/windows/`): per-user tanpa admin, autostart, uninstall dari Settings → Apps.
- Nama artefak: `dryisle-<version>-windows-x64-setup.exe`.
- Identity package MSIX (untuk membaca notifikasi) hanya ada di release yang di-sign dengan sertifikat code-signing. Tanpa sertifikat, release unsigned jalan tanpa fitur itu, dan README menjelaskannya.

## Keamanan update: minisign, bukan hanya SHA-256
SHA-256 yang diterbitkan di release yang sama hanya mendeteksi file rusak. Siapa pun yang bisa mengganti file release juga bisa mengganti `.sha256`-nya, apalagi exe tidak di-sign.
- Buat keypair minisign (Ed25519) **sekali**, offline:
  ```
  minisign -G -p dryisle.pub -s dryisle.key
  ```
  Secret key disimpan sebagai GitHub Actions secret (`MINISIGN_KEY` + password). Jangan pernah di-commit.
- Public key di-embed di app: `src/win/updates.rs`, `const PUBLIC_KEY: &str = "RW..."`.
- Workflow release membuat `dryisle-<v>-windows-x64-setup.exe.minisig` di samping setup.
- Updater: unduh setup + `.minisig`, verifikasi dengan crate `minisign-verify` (pure Rust, kecil), lalu SHA-256 tetap dicek sebagai cek integritas tambahan. Gagal verifikasi → file dihapus, update dibatalkan, dan pengguna diberi tahu. Tidak ada mode "jalankan saja".
- Trusted comment minisign berisi nama file + versi, dan updater mencocokkannya, supaya setup lama yang ditandatangani sah tidak bisa dipakai untuk serangan downgrade. Updater juga menolak versi ≤ versi terpasang.
- Rotasi kunci: app menyimpan daftar public key (`&[&str]`), dan release berikutnya boleh menambah kunci baru sebelum kunci lama dicabut.
- Setelah semua ini lolos uji, feature `updater` dinyalakan secara default.

## CI (`.github/workflows/`)
- `ci.yml` (Dryisle): Windows runner, `cargo fmt --check`, `cargo clippy -p isle-windows --all-targets -- -D warnings`, `cargo test --workspace`. Job Linux/GNOME upstream dinonaktifkan dengan kondisi `if: github.repository == 'zickrian/isle'`, bukan dihapus, supaya merge upstream tetap mulus.
- `release.yml`: pada tag `v*`: build MSVC → setup exe → `.sha256` + `.minisig` → upload ke GitHub Release.
- Versi Dryisle mulai `0.1.0`. `CHANGELOG.md` mencatat commit upstream yang di-merge.
- Unsigned: dokumentasikan peringatan SmartScreen (More info → Run anyway) di README.

## Selesai bila
- Tag `v0.1.0` menghasilkan setup + `.minisig`. Install bersih di user baru jalan, autostart, dan uninstall bersih.
- Uji negatif: setup yang diubah 1 byte, `.minisig` dari kunci lain, dan versi lebih lama → semua ditolak.
