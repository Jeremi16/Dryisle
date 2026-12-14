# 04 — Interaksi, click-through, kapan disembunyikan

## Input
- Hover pada pill selama ±150 ms → buka (logika "lewat saja tidak membuka" dari upstream dipertahankan). Klik → buka langsung.
- Panel terbuka: klik di luar panel (`WM_ACTIVATEAPP` / mouse hook ringan), `Esc`, atau pointer keluar sesuai perilaku upstream → tutup.
- Scroll di pill: volume (sesuai upstream jika ada), atau ganti lagu. Klik tengah: play/pause.
- Shortcut global upstream (`src/win/shortcuts.rs`) tetap.

## Click-through
- Window hanya boleh menangkap mouse di dalam outline pill/panel. Pakai `WM_NCHITTEST` → `HTTRANSPARENT` di luar outline (upstream sudah punya mask; cek `size_mask`). Bisa juga region (`SetWindowRgn`) untuk closed.
- Uji: klik ikon app yang bersebelahan dengan pill harus tetap jalan.
- Klik kanan pada pill: menu kecil (Settings, Pindah posisi, Keluar), menggantikan klik kanan taskbar di area itu.

## Kapan disembunyikan
| Kondisi | Perilaku |
|---|---|
| App fullscreen / game (`src/win/fullscreen.rs`) | Sembunyi, seperti upstream |
| Taskbar auto-hide tersembunyi | Pill sembunyi (slide turun). Muncul lagi bersama taskbar. Alert penting tetap muncul sebagai toast melayang di atas tepi bawah. |
| Slot tidak muat (`None`) | Sembunyi, alert tetap tampil sebagai toast |
| Start menu / Search / notification center terbuka | Panel ditutup, pill tetap |
| Lock screen / sleep | Ikut upstream |

## Selesai bila
Semua baris tabel di atas sudah dites manual, dan klik di taskbar di luar pill tidak pernah tertelan.
