# 03 — Island menempel di taskbar, panel tumbuh ke atas

## File upstream yang diubah
| File | Perubahan |
|---|---|
| `src/layout.rs` | Tambah `Anchor { Top, Bottom }`. Ukuran closed untuk Bottom = tinggi slot dikurangi padding (±6 px CSS di atas/bawah), sudut pill penuh. Ukuran open/alert/voice tetap dari upstream. |
| `src/shape.rs` | `Outline`: "shoulders" notch hanya untuk Top. Bottom = rounded rect / pill. Pastikan mask tidak mengasumsikan y=0 sebagai tepi tempel. |
| `src/win/island.rs` | `place()` / `hang()` / `target_for()`: posisi dari `Slot`. Closed = tepat di slot. Open/Alert/Voice: tepi **bawah** sejajar tepi atas taskbar (+gap 8 px), center-x mengikuti center slot dan di-clamp ke work area monitor. |
| `src/spring.rs`, `src/motion.rs` | Animasi tumbuh dari bawah ke atas: interpolasi rect dengan bottom tetap, bukan top. Cari asumsi `top = 0`/`y = 0` dan jadikan parameter. |
| `src/win/space.rs` | Nonaktifkan (appbar strip di atas tidak diperlukan). Setting "Its own space" disembunyikan. |
| `src/win/osd.rs`, `src/toast.rs` | Alert/OSD muncul dari pill di taskbar ke atas. |

Untuk taskbar di sisi atas (jarang di Win11, tapi ada lewat tweak), pakai `Anchor::Top` dengan jangkar = tepi bawah taskbar. Taskbar kiri/kanan: tidak didukung, fallback ke notch atas upstream.

## Z-order
- Window: `WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST` (+ layered/DComp seperti upstream).
- Taskbar Win11 sering "merebut" topmost saat diklik. Saat `EVENT_SYSTEM_FOREGROUND` atau setelah klik di taskbar, panggil ulang `SetWindowPos(HWND_TOPMOST, SWP_NOACTIVATE|SWP_NOMOVE|SWP_NOSIZE)`, di-throttle.
- Saat `TaskbarCreated`: hancurkan lalu buat ulang window kalau perlu.

## Konten closed
Ruang lebih sempit (±40 px tinggi). Prioritas tampilan: jam → lagu yang diputar (cover kecil + judul berjalan) → timer → dua aktivitas sekaligus. Lebar pill dinamis sesuai isi, dibatasi oleh lebar slot dari fase 02.

## Selesai bila
- Pill tampil di dalam taskbar, rata vertikal, di slot yang benar.
- Open/alert/voice tumbuh ke atas dengan spring, tidak keluar dari layar.
- Ganti jumlah app terbuka → pill bergeser dengan mulus (animasi x, bukan lompat).
