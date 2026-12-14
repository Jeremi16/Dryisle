# 05 — Tampilan menyatu dengan taskbar

- Closed pill: pilih salah satu dari dua gaya (diatur di setting):
  - **Black** (default, rasa "island"): hitam pekat, sudut penuh.
  - **Blend**: transparan/acrylic mengikuti taskbar, dengan border tipis 1 px warna sistem.
- Panel open: pakai glass/blur upstream (`src/win/glass.rs`, `src/aura.rs`), backdrop `DWMSBT_TRANSIENTWINDOW` (Acrylic) jika tersedia.
- Tema terang/gelap: baca `SystemUsesLightTheme` (`src/win/theme.rs` upstream) dan perbarui saat `WM_SETTINGCHANGE "ImmersiveColorSet"`.
- Ukuran font dan ikon closed diturunkan agar muat di tinggi taskbar (cek taskbar "small icons" lewat tweak; tinggi diambil dari slot, jangan hard-code 48).
- Hover state: sedikit terang + scale 1.03 dengan spring yang sama.
- Respect "Animation effects" off (`SPI_GETCLIENTAREAANIMATION`) → tanpa spring, langsung lompat.

## Selesai bila
Screenshot pill dalam mode terang dan gelap, gaya black dan blend, DPI 100% dan 150%, semuanya rapi (tidak blur, tidak terpotong).
