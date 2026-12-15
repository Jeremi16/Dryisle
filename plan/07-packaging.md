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

## Hasil (fase 07, belum dites di Windows)

**Update ber-tanda tangan** (`src/update_sign.rs`, crate `minisign-verify`):
- Public key ada di `packaging/windows/minisign.pub` (satu kunci per baris, komentar `#` diabaikan) dan di-embed
  saat build (`include_str!`), bukan sebagai `const` di `updates.rs`. Rotasi: tambah kunci baru di file itu, rilis,
  baru cabut kunci lama.
- File itu **masih kosong**: selama belum ada kunci, setiap update ditolak (`Why::Unsigned`) dan workflow rilis
  berhenti sebelum upload.
- `win/updates.rs`: nama setup `dryisle-<v>-windows-x64-setup.exe`. Release dianggap lengkap hanya kalau setup,
  `.sha256` dan `.minisig` sudah ter-upload. Urutan cek: SHA-256, lalu minisign (kunci kita + trusted comment
  `file:<nama> version:<v>` harus cocok), lalu cek Authenticode upstream. Gagal → file dihapus, tidak dijalankan,
  alasannya masuk log. Versi ≤ terpasang tetap ditolak oleh `install()` upstream.
- 6 tes di Linux: setup asli diterima (juga dengan dua kunci), diubah 1 byte / ditambah 1 byte ditolak, kunci lain
  ditolak, tanda tangan versi lama ditolak, trusted comment diedit ditolak, tanpa kunci / `.minisig` rusak ditolak.
- Feature `updater` **tetap mati** secara default sampai uji negatif di Windows lolos.

**Installer**: `packaging/windows/dryisle.iss`, salinan `isle.iss` dengan identitas Dryisle (AppId baru,
`%LOCALAPPDATA%\Programs\Dryisle`, `dryisle.exe`, Run value `Dryisle`, mutex `Local\Dryisle.Jeremi16`, jendela
`DryisleIsland`). Ikon dan gambar wizard masih milik Isle. `isle.iss` tidak diubah.

**CI**: `dryisle-ci.yml` (Windows: fmt, clippy msvc `--all-targets` dengan/tanpa `updater`, `cargo test
--workspace`, build, compile `dryisle.iss`). Job `windows` di `ci.yml` upstream sekarang juga dibatasi ke
`zickrian/isle`. Satu tes Unix-only di `settings.rs` diberi `#[cfg(unix)]` supaya tes bisa di-build di Windows.

**Rilis**: `dryisle-release.yml` pada tag `v*`. Job Windows mengecek versi tag = `crates/isle-windows/Cargo.toml` dan
ada heading `## [x.y.z]` di `CHANGELOG-DRYISLE.md`, build (dengan `updater` hanya kalau variabel
`DRYISLE_UPDATER=true`), cek C runtime, buat setup + `.sha256`. Job Linux terpisah (environment `release`)
menandatangani, memverifikasi, menjalankan uji negatif (setup diubah, kunci lain), lalu membuat **draft** release.
Tidak ada yang dipublikasikan otomatis.

**Yang harus kamu lakukan sendiri:**
1. Install minisign, lalu buat kunci offline: `minisign -G -p dryisle.pub -s dryisle.key`.
2. Di branch baru, isi `packaging/windows/minisign.pub` dengan baris `RW…` dari `dryisle.pub`.
3. Di GitHub → Settings → Secrets and variables → Actions (atau environment `release`): secret `MINISIGN_KEY` (isi
   file `dryisle.key`) dan `MINISIGN_PASSWORD`.
4. Simpan cadangan `dryisle.key` dan password-nya di tempat aman, di luar repo.
5. Ganti heading `## Unreleased (0.1.0)` di `CHANGELOG-DRYISLE.md` jadi `## [0.1.0] - <tanggal>`, merge, lalu push tag
   `v0.1.0`.
6. Cek draft release (setup, `.sha256`, `.minisig`), lalu publish.
7. Setelah uji di Windows lolos, set variabel `DRYISLE_UPDATER=true` (atau jadikan `updater` default).
8. Opsional: sertifikat code-signing untuk menghilangkan SmartScreen dan memakai identity package.

**Belum diuji (perlu Windows):** install bersih di user baru, autostart, uninstall bersih, SmartScreen, dan uji
negatif updater (setup diubah 1 byte, `.minisig` kunci lain, versi lebih lama). Workflow rilis juga belum pernah
jalan; skrip minisign-nya tidak bisa dicoba di sini.
