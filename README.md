# Dryisle

Island ala notch untuk **taskbar Windows 11**, dibangun di atas [Isle](https://github.com/zickrian/isle) karya zickrian.

> **Status:** tahap perencanaan. Belum ada kode; lihat [`plan/`](plan/00-overview.md).

## Tentang
Isle menampilkan island bergaya notch di atas layar (GNOME dan Windows 11). Dryisle adalah fork dari bagian
Windows-nya (`crates/isle-windows`, Rust + Direct2D + DirectComposition). Bedanya, island dipindah ke dalam
taskbar di bawah layar. Fitur Isle (musik + lirik, timer, reminder, kalender, clipboard, notifikasi, AI agents,
assistant) tetap memakai kode Isle.

## Kredit
Hampir semua kode Dryisle berasal dari **Isle** — Copyright (C) 2026 zickrian —
https://github.com/zickrian/isle. Header copyright dan SPDX di file asal tetap dipertahankan.
Isle ditarik sebagai remote `upstream` dan rutin di-merge.

Dryisle tidak berafiliasi dengan, atau didukung oleh, proyek Isle. Laporkan bug Dryisle di
[issues repo ini](https://github.com/Jeremi16/Dryisle/issues), bukan ke Isle.

## Lisensi
GPL-3.0-or-later, sama dengan Isle. Lihat [LICENSE](LICENSE).
