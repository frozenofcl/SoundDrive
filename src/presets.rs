use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

/// Maximum user-saved presets supported.
pub const MAX_USER_PRESETS: usize = 120;

/// Identifiers for the five core sound enhancement modules.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffectKind {
    Clarity,
    Ambience,
    Surround,
    DynamicBoost,
    BassBoost,
}

impl EffectKind {
    pub const ALL: [EffectKind; 5] = [
        EffectKind::Clarity,
        EffectKind::Ambience,
        EffectKind::Surround,
        EffectKind::DynamicBoost,
        EffectKind::BassBoost,
    ];

    pub fn label(self) -> &'static str {
        match self {
            EffectKind::Clarity => "Clarity",
            EffectKind::Ambience => "Ambience",
            EffectKind::Surround => "Surround Sound",
            EffectKind::DynamicBoost => "Dynamic Boost",
            EffectKind::BassBoost => "Bass Boost",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            EffectKind::Clarity => "Enhances high-end fidelity and vocal presence",
            EffectKind::Ambience => "Controlled reverberation and spatial depth",
            EffectKind::Surround => "Expansive 3D stereo field widening",
            EffectKind::DynamicBoost => "Multi-band loudness leveling and punch",
            EffectKind::BassBoost => "Deep low-end psychoacoustic impact",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct EqBand {
    pub cf: f32,
    pub gain: f32,
}

impl EqBand {
    pub fn new(cf: f32, gain: f32) -> Self {
        Self { cf, gain }
    }

    /// Formats center frequency cleanly for compact UI labels (e.g., "62.5", "450", "2.7k", "13k").
    pub fn freq_label(&self) -> String {
        if self.cf >= 1000.0 {
            let khz = self.cf / 1000.0;
            if (khz - khz.round()).abs() < 0.05 {
                format!("{:.0}k", khz.round())
            } else {
                format!("{:.1}k", khz)
            }
        } else if (self.cf - self.cf.round()).abs() >= 0.25 && self.cf < 100.0 {
            format!("{:.1}", self.cf)
        } else {
            format!("{:.0}", self.cf.round())
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Preset {
    pub name: String,
    #[serde(default)]
    pub is_factory: bool,
    pub clarity: f32,
    pub ambience: f32,
    pub surround: f32,
    pub dynamic_boost: f32,
    pub bass_boost: f32,
    pub bands: Vec<EqBand>,
}

impl Preset {
    pub fn effect(&self, kind: EffectKind) -> f32 {
        match kind {
            EffectKind::Clarity => self.clarity,
            EffectKind::Ambience => self.ambience,
            EffectKind::Surround => self.surround,
            EffectKind::DynamicBoost => self.dynamic_boost,
            EffectKind::BassBoost => self.bass_boost,
        }
    }

    pub fn effect_mut(&mut self, kind: EffectKind) -> &mut f32 {
        match kind {
            EffectKind::Clarity => &mut self.clarity,
            EffectKind::Ambience => &mut self.ambience,
            EffectKind::Surround => &mut self.surround,
            EffectKind::DynamicBoost => &mut self.dynamic_boost,
            EffectKind::BassBoost => &mut self.bass_boost,
        }
    }

    pub fn reset_effects(&mut self) {
        self.clarity = 0.0;
        self.ambience = 0.0;
        self.surround = 0.0;
        self.dynamic_boost = 0.0;
        self.bass_boost = 0.0;
    }

    /// Returns true when all effects and EQ gains match `other` within floating-point tolerance.
    pub fn matches_tuning(&self, other: &Preset) -> bool {
        const EPS: f32 = 1e-3;
        if (self.clarity - other.clarity).abs() > EPS
            || (self.ambience - other.ambience).abs() > EPS
            || (self.surround - other.surround).abs() > EPS
            || (self.dynamic_boost - other.dynamic_boost).abs() > EPS
            || (self.bass_boost - other.bass_boost).abs() > EPS
            || self.bands.len() != other.bands.len()
        {
            return false;
        }

        self.bands
            .iter()
            .zip(other.bands.iter())
            .all(|(a, b)| (a.cf - b.cf).abs() <= EPS && (a.gain - b.gain).abs() <= EPS)
    }

    pub fn sanitized(mut self, as_user_preset: bool) -> Result<Self, String> {
        let trimmed = self.name.trim().to_string();
        if trimmed.is_empty() {
            return Err("Preset name cannot be empty.".to_string());
        }
        if self.bands.len() != 10 {
            return Err(format!("Preset must have 10 EQ bands (found {}).", self.bands.len()));
        }

        self.name = trimmed;
        if as_user_preset {
            self.is_factory = false;
        }
        self.clarity = self.clarity.clamp(0.0, 12.0);
        self.ambience = self.ambience.clamp(0.0, 12.0);
        self.surround = self.surround.clamp(0.0, 12.0);
        self.dynamic_boost = self.dynamic_boost.clamp(0.0, 12.0);
        self.bass_boost = self.bass_boost.clamp(0.0, 12.0);
        for band in &mut self.bands {
            band.cf = band.cf.clamp(20.0, 20_000.0);
            band.gain = band.gain.clamp(-12.0, 12.0);
        }
        Ok(self)
    }

    pub fn to_json_pretty(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn from_json_str(raw: &str) -> Result<Self, String> {
        let parsed: Preset =
            serde_json::from_str(raw).map_err(|e| format!("Invalid preset JSON: {e}"))?;
        parsed.sanitized(true)
    }
}

fn make_preset(
    name: &str,
    effects: [f32; 5],
    bands: [(f32, f32); 10],
) -> Preset {
    Preset {
        name: name.to_string(),
        is_factory: true,
        clarity: effects[0],
        ambience: effects[1],
        surround: effects[2],
        dynamic_boost: effects[3],
        bass_boost: effects[4],
        bands: bands
            .into_iter()
            .map(|(cf, gain)| EqBand::new(cf, gain))
            .collect(),
    }
}

/// Returns the 13 built-in SoundDrive factory presets.
pub fn default_factory_presets() -> Vec<Preset> {
    vec![
        make_preset(
            "General",
            [5.0, 0.0, 2.0, 6.0, 6.0],
            [
                (62.5, 0.0),
                (115.0, 0.0),
                (250.0, 1.0),
                (450.0, 2.0),
                (630.0, 0.0),
                (1250.0, -1.0),
                (2700.0, 0.0),
                (5300.0, -1.0),
                (7500.0, -2.0),
                (13000.0, 0.0),
            ],
        ),
        make_preset(
            "Music",
            [5.0, 3.5, 3.5, 2.0, 6.0],
            [
                (62.5, 0.0),
                (110.0, 2.0),
                (250.0, 2.0),
                (370.0, 1.0),
                (650.0, 0.0),
                (1200.0, 0.0),
                (2130.0, 0.0),
                (4550.0, -1.0),
                (6850.0, 0.0),
                (16000.0, 2.0),
            ],
        ),
        make_preset(
            "Voice",
            [7.2, 0.0, 0.0, 9.5, 0.0],
            [
                (62.5, 0.0),
                (115.734, -4.0),
                (214.311, -2.0),
                (396.85, 2.0),
                (734.867, 4.0),
                (1360.79, 5.0),
                (3430.8, 3.0),
                (5250.0, 3.0),
                (6300.0, 5.0),
                (11770.0, -11.0),
            ],
        ),
        make_preset(
            "Volume Boost",
            [3.2, 0.0, 2.0, 10.3, 3.5],
            [
                (62.5, 0.0),
                (101.0, 3.0),
                (240.0, 2.0),
                (396.85, 2.0),
                (734.867, 0.0),
                (1360.79, 0.0),
                (2519.84, 1.0),
                (4670.0, 1.0),
                (11760.0, 2.0),
                (16000.0, 2.0),
            ],
        ),
        make_preset(
            "Gaming",
            [3.5, 0.0, 0.0, 8.5, 3.5],
            [
                (62.5, 0.0),
                (128.75, 0.0),
                (238.311, 2.0),
                (444.0, 2.0),
                (805.0, 2.0),
                (1360.79, 0.0),
                (2519.84, -1.0),
                (4400.12, -1.0),
                (7930.48, 2.0),
                (12570.0, 2.0),
            ],
        ),
        make_preset(
            "Classic Processing",
            [6.0, 6.0, 3.5, 6.0, 7.0],
            [
                (62.5, 0.0),
                (115.734, 0.0),
                (214.311, 0.0),
                (396.85, 0.0),
                (734.867, 0.0),
                (1360.79, 0.0),
                (2519.84, 0.0),
                (4666.12, 0.0),
                (8640.48, 0.0),
                (13500.0, 0.0),
            ],
        ),
        make_preset(
            "Light Processing",
            [2.5, 3.5, 0.0, 0.5, 2.0],
            [
                (62.5, 0.0),
                (115.734, -1.0),
                (214.311, 1.0),
                (396.85, 1.0),
                (734.867, -1.0),
                (1360.79, -1.0),
                (2519.84, -2.0),
                (4666.12, -1.0),
                (8640.48, -1.0),
                (13600.0, 1.0),
            ],
        ),
        make_preset(
            "Bass Boost",
            [3.0, 3.5, 3.5, 2.0, 7.5],
            [
                (62.5, 0.0),
                (98.0, 3.0),
                (158.3, 3.0),
                (345.0, 2.0),
                (541.867, 1.0),
                (1170.0, -1.0),
                (2519.84, -1.0),
                (4666.12, -1.0),
                (8640.48, -1.0),
                (14650.0, 0.0),
            ],
        ),
        make_preset(
            "Streaming Video",
            [3.5, 0.0, 3.5, 5.4, 3.5],
            [
                (62.5, 0.0),
                (115.734, 0.0),
                (214.311, 0.0),
                (396.85, 0.0),
                (734.867, 1.0),
                (1360.79, 1.0),
                (2519.84, 1.0),
                (5350.0, -1.0),
                (8640.48, 0.0),
                (13800.0, 2.0),
            ],
        ),
        make_preset(
            "Movies",
            [6.0, 0.0, 5.0, 8.5, 3.5],
            [
                (62.5, 0.0),
                (115.734, 0.0),
                (250.0, 2.0),
                (396.85, 0.0),
                (734.867, 2.0),
                (1360.79, 2.0),
                (2519.84, 1.0),
                (5350.0, -1.0),
                (8640.48, 0.0),
                (13800.0, 2.0),
            ],
        ),
        make_preset(
            "TV",
            [5.0, 2.0, 5.0, 6.0, 4.5],
            [
                (62.5, 0.0),
                (115.734, 0.0),
                (250.0, 1.0),
                (396.85, 0.0),
                (734.867, 1.0),
                (1360.79, 0.0),
                (2519.84, 1.0),
                (5350.0, -1.0),
                (8640.48, -1.0),
                (13800.0, 2.0),
            ],
        ),
        make_preset(
            "Transcription",
            [10.0, 0.0, 0.0, 11.5, 7.5],
            [
                (62.5, 0.0),
                (86.0, -12.0),
                (250.0, 7.0),
                (293.0, 2.0),
                (615.0, -1.0),
                (1320.0, 7.0),
                (3430.0, 0.0),
                (4630.0, 10.0),
                (6360.0, 3.0),
                (11770.0, -12.0),
            ],
        ),
        make_preset(
            "Default",
            [0.0, 0.0, 0.0, 0.0, 0.0],
            [
                (62.5, 0.0),
                (121.5, 0.0),
                (225.0, 0.0),
                (416.5, 0.0),
                (770.5, 0.0),
                (1425.0, 0.0),
                (2645.0, 0.0),
                (4895.0, 0.0),
                (9060.0, 0.0),
                (13885.0, 0.0),
            ],
        ),
    ]
}

/// Resolves the OS config file path for user-created presets.
pub fn user_presets_path() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("APPDATA").map(|dir| PathBuf::from(dir).join("SoundDrive").join("user_presets.json"))
    }
    #[cfg(not(target_os = "windows"))]
    {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
            .map(|dir| dir.join("sounddrive").join("user_presets.json"))
    }
}

/// Loads factory presets merged with any persisted user presets on disk.
pub fn load_presets() -> Vec<Preset> {
    let mut presets = default_factory_presets();
    if let Some(path) = user_presets_path() {
        if let Ok(raw) = fs::read_to_string(path) {
            if let Ok(user_list) = serde_json::from_str::<Vec<Preset>>(&raw) {
                for preset in user_list.into_iter().take(MAX_USER_PRESETS) {
                    if let Ok(clean) = preset.sanitized(true) {
                        presets.push(clean);
                    }
                }
            }
        }
    }
    presets
}

/// Persists all non-factory user presets to disk.
pub fn save_user_presets(presets: &[Preset]) -> Result<PathBuf, String> {
    let path = user_presets_path().ok_or_else(|| "Could not determine config directory.".to_string())?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Failed to create config directory: {e}"))?;
    }

    let user_presets: Vec<&Preset> = presets
        .iter()
        .filter(|p| !p.is_factory)
        .take(MAX_USER_PRESETS)
        .collect();
    let json = serde_json::to_string_pretty(&user_presets)
        .map_err(|e| format!("Failed to serialize presets: {e}"))?;
    fs::write(&path, json).map_err(|e| format!("Failed to write presets file: {e}"))?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn factory_presets_count_and_bands() {
        let presets = default_factory_presets();
        assert_eq!(presets.len(), 13);
        for preset in &presets {
            assert!(preset.is_factory);
            assert_eq!(preset.bands.len(), 10, "Preset {} missing bands", preset.name);
        }
    }

    #[test]
    fn json_roundtrip_sanitizes_and_marks_user_preset() {
        let mut music = default_factory_presets()
            .into_iter()
            .find(|p| p.name == "Music")
            .unwrap();
        music.name = "  Late Night  ".to_string();
        music.bands[0].gain = 99.0;

        let raw = music.to_json_pretty().unwrap();
        let imported = Preset::from_json_str(&raw).unwrap();
        assert_eq!(imported.name, "Late Night");
        assert!(!imported.is_factory);
        assert_eq!(imported.bands[0].gain, 12.0);
    }

    #[test]
    fn matches_tuning_detects_edits() {
        let a = default_factory_presets().remove(0);
        let mut b = a.clone();
        assert!(a.matches_tuning(&b));
        b.clarity += 0.2;
        assert!(!a.matches_tuning(&b));
    }

    #[test]
    fn freq_label_and_json_validation() {
        assert_eq!(EqBand::new(62.5, 0.0).freq_label(), "62.5");
        assert_eq!(EqBand::new(450.0, 0.0).freq_label(), "450");
        assert_eq!(EqBand::new(13_000.0, 0.0).freq_label(), "13k");
        assert_eq!(EqBand::new(2_700.0, 0.0).freq_label(), "2.7k");

        let mut bad = default_factory_presets().remove(0);
        bad.name = "   ".to_string();
        let raw = bad.to_json_pretty().unwrap();
        assert!(Preset::from_json_str(&raw).is_err());

        bad.name = "Valid".to_string();
        bad.bands.pop();
        let raw_bad_bands = bad.to_json_pretty().unwrap();
        assert!(Preset::from_json_str(&raw_bad_bands).is_err());
    }
}
