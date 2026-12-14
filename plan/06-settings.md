# 06 — Settings

Bergantung pada: 03, 04. File: `src/settings.rs` (struct + serde, dengan default agar config lama tetap terbaca) dan UI `src/win/settings_window.rs`.

| Key | Tipe | Default | Arti |
|---|---|---|---|
| `taskbar.position` | `NearTray \| Center \| Left` | `NearTray` | Slot yang dipilih (fase 02) |
| `taskbar.offset_px` | i32 | 0 | Geser manual (CSS px), positif ke kanan |
| `taskbar.monitor` | `Primary \| All \| Cursor` | `Primary` | Didukung penuh, karena `Shell_SecondaryTrayWnd` wajib di fase 02. `All` = satu pill per taskbar, panel hanya dibuka di monitor yang di-hover. |
| `taskbar.style` | `Black \| Blend` | `Black` | Fase 05 |
| `taskbar.max_width` | u32 | 320 | Lebar maksimal pill closed (CSS px) |
| `taskbar.hide_with_autohide` | bool | true | Fase 04 |
| `taskbar.fallback_notch` | bool | false | Paksa mode notch atas ala upstream (otomatis true di Windows 10 jika probe gagal) |

- Perubahan langsung berlaku tanpa restart (kirim `TaskbarChanged` ke loop utama).
- Setting upstream yang tidak relevan di mode taskbar ("Its own space" / Top bar shade dari `src/win/space.rs`) disembunyikan, kecuali saat `fallback_notch` aktif.
- Menu klik kanan pill punya submenu "Posisi".
- Setting "Update otomatis" hanya tampil kalau feature `updater` aktif (fase 07).

## Selesai bila
Setiap setting bisa diganti saat app berjalan dan efeknya terlihat dalam < 300 ms. Config lama dari fase 01 tetap terbaca.
