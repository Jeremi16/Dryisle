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

## Hasil (fase 06, belum dites di Windows)

**Disimpan** di `settings.json` sebagai objek `"taskbar"` (`src/taskbar_settings.rs`, field `Settings::taskbar`):

| Key | Default | Di Settings → Island → Taskbar |
|---|---|---|
| `taskbar.position` (`"near_tray"`, `"center"`, `"left"`) | `near_tray` | Position |
| `taskbar.offset_px` (−400…400) | 0 | Nudge: 8/16/32/64 px kiri atau kanan |
| `taskbar.max_width` (160…480) | 320 | Widest: 200…400 px |
| `taskbar.hide_with_autohide` | true | Hide with the taskbar |
| `taskbar.fallback_notch` | false | Where the island is: In the taskbar / Top of the screen |

- **Config lama tetap terbaca**: file tanpa `"taskbar"` memakai default; nilai yang salah (misalnya `"middle"`) hanya membuang nilai itu sendiri; angka di luar batas dipotong ke batasnya (ada test).
- **Langsung berlaku tanpa restart** (`win/taskbar/settings.rs`): setiap perubahan lewat `App::adopt`, posisi dan lebar dikirim ke watcher (melihat ulang dalam 150 ms), lalu pill dipindah atau dipindah ke atas layar saat itu juga.
- **Nudge** hanya menggeser pill di dalam ruang kosong slot (`offset_centre`, ada test), jadi tidak pernah menutupi tombol taskbar. Saat posisi Near the tray, geser ke kanan tidak berpengaruh karena pill sudah menempel ke tray.
- **Hide with the taskbar off**: pill tetap tampil di tempat taskbar muncul saat taskbar auto-hide sedang turun.
- **Top of the screen**: island kembali seperti Isle (notch di atas). Watcher tetap jalan supaya bisa kembali ke taskbar tanpa restart. Di Windows 10 atau saat taskbar tidak terbaca, island sudah otomatis di atas (fase 03), jadi setting tidak diubah otomatis.
- **Setting Isle yang tidak berlaku di taskbar disembunyikan** selama mode taskbar: Shape, Split pills, Windows and the island (Its own space), Top bar, Auto-hide, Hide after, Small tab. Semuanya muncul lagi saat Top of the screen dipilih.
- **Menu klik kanan** "Position in taskbar" sekarang menyimpan ke setting yang sama (sebelumnya hilang saat restart). Env `DRYISLE_SLOT_POSITION` dihapus karena sudah ada setting.
- **Update otomatis**: baris setting hanya tampil dengan feature `updater` (sudah sejak fase 01).

**Keputusan:**
- `taskbar.style` tidak dibuat sebagai key baru: memakai setting Isle `look` (Black / Glass = Blend), yang sudah ada di Settings dan menu klik kanan. Dua setting untuk hal yang sama akan saling bertabrakan.
- `taskbar.monitor` tidak dibuat sebagai key baru: memakai `island_monitor` Isle (Display: Main display / Display in use / All displays). "Display in use" = mengikuti display window yang aktif (mirip `Cursor` di plan).

**Batas v0.1:**
- "All displays" di mode taskbar belum satu pill per taskbar: island berpindah ke taskbar display yang sedang dipakai (sama seperti "Display in use"). Salinan island per taskbar perlu dock per salinan; dicatat untuk versi berikut.
- Pilihan Nudge dan Widest berupa daftar tetap; nilai lain hanya bisa lewat `settings.json` (ditampilkan sebagai pilihan terdekat).
- Belum diukur di Windows apakah setiap perubahan terlihat < 300 ms.
