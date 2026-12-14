# 02 — Modul `taskbar`: membaca taskbar dan mencari slot

Bergantung pada: 01 (workspace), 01a (keputusan GO).

File baru (upstream tidak diubah kecuali satu baris `mod taskbar;` di `src/win/mod.rs`):
- `crates/isle-windows/src/win/taskbar/{mod.rs, probe.rs, uia.rs, events.rs}`: bagian yang memanggil Win32/UIA.
- `crates/isle-windows/src/taskbar_math.rs`: perhitungan murni, ikut di-unit-test di Linux seperti modul platform-free lain.

## Data yang dibaca
| Data | API | Catatan |
|---|---|---|
| Rect taskbar + sisi | `SHAppBarMessage(ABM_GETTASKBARPOS)` | stabil |
| Auto-hide | `SHAppBarMessage(ABM_GETSTATE)` → `ABS_AUTOHIDE` | stabil |
| Alignment Win11 | Registry `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\TaskbarAl` | absen = tengah |
| Rect tray | `FindWindowExW(Shell_TrayWnd, "TrayNotifyWnd")` → `GetWindowRect` | **bisa berbeda antar build Win11**: kalau tidak ketemu, pakai UIA (`SystemTrayIcon`/jam) |
| Batas tombol app | UIA: anak `Shell_TrayWnd` dengan ClassName `Taskbar.TaskListButtonAutomationPeer` | **nama class bisa berubah antar build**: simpan daftar kandidat di satu tempat (`uia.rs`), dan fallback ke `MSTaskListWClass` (Win10) |
| Start/Search/Widgets/Task view | UIA AutomationId `StartButton`, `SearchButton`, `WidgetsButton`, `TaskViewButton` | sama: pakai daftar kandidat |
| Taskbar monitor kedua | `Shell_SecondaryTrayWnd` | **wajib** di fase ini (dipakai opsi monitor di fase 06) |
| DPI | `GetDpiForWindow(Shell_TrayWnd)` | |

Kalau tidak ada satu pun kandidat yang cocok, probe mengembalikan mode "kurang info": slot diambil di kiri tray dengan lebar konservatif, dan warning di-log **sekali** (nama class yang ditemukan ikut dicatat supaya mudah diperbaiki).

## UIA: aman terhadap Explorer yang hang
- Semua panggilan UIA berjalan di **thread worker sendiri** (COM MTA), tidak pernah di thread UI.
- Setiap probe diberi **timeout 500 ms**. Lewat dari itu, hasil terakhir yang di-cache yang dipakai, dan thread worker diberi tanda "sibuk" sehingga request baru tidak ditumpuk.
- Kalau Explorer hang/terbunuh (`Shell_TrayWnd` hilang atau `SendMessageTimeoutW(..., SMTO_ABORTIFHUNG, 200)` gagal), island masuk mode diam (pill disembunyikan), lalu menunggu `TaskbarCreated`.
- `IUIAutomation` dibuat ulang setelah `TaskbarCreated` (elemen lama sudah tidak valid).

## Algoritma slot (`taskbar_math.rs`, murni)
Input: rect taskbar, daftar rect terpakai (start, search, widgets, apps, tray), lebar pill yang diinginkan, mode posisi, margin.
- Hitung celah kosong di sepanjang sumbu taskbar.
- `NearTray` (default): celah paling kanan yang menempel ke kiri tray.
- `Center`: celah terdekat ke tengah, di kanan grup app.
- `Left`: ujung kiri, kalau widgets tidak ada di sana.
- Celah kurang lebar: pill dikecilkan ke lebar minimum. Kalau tetap tidak cukup → `None` (island disembunyikan, warning di-log).
- Hasil: `Slot { rect, edge, dpi, monitor }`.

## Events (tanpa polling cepat)
Re-probe hanya dipicu oleh event, dengan debounce 150 ms:
- `TaskbarCreated` (Explorer restart).
- `WM_DISPLAYCHANGE`, `WM_DPICHANGED`, `WM_SETTINGCHANGE` (`TraySettings`, `ImmersiveColorSet`, `Policy`).
- `WM_POWERBROADCAST` (`PBT_APMRESUMEAUTOMATIC`): resume dari sleep.
- UIA `StructureChanged` + `BoundingRectangle` property-changed pada daftar tombol app (app dibuka/ditutup).
- `SetWinEventHook(EVENT_OBJECT_LOCATIONCHANGE)` hanya untuk `Shell_TrayWnd` (filter per-hwnd di callback; auto-hide, ukuran taskbar).
- `EVENT_OBJECT_CREATE`/`DESTROY` dengan filter class `Shell_TrayWnd`/`Shell_SecondaryTrayWnd` (monitor ditambah/dicabut).

Fallback kalau event UIA tidak bisa dipasang: re-probe **setiap 30 detik**, plus setiap kali pointer masuk ke pill (biayanya murah). Tidak ada polling 1 detik.

## Test
Unit test `taskbar_math.rs`:
- taskbar rata tengah dan rata kiri;
- banyak app (celah sempit) dan tanpa celah;
- DPI 100% dan 150%;
- taskbar di sisi atas;
- dua monitor;
- input "kurang info".

## Selesai bila
`taskbar::Probe` mengembalikan slot yang benar. Dicek lewat log dan overlay debug kotak merah (flag `DRYISLE_DEBUG_SLOT=1`), di Win11 23H2/24H2/25H2 kalau tersedia. CPU idle tetap ≈ 0%.
