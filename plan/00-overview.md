# Dryisle — Isle sebagai island di taskbar Windows 11

## Tujuan
Dryisle adalah fork crate `crates/isle-windows` dari https://github.com/zickrian/isle (Rust, Win32 + Direct2D + DirectComposition, tanpa webview).
Island dipindah dari notch di atas layar ke **taskbar di bawah**. Semua fitur (musik + lirik, timer, reminder,
kalender, clipboard/shelf, notifikasi, AI agents, assistant, usage, devices) tetap memakai kode Rust yang sama.

## Prinsip
- Stack tetap Rust: crate `windows` 0.101, Direct2D, DirectComposition. Tidak menambah webview/Tauri/Electron.
- **Mudah di-merge dari Isle**: Isle menjadi remote `upstream` di repo ini (riwayat git ikut, file tidak disalin manual).
  Struktur folder dan crate upstream tidak diubah atau dihapus. Crate yang tidak dipakai cukup dikeluarkan dari workspace.
  Yang diganti hanya nama binary dan identitas. Logika taskbar ditaruh di modul **baru**, dan perubahan di file upstream dibuat sekecil mungkin.
- Lisensi GPL-3.0-or-later: fork wajib GPL-3. Header SPDX dan copyright zickrian dipertahankan. `LICENSE` dan kredit di README sudah ada sejak commit pertama.

## Keputusan arsitektur
Island adalah **window overlay topmost** yang posisinya dihitung di atas area taskbar, bukan anak dari taskbar.
- Deskband (IDeskBand) sudah dihapus di Win11.
- `SetParent` ke `Shell_TrayWnd` rapuh: taskbar Win11 berbasis XAML dan sering hilang saat Explorer restart.
- Overlay + re-posisi berdasarkan event (TaskbarCreated, display change, DPI) adalah cara paling stabil.
- Window **berukuran pas dengan pill** (ditambah region `SetWindowRgn`), supaya tidak ada area window di atas ikon taskbar.
  `HTTRANSPARENT` tidak bisa dipakai: ia hanya meneruskan klik ke window di thread yang sama, bukan ke Explorer.
- Asumsi yang paling berisiko divalidasi dulu di fase **01a (spike)** sebelum kode inti diubah.

## Urutan fase
| File | Fase | Bergantung pada | Hasil akhir |
|---|---|---|---|
| `01-setup-fork.md` | Upstream remote, workspace, identitas, updater | — | Build lolos, jalan berdampingan dengan Isle, **tidak bisa update jadi Isle** |
| `01a-spike-taskbar-window.md` | Uji coba window di atas taskbar | 01 | Go/no-go: topmost, klik tembus, blur |
| `02-taskbar-probe.md` | Modul baca taskbar | 01, 01a | `taskbar::Probe` memberi slot + event |
| `03-anchor-layout.md` | Island menempel di taskbar | 02 | Pill tampil di taskbar, panel tumbuh ke atas |
| `04-interaction.md` | Input, klik tembus, tutup, sembunyi | 03 | Tidak pernah mengganggu taskbar/Start |
| `05-look.md` | Tampilan | 03 | Acrylic + fallback, transparency off, high contrast |
| `06-settings.md` | Setting posisi | 03, 04 | Pilihan posisi/offset/gaya |
| `07-packaging.md` | Installer, update ber-tanda tangan, CI | 01 | Setup exe + update minisign |
| `08-testing.md` | Matriks uji | semua | Checklist lolos |

Semua fase berurutan dan baru dikerjakan setelah 01 selesai (02 memakai workspace hasil 01).
Setelah 01a lolos, 05 dan 07 bisa dikerjakan paralel dengan 03–04, karena filenya berbeda (lihat daftar file di masing-masing fase).

## Windows 10
- **Target utama: Windows 11** (22H2+, taskbar XAML). Upstream juga hanya mendukung Windows 11.
- Di Windows 10 (taskbar Win32 lama), saat start Dryisle mengecek build OS (`RtlGetVersion`, build < 22000):
  - Probe taskbar memakai jalur Win32 klasik (`MSTaskListWClass` / `ReBarWindow32` untuk area app, `TrayNotifyWnd` untuk tray), tanpa UIA khusus Win11.
  - Kalau probe gagal, Dryisle **fallback ke mode notch atas** (perilaku upstream) dan menampilkan pemberitahuan sekali:
    "Mode taskbar belum didukung di Windows 10 ini; Dryisle tampil di atas layar."
  - Fitur yang butuh API Win11 (Mica, sebagian backdrop) memakai fallback dari fase 05.
- Status di README: "Windows 10: best effort, tidak diuji rutin".

## Definition of done (keseluruhan)
- Island closed tampil sebagai pill di dalam taskbar monitor utama, tidak menimpa ikon app, tray, Start, maupun flyout.
- Klik ke ikon taskbar di sebelah pill tidak pernah tertelan.
- Hover/klik membuka panel ke atas dengan animasi spring upstream (arah dibalik).
- Tahan terhadap: Explorer restart/hang, ganti DPI, ganti alignment, auto-hide, fullscreen, monitor dicabut, sleep/resume.
- CPU idle ≈ 0%: tidak ada polling cepat.
- Update hanya menerima file yang ditandatangani kunci Dryisle.
- Semua unit test platform-free upstream lolos, ditambah test baru untuk perhitungan posisi.
