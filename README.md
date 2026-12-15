# Dryisle

Island ala notch untuk **taskbar Windows 11**, dibangun di atas [Isle](https://github.com/zickrian/isle) karya zickrian.

> **Status:** fase 01–07 dari [`plan/`](plan/00-overview.md) sudah ditulis, tetapi belum dites di Windows.
> Belum ada rilis.

## Tentang
Isle menampilkan island bergaya notch di atas layar (GNOME dan Windows 11). Dryisle adalah fork dari bagian
Windows-nya (`crates/isle-windows`, Rust + Direct2D + DirectComposition). Bedanya, island dipindah ke dalam
taskbar di bawah layar. Fitur Isle (musik + lirik, timer, reminder, kalender, clipboard, notifikasi, AI agents,
assistant) tetap memakai kode Isle.

## Instal
Ambil `dryisle-<versi>-windows-x64-setup.exe` dari [Releases](https://github.com/Jeremi16/Dryisle/releases).
Setup ini untuk satu pengguna, tanpa admin, dan bisa di-uninstall dari Settings → Apps → Installed apps.

- **SmartScreen:** setup belum di-sign dengan sertifikat code-signing, jadi Windows memperingatkan sekali. Klik
  **More info**, lalu **Run anyway**.
- **Tanpa identity package:** rilis yang belum di-sign tidak membawa identity package, jadi Dryisle belum bisa
  membaca notifikasi dan kalender Windows. Fitur lain tetap jalan.
- **Cek file:** setiap setup punya `.sha256` dan `.minisig`. Public key ada di
  [`packaging/windows/minisign.pub`](packaging/windows/minisign.pub). Cek dengan
  `minisign -Vm dryisle-<versi>-windows-x64-setup.exe -P <public key>`.

## Update
Updater (feature `updater`) masih mati secara default. Kalau dinyalakan, Dryisle hanya memasang setup yang
`.sha256`-nya cocok **dan** `.minisig`-nya ditandatangani kunci Dryisle untuk nama file dan versi itu. Setup yang
gagal dicek langsung dihapus dan tidak dijalankan. Versi yang lebih lama juga ditolak.

## Kredit
Hampir semua kode Dryisle berasal dari **Isle** — Copyright (C) 2026 zickrian —
https://github.com/zickrian/isle. Header copyright dan SPDX di file asal tetap dipertahankan.
Isle ditarik sebagai remote `upstream` dan rutin di-merge.

Dryisle tidak berafiliasi dengan, atau didukung oleh, proyek Isle. Laporkan bug Dryisle di
[issues repo ini](https://github.com/Jeremi16/Dryisle/issues), bukan ke Isle.

## Lisensi
GPL-3.0-or-later, sama dengan Isle. Lihat [LICENSE](LICENSE).
