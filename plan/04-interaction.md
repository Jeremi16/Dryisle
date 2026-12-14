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

## Hasil (fase 04, belum dites di Windows)

Hanya berlaku saat island menempel di taskbar. Dengan `DRYISLE_TASKBAR=0` semuanya tetap seperti Isle.

**Sudah ada dari Isle, tidak diubah:** hover membuka setelah `hover_delay_ms` (lewat saja tidak membuka), klik membuka, pointer pergi menutup, Esc menutup (hotkey global selama terbuka), klik kanan membuka menu, shortcut global, sembunyi saat fullscreen, lock screen, re-probe setelah resume.

**Baru:**
- **Klik di luar menutup panel** (`win/taskbar/outside.rs`): `WH_MOUSE_LL` di thread sendiri ("dryisle-outside") dengan message loop sendiri, hanya terpasang selama island Open, dilepas saat tertutup. Callback hanya `PostMessage` titik klik (`OUTSIDE_MESSAGE`). Window island yang memutuskan (`Island::contains`). Tidak menutup saat lirik di-pin atau file sedang diseret dari Shelf.
- **Flyout** (`win/taskbar/flyouts.rs`, daftar nama di `taskbar_math::SHELL_HOSTS` dan `EXPLORER_POPUPS`, dengan test):
  - foreground milik `StartMenuExperienceHost.exe`, `SearchHost.exe`, `SearchApp.exe`, `ShellExperienceHost.exe`, `ShellHost.exe`;
  - popup Explorer yang tampil (`Xaml_WindowedPopupClass`, `TaskListThumbnailWnd`, overflow tray Win11/Win10, `XamlExplorerHostIslandWindow`, `#32768`), lewat hook Explorer milik watcher fase 02;
  - menu app mana pun (`EVENT_SYSTEM_MENUPOPUPSTART/END`, misalnya menu ikon tray di sebelah pill).
  Selama flyout terbuka: panel/assistant ditutup, alert yang sedang tampil ditunda, alert baru menunggu, hover tidak membuka, pill tidak di-raise. Saat foreground berganti, raise ditunda 120 ms supaya menu yang dibawanya terdengar dulu. Cek ulang tiap 500 ms selama ada flyout. Setiap popup Explorer yang tampil dicatat di `taskbar.log` ("flyout shown: <class>").
- **Pill disimpan** (window disembunyikan saat Closed) bila taskbar auto-hide sedang turun, Explorer hang, slot tidak muat, atau Explorer mati (sampai taskbar baru muncul). Alert dan panel tetap tampil melayang 8 px di atas tempat taskbar.
- **Klik tengah** pada pill: play/pause. **Scroll** pada pill: volume ±5% per notch.
- **Menu klik kanan**: submenu "Position in taskbar" (Near the tray / Center / Left), berlaku sampai Dryisle ditutup (disimpan di Settings pada fase 06).

**Batas v0.1:**
- Pill auto-hide tidak slide: muncul/hilang sekitar 150–300 ms setelah taskbar bergerak.
- Tooltip tombol taskbar Win11 mungkin juga `Xaml_WindowedPopupClass`; kalau iya, alert bisa tertunda saat pointer di atas tombol app. Cek `taskbar.log`.
- Klik di luar tidak menutup mode assistant (Voice); itu tetap ditangani Isle saat window lain mengambil keyboard.
