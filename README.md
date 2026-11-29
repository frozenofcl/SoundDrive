# SoundDrive (Rust + egui)

A Windows desktop audio enhancement console built in Rust with `eframe` / `egui`, featuring a `#BD0000` dark studio UI, 13 factory presets, 5 enhancement faders, and an interactive 10-band parametric equalizer.

## Features

- **Monochrome Black & White Studio Console**: Resizable landscape Windows desktop workspace (`1000 × 632` default, native dark titlebar, `SoundDrive.png`-derived monochrome taskbar & toolbar logo) with hairline surfaces and zero color clutter.
- **Rotary Power Core & Stereo Telemetry**: 24-tick radial power orb, 18-segment L/R peak-hold output meters with dBFS readout, live parameter chips (`GAIN`, `Q`, `NORM`, `BAL`), and instant **A/B Compare** bypass.
- **5 Core Enhancement Modules**: `Clarity`, `Ambience`, `Surround Sound`, `Dynamic Boost`, and `Bass Boost` with custom monochrome precision sliders (drag, scroll wheel, double-click to zero).
- **Interactive 10-Band Parametric Equalizer**:
  - Real-time logarithmic frequency response curve (`20 Hz – 20 kHz`) with monochrome area fog, bypass ghost curve, and selectable analyzer view (`BARS` / `FFT` / `CURVE`).
  - Direct graph interaction with crosshair guides and cross-highlighted fader hover feedback.
  - 10 machined bipolar vertical faders (`+12 dB` to `-12 dB`) with `+6 / 0 / -6` tick graduations.
- **Presets & Persistence**: All 13 factory presets (`General`, `Music`, `Voice`, `Volume Boost`, `Gaming`, `Classic Processing`, `Light Processing`, `Bass Boost`, `Streaming Video`, `Movies`, `TV`, `Transcription`, `Default`), modified indicator with one-click revert, and custom user preset save/delete + JSON clipboard export/import.
- **Windows System Tray**: Native tray icon with left-click show/hide/focus, close-to-tray behavior (configurable in Settings), live status tooltip, and right-click menu (`Power`, `A/B Dry Bypass`, `Presets` submenu, `Exit SoundDrive`).
- **Settings Overlay**: Adjust `Master Gain`, `Normalization`, `Stereo Balance`, `EQ Filter Q`, toggle the spectrum analyzer or close-to-tray behavior, or restore factory defaults.

## Keyboard Shortcuts

- `Space` — Toggle SoundDrive Power On/Off
- `B` — Toggle A/B Dry Bypass
- `[` / `]` — Previous / Next Preset
- `Esc` — Close active modal

## Project Structure

```text
├── Cargo.toml
├── docs/
│   ├── MECHANICS.md
│   └── mechanics.json
└── src/
    ├── main.rs          # CLI (--screenshot) & eframe entry point
    ├── app.rs           # Application state, titlebar, device & preset decks
    ├── dsp.rs           # Parametric EQ math, spectrum & stereo meter simulation
    ├── presets.rs       # Factory presets, validation, JSON import/export & persistence
    └── ui/
        ├── mod.rs
        ├── theme.rs     # Color palette, layout metrics & style configuration
        ├── icons.rs     # Custom vector icons via egui::Painter
        ├── power.rs     # Power core hero, L/R meters & custom horizontal slider
        ├── effects.rs   # 5 enhancement faders rack
        ├── equalizer.rs # Interactive EQ response graph & bipolar vertical faders
        └── modals.rs    # Settings & preset save/share overlays
```

## Build & Run

```powershell
cargo test
cargo clippy -- -D warnings
cargo run --release
```

To capture a headless screenshot of the rendered UI:

```powershell
cargo run -- --screenshot preview.png
```
