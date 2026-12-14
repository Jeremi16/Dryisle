# Dryisle — Isle sebagai island di taskbar Windows 11

## Tujuan
Fork `crates/isle-windows` dari https://github.com/zickrian/isle (Rust, Win32 + Direct2D + DirectComposition, tanpa webview).
Island dipindah dari notch di atas layar ke **taskbar di bawah**. Semua fitur (musik + lirik, timer, reminder,
kalender, clipboard/shelf, notifikasi, AI agents, assistant, usage, devices) tetap pakai kode Rust yang sama.

## Prinsip
- Stack tetap Rust: crate `windows`, Direct2D, DirectComposition. Tidak menambah webview/Tauri/Electron.
- Ubah sesedikit mungkin dari upstream supaya update dari Isle mudah di-merge. Logika taskbar ditaruh di modul baru.
- Lisensi GPL-3.0-or-later: fork wajib GPL-3, header SPDX dan copyright zickrian dipertahankan, kredit ada di README.

## Keputusan arsitektur
Island adalah **window overlay topmost** yang posisinya dihitung di atas area taskbar, bukan anak dari taskbar.
- Deskband (IDeskBand) sudah dihapus di Win11.
- `SetParent` ke `Shell_TrayWnd` rapuh: taskbar Win11 berbasis XAML dan sering hilang saat Explorer restart.
- Overlay + re-posisi saat ada event (TaskbarCreated, display change, DPI) adalah cara paling stabil.

## Urutan fase (satu file per fase, kerjakan berurutan)
| File | Fase | Hasil akhir |
|---|---|---|
| `01-setup-fork.md` | Setup workspace dan rename | `cargo build` lolos, app jalan identik dengan Isle |
| `02-taskbar-probe.md` | Modul baca taskbar | `taskbar::Probe` memberi rect slot yang valid + event |
| `03-anchor-layout.md` | Island menempel di taskbar | Pill closed tampil di taskbar, panel tumbuh ke atas |
| `04-interaction.md` | Input, click-through, hide | Hover/klik benar, tidak mengganggu taskbar |
| `05-look.md` | Tampilan menyatu dengan taskbar | Mica/Acrylic, tema terang/gelap |
| `06-settings.md` | Setting posisi | Pilihan posisi, offset, monitor |
| `07-packaging.md` | Installer dan update | Setup exe + self-update ke repo sendiri |
| `08-testing.md` | Matriks uji | Checklist lolos semua |

Fase 02 bisa dikerjakan paralel dengan 01 (modul baru, tidak menyentuh file lain). Fase 03–06 berurutan.

## Definition of done (keseluruhan)
- Island closed tampil sebagai pill di dalam taskbar monitor utama, tidak menimpa ikon app maupun tray.
- Hover/klik membuka panel ke atas dengan animasi spring upstream (arah dibalik).
- Tahan terhadap: Explorer restart, ganti DPI, ganti alignment taskbar, auto-hide, fullscreen, monitor dicabut.
- Semua unit test platform-free upstream lolos, ditambah test baru untuk perhitungan posisi.
