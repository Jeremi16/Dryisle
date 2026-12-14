# 08 — Matriks uji

## Otomatis
- `cargo test --workspace` (test upstream + `taskbar_math`).
- `cargo clippy -p isle-windows --all-targets -- -D warnings`.
- Test updater: verifikasi minisign (file valid, 1 byte diubah, kunci salah, downgrade).

## OS
- [ ] Windows 11 23H2
- [ ] Windows 11 24H2
- [ ] Windows 11 25H2 / Insider terbaru (kalau ada)
- [ ] Windows 10 22H2: mode taskbar jalan **atau** fallback ke notch dengan pesan yang jelas, tidak crash

Di setiap OS, catat nama class UIA/tray yang ditemukan (dari log probe).

## Taskbar
- [ ] Rata tengah, 2 app terbuka
- [ ] Rata tengah, 15+ app (celah sempit → pill mengecil / sembunyi)
- [ ] Rata kiri
- [ ] Widgets on/off, Search box / ikon / hidden
- [ ] Auto-hide on
- [ ] Explorer restart (`taskkill /f /im explorer.exe`, lalu `start explorer`) → pill kembali dalam < 2 dtk
- [ ] Explorer hang (bekukan dengan debugger atau `Suspend` lewat Process Explorer) → Dryisle tetap responsif, pill sembunyi, lalu pulih setelah Explorer di-resume

## Start, Search, flyout
- [ ] Start menu terbuka → tidak tertutup pill, panel island tertutup
- [ ] Search terbuka → sama
- [ ] Quick Settings, Notification Center, kalender jam → sama
- [ ] Menu klik kanan taskbar dan jump list app → tidak tertutup pill
- [ ] Alert yang datang saat flyout terbuka ditunda, lalu tampil setelahnya

## Display dan daya
- [ ] DPI 100 / 125 / 150 / 175%, ganti DPI saat app jalan
- [ ] Dua monitor (opsi `Primary`, `All`, `Cursor`); cabut monitor sekunder
- [ ] Resolusi berubah (proyektor)
- [ ] Sleep → resume: pill di posisi yang benar, tidak dobel
- [ ] Hibernate → resume
- [ ] Lock → unlock

## Perilaku
- [ ] Klik ikon app tepat di sebelah pill dan di sudut transparan pill → sampai ke taskbar
- [ ] Klik di luar panel menutup panel (termasuk klik di taskbar dan di desktop)
- [ ] Hover lewat cepat tidak membuka; hover diam membuka
- [ ] Panel open tidak keluar layar di semua posisi
- [ ] Fullscreen video / game → sembunyi
- [ ] Tema terang ↔ gelap; transparency off; high contrast
- [ ] Musik + lirik, timer, alert notifikasi, volume OSD, Caps Lock, charging
- [ ] Claude Code / Codex hook bertanya lewat island
- [ ] Jalan bersamaan dengan Isle asli tanpa konflik

## Update
- [ ] Build dengan feature `updater` off tidak menghubungi GitHub
- [ ] Update valid terpasang; update yang dirusak, salah kunci, atau versi lama ditolak dengan pesan

## Resource
- [ ] Idle CPU ≈ 0% (tidak ada timer < 30 dtk saat idle; cek dengan Process Explorer / WPR)
- [ ] Mouse hook hanya terpasang saat panel terbuka
- [ ] Memori sebanding dengan upstream
