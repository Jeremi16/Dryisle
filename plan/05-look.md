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
