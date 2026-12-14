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

## Hasil (branch Jeremi-Fase03JendelaPill)
Spike 01a belum dijalankan di Windows, jadi untuk setiap pilihan yang bergantung padanya dipakai opsi yang paling disukai plan, dan semuanya mudah dibalik:
- **Klik tembus**: memakai region `SetWindowRgn` seukuran bentuk pill/panel (kode upstream), bukan `HTTRANSPARENT`. Saat docked, region tidak lagi mencakup kolom di atas pill.
- **Open/alert/voice**: panel melayang 8 px di atas taskbar dan tidak menyentuh tombol taskbar (`dock::OPEN_GAP`).
- **Z-order**: `HWND_TOPMOST` dipasang ulang saat `EVENT_SYSTEM_FOREGROUND`, `TaskbarCreated` dan resume, maksimal 1x per 250 ms (`taskbar/follow.rs`). Deteksi flyout belum ada (fase 04).
- **Pemutus**: `DRYISLE_TASKBAR=0` mengembalikan island ke atas layar seperti Isle.

Cara kerjanya berbeda dari tabel di atas: `layout.rs`, `shape.rs`, `spring.rs`, `motion.rs` tidak diubah. Jendela island tetap seperti upstream (sebesar island terbesar, bentuk digambar dari atas, region untuk klik). Yang berubah adalah posisi jendela: tiap frame jendela dipindah supaya tepi bawah bentuk berada di sebuah garis (`taskbar/dock.rs`). Saat tertutup garisnya di tengah slot taskbar; saat terbuka garisnya 8 px di atas taskbar, jadi panel tumbuh ke atas. Garis dan posisi x memakai spring, sehingga pill bergeser beranimasi saat slot pindah (app dibuka atau ditutup). Panel di-clamp agar tetap di layar. Taskbar di atas: tepi atas bentuk yang ditempel, dan panel tumbuh ke bawah.

Perubahan di file upstream:
- `win/island.rs`: field `dock`, bentuk dipaksa Pill saat docked (`docked_settings`), `place` tidak memindah jendela, `hang` dilewati, region tanpa kolom di atas pill, lebar pill closed dibatasi lebar slot, dan spring dock ikut di `frame`/`moving`.
- `win/mod.rs`: watcher dijalankan untuk jendela island; `SLOTS_MESSAGE`, `RAISE_TIMER`; `replace()` memilih dock untuk display island; strip atas dan "reveal in fullscreen" mati saat docked.
- `win/behaviour.rs`: auto-hide mati saat docked. `win/copies.rs`: tidak ada salinan di display lain saat docked.

Batasan v0.1:
- "All displays": hanya island utama yang ada di taskbar display-nya; salinan di display lain dimatikan selama docked.
- Taskbar auto-hide: pill tetap di tempat taskbar saat taskbar muncul, termasuk ketika taskbar sedang tersembunyi.
- Slot yang ditebak (nama UIA tidak cocok, Windows 10, Explorer hang) tidak memicu docking; island tetap di atas. Dock yang sudah ada tetap di tempatnya.
- Konten closed tetap dari upstream, hanya lebarnya dibatasi slot. Urutan prioritas (jam → lagu → timer → dua aktivitas) belum dibuat.
- Saat start, island sempat muncul sebentar di atas sebelum slot pertama datang.
- `examples/taskbar_spike.rs` tidak perlu dihapus karena memang belum pernah dibuat.
