# 05 — Tampilan menyatu dengan taskbar

Bergantung pada: 03 (dan hasil backdrop dari spike 01a). File: `src/win/glass.rs`, `src/aura.rs`, `src/win/theme.rs`, plus modul baru `src/win/taskbar/look.rs`.

## Gaya pill closed (setting `taskbar.style`)
- **Black** (default): hitam pekat, sudut penuh. Tidak butuh blur, jadi selalu jalan.
- **Blend**: mengikuti taskbar, dengan border tipis 1 px warna sistem.

## Backdrop dengan fallback berlapis
Urutan yang dicoba diambil dari hasil spike 01a. Fallback dipilih saat start dan dicek ulang saat `WM_SETTINGCHANGE` / `WM_DWMCOMPOSITIONCHANGED`:
1. `DWMWA_SYSTEMBACKDROP_TYPE = DWMSBT_TRANSIENTWINDOW` (Acrylic resmi, Win11 22H2+).
2. Mekanisme glass upstream (`src/win/glass.rs`).
3. Tanpa blur: warna solid semi-transparan (DirectComposition), dengan warna dari `UISettings.GetColorValue(Background)` dan alpha 85%.
Pilihan aktif di-log sekali. Panel open boleh memakai backdrop yang berbeda dari pill.

## Transparency effects off
Baca `HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize\EnableTransparency` (atau `UISettings.AdvancedEffectsEnabled`). Kalau off: semua backdrop **solid** (opsi 3 dengan alpha 100%), tanpa blur dan tanpa aura/glow.

## High contrast
`SystemParametersInfoW(SPI_GETHIGHCONTRAST)` → `HCF_HIGHCONTRASTON`, dicek ulang saat `WM_SETTINGCHANGE`. Kalau aktif:
- Latar = `GetSysColor(COLOR_WINDOW)`, teks = `COLOR_WINDOWTEXT`, border 2 px = `COLOR_HIGHLIGHT`/`COLOR_WINDOWTEXT`.
- Tanpa blur, gradien, cover art tint, atau glow. Ikon dalam warna teks.
- Fokus keyboard terlihat jelas.

## Lain-lain
- Tema terang/gelap: `src/win/theme.rs` upstream, diperbarui saat `ImmersiveColorSet`.
- Ukuran font/ikon closed diambil dari tinggi slot (jangan hard-code 48 px).
- Hover: sedikit lebih terang + scale 1.03 (dilewati kalau high contrast).
- "Animation effects" off (`SPI_GETCLIENTAREAANIMATION`) → tanpa spring, langsung ke posisi akhir.

## Selesai bila
Ada screenshot untuk setiap kombinasi:
- terang/gelap × black/blend × DPI 100/150%;
- transparency off;
- high contrast (Aquatic dan Desert).
Semua rapi, tidak blur, dan tidak terpotong.

## Hasil (fase 05, belum dites di Windows)

Sebagian besar isi fase ini ternyata **sudah ada di Isle**, jadi dipakai apa adanya:
- **Fallback backdrop berlapis** (`win/island.rs`, `backdrop_on`): glass dengan blur → glass "smoked" tanpa blur (PC tanpa GPU, remote, Windows 10) → solid saat Transparency effects off atau energy saver. Dicek ulang saat `WM_SETTINGCHANGE`/`WM_THEMECHANGED`/`WM_DWMCOLORIZATIONCOLORCHANGED`. Isle sudah berjalan sebagai window topmost, jadi glass-nya terbukti jalan di window topmost.
- **High contrast** (`theme::follow_looks`, `look::contrast_paint`): tanpa glass, warna `COLOR_WINDOW`/`COLOR_WINDOWTEXT`, garis tepi dengan warna teks, accent = `COLOR_HIGHLIGHT`.
- **Animation effects off** (`animations_on`): tanpa spring; dock langsung ke posisi akhir (fase 03).
- **Gaya Black/Blend**: Black = look `Black` Isle (default, dengan hairline tipis); Blend = look `Glass` Isle (blur mengikuti apa yang ada di belakang, dengan rim tipis). Sudah bisa dipilih di menu klik kanan → Island. Nama setting `taskbar.style` dibuat di fase 06.
- **DWMSBT_TRANSIENTWINDOW tidak dipakai**: backdrop DWM mengisi seluruh region window dengan sudut kasar di ujung pill, sedangkan glass Isle mengikuti bentuk pill.

**Baru (hanya saat menempel di taskbar):**
- Pill closed sedikit lebih terang saat di-hover (putih 7% di atas isinya), kecuali saat high contrast.
- High contrast atau Transparency effects off: tanpa cahaya di tepi alert (aura). High contrast: tanpa wash warna cover di belakang lirik.
- Taskbar yang lebih pendek dari pill (tombol kecil) diperlakukan seperti slot tidak muat: pill disimpan.
- Isian yang dipakai ditulis ke `taskbar.log` sekali dan setiap kali berubah ("island fill: ...") (`win/taskbar/look.rs`).

**Batas v0.1:**
- Scale 1.03 saat hover tidak dibuat: region window memotong pill yang membesar. Hanya efek lebih terang.
- Pill selalu gelap seperti Isle; Blend di taskbar mode terang belum mengikuti warna terang taskbar.
- Ukuran font/ikon closed tetap dari Isle (pill 28 px CSS), tidak diturunkan dari tinggi slot.
- High contrast: garis tepi 1 px warna teks (cara Isle), bukan 2 px `COLOR_HIGHLIGHT`. Glow teks assistant belum dimatikan.
- Screenshot per kombinasi belum ada (perlu Windows).
