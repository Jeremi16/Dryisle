# 02 — Modul `taskbar`: membaca taskbar dan mencari slot

Modul baru `crates/dryisle/src/win/taskbar/` (`mod.rs`, `probe.rs`, `slot.rs`, `events.rs`).
Perhitungan murni (tanpa Win32) ditaruh di `crates/dryisle/src/taskbar_math.rs` supaya bisa di-unit-test.

## Data yang dibaca
| Data | API |
|---|---|
| Rect taskbar + sisi (bawah/atas/kiri/kanan) | `SHAppBarMessage(ABM_GETTASKBARPOS)` |
| Auto-hide on/off | `SHAppBarMessage(ABM_GETSTATE)` → `ABS_AUTOHIDE` |
| Alignment Win11 (tengah/kiri) | Registry `HKCU\...\Explorer\Advanced\TaskbarAl` (0 = kiri, 1/absen = tengah) |
| Rect tray (jam, ikon) | `FindWindowEx(Shell_TrayWnd, "TrayNotifyWnd")` → `GetWindowRect` |
| Batas tombol app | UI Automation: elemen di bawah `Shell_TrayWnd` dengan ClassName `Taskbar.TaskListButtonAutomationPeer`, ambil union `BoundingRectangle` |
| Widgets / Start / Search | UIA (`StartButton`, `SearchButton`, `WidgetsButton`) → wilayah yang tidak boleh ditimpa |
| Taskbar monitor lain | `Shell_SecondaryTrayWnd` (fase opsional) |
| DPI | `GetDpiForWindow(Shell_TrayWnd)` |

UIA dipanggil di thread terpisah (COM MTA), di-throttle (maks. 1x per 500 ms), dan hasilnya di-cache.

## Algoritma slot (`slot.rs`, murni)
Input: rect taskbar, daftar rect "terpakai" (start, search, apps, widgets, tray), lebar pill yang diinginkan, mode posisi, margin.
- Hitung celah kosong di sepanjang sumbu taskbar.
- Mode `NearTray` (default): celah paling kanan yang menempel ke kiri tray.
- Mode `Center`: celah yang paling dekat ke tengah, di sebelah kanan grup app.
- Mode `Left`: ujung kiri (kalau tidak ada widgets).
- Kalau tidak ada celah yang cukup: perkecil pill ke lebar minimum (hanya ikon/jam). Kalau tetap tidak cukup, kembalikan `None` → island disembunyikan, ada log warning.
- Hasil: `Slot { rect: RECT (piksel fisik), edge: Edge, dpi: u32 }`.

## Events (`events.rs`)
Kirim `TaskbarChanged` ke loop utama saat:
- `RegisterWindowMessage("TaskbarCreated")` (Explorer restart) → probe ulang + recreate topmost.
- `WM_DISPLAYCHANGE`, `WM_DPICHANGED`, `WM_SETTINGCHANGE` (lParam `TraySettings` / `ImmersiveColorSet`).
- UIA `StructureChanged` di taskbar (app dibuka/ditutup → lebar grup app berubah). Fallback: polling 1 detik kalau event UIA tidak tersedia.
- `SetWinEventHook(EVENT_OBJECT_LOCATIONCHANGE)` pada `Shell_TrayWnd` (auto-hide muncul/hilang).
Debounce 100 ms sebelum re-layout.

## Test
Unit test `taskbar_math.rs`: taskbar rata tengah/kiri, banyak app (celah sempit), tanpa celah, DPI 100/150%, taskbar di sisi atas.

## Selesai bila
`taskbar::Probe::current()` mengembalikan slot yang benar (dicek dengan log + overlay debug kotak merah, di belakang flag `DRYISLE_DEBUG_SLOT=1`).
