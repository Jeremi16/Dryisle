# 08 — Matriks uji

## Otomatis
- `cargo test --workspace` (test upstream + `taskbar_math`).
- `cargo clippy --all-targets -- -D warnings`.

## Manual (centang semua)
### Taskbar
- [ ] Rata tengah, 2 app terbuka
- [ ] Rata tengah, 15+ app (celah sempit → pill mengecil / sembunyi)
- [ ] Rata kiri
- [ ] Widgets on/off, Search box vs ikon vs hidden
- [ ] Auto-hide on
- [ ] Explorer di-kill (`taskkill /f /im explorer.exe`) lalu jalan lagi → pill kembali dalam < 2 dtk

### Display
- [ ] DPI 100 / 125 / 150 / 175%
- [ ] Ganti DPI saat app jalan
- [ ] Dua monitor, taskbar utama di kiri/kanan; cabut monitor sekunder
- [ ] Resolusi berubah (proyektor)

### Perilaku
- [ ] Klik ikon app di sebelah pill tetap berfungsi
- [ ] Hover lewat cepat tidak membuka; hover diam membuka
- [ ] Panel open tidak keluar layar di semua posisi
- [ ] Fullscreen video / game → sembunyi
- [ ] Start menu dibuka saat panel open → panel tutup
- [ ] Tema terang ↔ gelap saat jalan
- [ ] Musik (Spotify/browser) + lirik, timer, alert notifikasi, volume OSD, Caps Lock, charging
- [ ] Claude Code / Codex hook bertanya lewat island
- [ ] Jalan bersamaan dengan Isle asli tanpa konflik

### Resource
- [ ] Idle CPU ≈ 0%, tidak polling UIA terus-menerus saat tidak ada perubahan
- [ ] Memori sebanding dengan upstream
