# 03 — Island menempel di taskbar, panel tumbuh ke atas

Bergantung pada: 02. Semua path relatif ke `crates/isle-windows/`.

## File upstream yang diubah (sekecil mungkin; logika baru di modul `win/taskbar`)
| File | Perubahan |
|---|---|
| `src/layout.rs` | Tambah `Anchor { Top, Bottom }`. Ukuran closed untuk Bottom = tinggi slot dikurangi padding (±6 px CSS atas/bawah), sudut pill penuh. Ukuran open/alert/voice tetap dari upstream. |
| `src/shape.rs` | `Outline`: "shoulders" notch hanya untuk Top. Bottom = rounded rect/pill. Pastikan mask tidak menganggap y=0 sebagai tepi tempel. |
| `src/win/island.rs` | `place()` / `hang()` / `target_for()`: posisi dari `Slot`. Closed = tepat di slot. Open/Alert/Voice: tepi **bawah** sejajar tepi atas taskbar (+gap 8 px), center-x mengikuti slot dan di-clamp ke work area. Region `SetWindowRgn` (sudah ada di upstream sekitar `island.rs:2938`) dipakai sesuai outline baru. |
| `src/spring.rs`, `src/motion.rs` | Tumbuh dari bawah ke atas: interpolasi rect dengan bottom tetap. Cari asumsi `top = 0` dan jadikan parameter. |
| `src/win/space.rs` | Tidak dipakai dalam mode taskbar (appbar strip atas). Kodenya tetap ada untuk mode fallback notch. |
| `src/win/osd.rs`, `src/toast.rs` | Alert/OSD muncul dari pill ke atas. |

Taskbar di sisi atas: `Anchor::Top` dengan jangkar di tepi bawah taskbar. Taskbar di kiri/kanan, Windows 10 yang gagal di-probe, atau `fallback_notch`: kembali ke mode notch upstream.

## Ukuran window
- **Closed**: rect window = rect pill (tidak lebih), ditambah region rounded. Tidak ada piksel window di atas ikon taskbar.
- **Open/Alert/Voice**: window membesar ke atas. Bagian yang menutupi taskbar tetap hanya selebar pill (outline berbentuk "leher" pill → panel), atau panel melayang dengan gap 8 px tanpa menyentuh taskbar. Pilih berdasarkan hasil spike 01a.

## Z-order (sesuai hasil 01a)
- `WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST`, ditambah DComp seperti upstream.
- Re-assert topmost (`SetWindowPos(HWND_TOPMOST, SWP_NOACTIVATE|SWP_NOMOVE|SWP_NOSIZE)`) hanya saat `EVENT_SYSTEM_FOREGROUND`, `TaskbarCreated`, atau resume. Di-throttle maksimal 1x per 250 ms, dan tidak dijalankan saat flyout sistem terbuka (lihat 04).
- `TaskbarCreated`: posisikan ulang. Buat ulang window hanya kalau spike membuktikan memang perlu.

## Konten closed
Prioritas: jam → lagu (cover kecil + judul berjalan) → timer → dua aktivitas. Lebar pill dinamis, dibatasi lebar slot.

## Selesai bila
- Pill tampil rata vertikal di slot yang benar.
- Open/alert/voice tumbuh ke atas dengan spring dan tidak keluar layar.
- Jumlah app berubah → pill bergeser dengan animasi x.
- File `examples/taskbar_spike.rs` dihapus.
