# FxSound Architecture and Audio Mechanics

Extracted through decompilation of `C:\Program Files\FxSound LLC\FxSound\FxSound.exe` (x86_64 PE) using Ghidra deep-mode decompiler and clean-room analysis.

## 1. Equalizer Configuration

- **Function**: `sub_140013630` (Address: `0x140013630`)
- **Number of Bands**: 10 parametric/peaking EQ bands.
- **Default Center Frequencies**:
  - Band 1: 62.5 Hz ("Hyper-low Bass - First band for very low frequencies down to 20 Hz")
  - Band 2: 121.5 Hz ("Super-low Bass")
  - Band 3: 225.0 Hz ("Center of your Bass sound")
  - Band 4: 416.5 Hz ("Low end of your mid-range")
  - Band 5: 770.5 Hz ("Focal point of low-mid-range")
  - Band 6: 1425.0 Hz ("Center mid-range band")
  - Band 7: 2645.0 Hz ("High-mid-range")
  - Band 8: 4895.0 Hz ("Lower end of high-end range")
  - Band 9: 9060.0 Hz ("Core high-end range")
  - Band 10: 13885.0 Hz ("Highest range of average human hearing")
- **Gain Range**: -12.0 dB to +12.0 dB (`sub_140013630`).
- **Filter Q**: Default 1.0 (`FUN_14004dd60`).

## 2. Audio Effects Processing

- **Function**: `FUN_1400039e0` (Address: `0x1400039e0`)
- **Core Effects**: 5 audio enhancement DSP modules.
  1. **Clarity**: High-end presence enhancement and harmonic excitation (scale 0.0 to 10.0, internal 0 to 120).
  2. **Ambience**: Controlled reverberation and spatial smoothing (scale 0.0 to 10.0, internal 0 to 120).
  3. **Surround Sound**: Stereo expansion and Haas-effect widening (scale 0.0 to 10.0, internal 0 to 120).
  4. **Dynamic Boost**: Multi-band compression and responsive leveling (scale 0.0 to 10.0, internal 0 to 120).
  5. **Bass Boost**: Low-frequency psychoacoustic enhancement (scale 0.0 to 10.0, internal 0 to 120).

## 3. UI, Power Controls, and Window Hierarchy

- **Function**: `FUN_14002e690` (Address: `0x14002e690`)
- **Components**:
  - `FxMainWindow` and `FxLiteView`
  - `FxPowerButton` ("powerButton", IEC 5009 symbol)
  - `menuButton` (hamburger icon)
  - `Minimize Button`
- **Default Power State**: `power="1"` (active/on).

## 4. Application Properties & Factory Presets

- **Function**: `FUN_14004dd60` (Address: `0x14004dd60`)
- **Properties XML**:
  - `power`: "1"
  - `hotkeys`: "1"
  - `preset`: "General"
  - `cmd_on_off`: 393297
  - `cmd_open_close`: 393285
  - `cmd_next_preset`: 393281
  - `cmd_previous_preset`: 393306
  - `cmd_change_output`: 393303
- **Max User Presets**: 120 (`FUN_14004dd60`).
- **Factory Presets**: General, Music, Voice, Volume Boost, Gaming, Classic Processing, Light Processing, Bass Boost, Streaming Video, Movies, TV, Transcription, Default.
- **Master Gain**: 0.0 dB.
- **Normalization**: 0.0.
- **Balance**: 0.0 (Left/Right center).

## 5. Window Display Bounds

- **Window Width**: 420 px (estimated based on JUCE layout constants).
- **Window Height**: 680 px (estimated based on JUCE layout constants).
- **Color Scheme**: Deep dark `#111215` / `#16181b` with vibrant cyan accent `#23b6eb` and red `#e03131`.
