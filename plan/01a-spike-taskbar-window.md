# 01a — Spike: window kosong di atas taskbar Windows 11

Tujuan: membuktikan asumsi yang paling berisiko **sebelum** kode island diubah. Hasilnya keputusan go/no-go yang dicatat di bagian bawah file ini.

## Bentuk
Binary contoh terpisah: `crates/isle-windows/examples/taskbar_spike.rs` (`cargo run -p isle-windows --example taskbar_spike`).
Tidak menyentuh kode app. Kalau sudah tidak dipakai, file contoh ini dihapus di fase 03.

## Yang diuji
1. **Z-order**: window `WS_POPUP`, `WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_NOREDIRECTIONBITMAP`, ukuran 200×36 px, posisi di atas taskbar di sebelah kiri tray.
   - Tetap terlihat setelah: klik taskbar, buka Start, buka Search, buka Quick Settings/Notification Center, Alt+Tab, Win+D.
   - Catat kapan window tenggelam di bawah taskbar, dan apakah `SetWindowPos(HWND_TOPMOST)` setelah `EVENT_SYSTEM_FOREGROUND` memulihkannya.
   - Cek juga apakah flyout (Start, Quick Settings, kalender jam) tampil **di atas** window. Itu yang diinginkan; kalau window menutupi flyout, catat.
2. **Klik tembus**: window berukuran pas dengan pill + `SetWindowRgn` rounded. Klik tepat di luar region (masih di dalam rect window) harus sampai ke ikon taskbar di bawahnya. Bandingkan dengan `HTTRANSPARENT` untuk membuktikan bahwa yang ini **tidak** berhasil.
3. **Blur/backdrop**: coba berurutan dan catat mana yang tampil benar di window topmost tanpa frame ini:
   a. `DwmSetWindowAttribute(DWMWA_SYSTEMBACKDROP_TYPE, DWMSBT_TRANSIENTWINDOW)`
   b. `SetWindowCompositionAttribute` ACCENT_ENABLE_ACRYLICBLURBEHIND (API tidak resmi)
   c. Mekanisme upstream di `src/win/glass.rs`
   d. Tanpa blur: warna solid semi-transparan via DirectComposition
4. **Explorer restart**: `taskkill /f /im explorer.exe` lalu `start explorer`. Window harus menerima `TaskbarCreated` (`RegisterWindowMessageW`) dan tetap topmost.
5. **Mouse hook**: pasang `SetWindowsHookExW(WH_MOUSE_LL)` di thread UI, lalu log klik di luar window. Ukur bahwa hook tidak membuat input lag (callback < 1 ms, tidak ada operasi berat di dalamnya).
6. Ulangi semua uji di DPI 100% dan 150%.

## Kriteria keputusan
| Hasil | Keputusan |
|---|---|
| 1, 2, 4 lolos | GO, lanjut ke fase 02 |
| 1 gagal (sering tenggelam dan tidak bisa dipulihkan) | Pertimbangkan "re-assert topmost" berbasis event; kalau tetap gagal, fallback ke mode notch + mini-pill di atas taskbar |
| 2 gagal | Window hanya sebesar rect pill (tanpa sudut transparan) |
| 3: hanya d yang jalan | Fase 05 memakai d sebagai default, blur hanya untuk panel open (yang tidak bersentuhan dengan taskbar) |

## Hasil (diisi saat spike)
- OS build yang diuji:
- Z-order:
- Klik tembus:
- Backdrop yang jalan:
- Explorer restart:
- Keputusan:
