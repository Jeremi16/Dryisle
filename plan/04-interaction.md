# 04 — Interaksi, klik tembus, tutup panel, kapan disembunyikan

Bergantung pada: 03.

## Input
- Hover di pill ±150 ms → buka. Logika "lewat saja tidak membuka" dari upstream dipertahankan (`TrackMouseEvent` / `WM_MOUSELEAVE` di `src/win/mod.rs`). Klik → buka langsung.
- Scroll di pill: ganti lagu atau volume, mengikuti upstream. Klik tengah: play/pause.
- Klik kanan pada pill: menu kecil (Settings, Posisi, Keluar).
- Shortcut global upstream (`src/win/shortcuts.rs`) tetap.

## Klik tembus (jangan pakai `HTTRANSPARENT`)
`HTTRANSPARENT` dari `WM_NCHITTEST` hanya meneruskan klik ke window di **thread yang sama**. Taskbar milik proses Explorer, jadi klik akan tertelan.
Pendekatan yang dipakai:
- Window closed **berukuran pas dengan pill**, dan sudutnya dipotong dengan `SetWindowRgn`. Area di luar region tidak menangkap input sama sekali, sehingga Windows mengirim klik ke window di bawahnya (taskbar).
- Region diperbarui setiap kali outline berubah (upstream sudah melakukannya; pastikan juga saat animasi x).
- `WS_EX_TRANSPARENT` tidak dipakai untuk pill, karena pill sendiri harus bisa diklik.
- Uji wajib: klik ikon app tepat 1 px di sebelah pill, dan klik di sudut transparan pill.

## Tutup panel saat klik di luar
Window memakai `WS_EX_NOACTIVATE`, jadi `WM_ACTIVATEAPP`/`WM_KILLFOCUS` tidak pernah datang.
- **Pertama**, cek mekanisme upstream: cari di `src/win/mod.rs` dan `src/win/island.rs` bagaimana Isle menutup panel saat pointer pergi atau klik di luar, lalu pakai yang sama kalau sudah menangani klik.
- **Kalau belum ada**: `SetWindowsHookExW(WH_MOUSE_LL)`, **hanya terpasang selama panel terbuka** dan dilepas saat tertutup. Callback hanya memeriksa `WM_LBUTTONDOWN`/`WM_RBUTTONDOWN` di luar rect panel, lalu `PostMessage` ke window. Tidak ada kerja berat di callback (Windows memutus hook yang lambat, `LowLevelHooksTimeout`).
- `Esc` (saat panel menerima keyboard, misalnya field assistant) juga menutup panel.

## Jangan menutupi Start, Search, dan flyout sistem
Deteksi:
- `SetWinEventHook(EVENT_SYSTEM_FOREGROUND)`: foreground pindah ke window milik `StartMenuExperienceHost.exe`, `SearchHost.exe` / `SearchApp.exe`, `ShellExperienceHost.exe` (Quick Settings, kalender, Notification Center) atau class `Windows.UI.Core.CoreWindow` milik shell → anggap flyout terbuka.
- `EVENT_SYSTEM_MENUSTART` / `EVENT_OBJECT_SHOW` pada class `Xaml_WindowedPopupClass` (menu klik kanan taskbar / jump list).
- Nama proses/class disimpan di satu daftar (`win/taskbar/flyouts.rs`) karena bisa berubah antar build.

Saat flyout terbuka:
- panel island ditutup;
- pill tetap tampil, tapi **tidak** me-re-assert topmost, supaya flyout tetap di atas;
- alert baru ditunda sampai flyout tertutup.

## Kapan disembunyikan
| Kondisi | Perilaku |
|---|---|
| App fullscreen / game (`src/win/fullscreen.rs`) | Sembunyi, seperti upstream |
| Taskbar auto-hide sedang tersembunyi | Pill ikut sembunyi (slide turun); muncul bersama taskbar. Alert penting tampil sebagai toast melayang. |
| Slot tidak muat (`None`) | Sembunyi; alert tampil sebagai toast |
| Start / Search / flyout terbuka | Lihat bagian di atas |
| Explorer hang / mati | Sembunyi sampai `TaskbarCreated` (lihat 02) |
| Sleep → resume | Re-probe setelah `PBT_APMRESUMEAUTOMATIC`, lalu tampil lagi |
| Lock screen | Ikut upstream |

## Selesai bila
Semua baris tabel sudah dites manual. Klik di taskbar di luar pill tidak pernah tertelan, dan Start/Search/Quick Settings tidak pernah tertutup pill.
