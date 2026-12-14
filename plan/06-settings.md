# 06 — Settings

Tambah ke `src/settings.rs` (struct + serde, dengan default agar config lama tetap terbaca) dan ke UI `src/win/settings_window.rs`:

| Key | Tipe | Default | Arti |
|---|---|---|---|
| `taskbar.position` | `NearTray \| Center \| Left` | `NearTray` | Slot yang dipilih (lihat 02) |
| `taskbar.offset_px` | i32 | 0 | Geser manual (CSS px), positif ke kanan |
| `taskbar.monitor` | `Primary \| All \| Cursor` | `Primary` | `All`/`Cursor` butuh `Shell_SecondaryTrayWnd` |
| `taskbar.style` | `Black \| Blend` | `Black` | Lihat 05 |
| `taskbar.max_width` | u32 | 320 | Lebar maksimal pill closed (CSS px) |
| `taskbar.hide_with_autohide` | bool | true | Lihat 04 |
| `taskbar.fallback_notch` | bool | false | Paksa mode notch atas ala upstream |

- Perubahan setting langsung diterapkan (tanpa restart): kirim `TaskbarChanged` ke loop utama.
- Hapus/sembunyikan setting upstream yang tidak relevan: "Its own space" / Top bar shade.
- Menu klik kanan pill (04) punya submenu "Posisi" yang mengubah `taskbar.position`.

## Selesai bila
Setiap setting bisa diganti saat app berjalan dan efeknya terlihat dalam < 300 ms; file config lama dari fase 01 tetap terbaca.
