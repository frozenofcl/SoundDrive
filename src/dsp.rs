use crate::presets::{EqBand, Preset};

/// Number of logarithmic spectrum analyzer bands rendered in the EQ display.
pub const SPECTRUM_BAR_COUNT: usize = 36;

/// Audio DSP simulation and parametric equalizer response engine.
#[derive(Clone, Debug)]
pub struct DspEngine {
    pub power: bool,
    pub ab_bypass: bool,
    pub power_anim: f32,
    pub master_gain: f32,   // -12.0 to +12.0 dB
    pub balance: f32,       // -1.0 (Left) to +1.0 (Right)
    pub filter_q: f32,      // 0.5 to 3.0 (default 1.0)
    pub normalization: f32, // 0.0 to 1.0
    pub visualizer_enabled: bool,
    pub anim_phase: f32,
    pub spectrum_bars: [f32; SPECTRUM_BAR_COUNT],
    pub peak_holds: [f32; SPECTRUM_BAR_COUNT],
    pub level_l: f32,
    pub level_r: f32,
    pub peak_l: f32,
    pub peak_r: f32,
}

impl Default for DspEngine {
    fn default() -> Self {
        Self {
            power: true,
            ab_bypass: false,
            power_anim: 1.0,
            master_gain: 0.0,
            balance: 0.0,
            filter_q: 1.0,
            normalization: 0.0,
            visualizer_enabled: true,
            anim_phase: 0.0,
            spectrum_bars: [0.0; SPECTRUM_BAR_COUNT],
            peak_holds: [0.0; SPECTRUM_BAR_COUNT],
            level_l: 0.0,
            level_r: 0.0,
            peak_l: 0.0,
            peak_r: 0.0,
        }
    }
}

impl DspEngine {
    /// Returns true when active processing is engaged (powered on and not A/B bypassed).
    pub fn is_processing(&self) -> bool {
        self.power && !self.ab_bypass
    }

    /// Approximate stereo output level in dBFS for telemetry display.
    pub fn output_dbfs(&self) -> f32 {
        let rms = self.level_l.max(self.level_r).clamp(0.001, 1.0);
        (20.0 * rms.log10()).clamp(-60.0, -0.1)
    }

    /// Calculates combined parametric EQ frequency response in dB at `freq_hz`.
    #[cfg(test)]
    pub fn response_at_freq(&self, freq_hz: f32, bands: &[EqBand]) -> f32 {
        if !self.is_processing() {
            return 0.0;
        }
        self.raw_response_at_freq(freq_hz, bands)
    }

    /// Calculates frequency response scaled smoothly by `power_anim` for animated UI curves.
    pub fn animated_response_at_freq(&self, freq_hz: f32, bands: &[EqBand]) -> f32 {
        if self.power_anim <= 0.001 {
            return 0.0;
        }
        self.raw_response_at_freq(freq_hz, bands) * self.power_anim
    }

    /// Underlying EQ transfer curve independent of bypass/fade state (used for ghost overlays).
    pub fn raw_response_at_freq(&self, freq_hz: f32, bands: &[EqBand]) -> f32 {
        let mut total_db = self.master_gain;
        let q = self.filter_q.max(0.1);
        let safe_freq = freq_hz.max(10.0);

        for band in bands {
            if band.gain.abs() > 0.01 {
                let f0 = band.cf.max(10.0);
                let ratio = safe_freq / f0;
                let diff = ratio - 1.0 / ratio;
                let denom = 1.0 + (q * diff).powi(2);
                total_db += band.gain / denom;
            }
        }

        total_db.clamp(-18.0, 18.0)
    }

    /// Advances smooth power fade, 36-band spectrum analyzer, peak-hold caps, and stereo meters.
    pub fn update_animation(&mut self, dt: f32, preset: &Preset) {
        let target_power = if self.is_processing() { 1.0 } else { 0.0 };
        self.power_anim += (target_power - self.power_anim) * (dt * 10.0).min(1.0);

        if !self.visualizer_enabled || self.power_anim <= 0.01 {
            for i in 0..SPECTRUM_BAR_COUNT {
                self.spectrum_bars[i] = (self.spectrum_bars[i] - dt * 2.5).max(0.0);
                self.peak_holds[i] = (self.peak_holds[i] - dt * 0.9).max(self.spectrum_bars[i]);
            }
            let idle_level = if self.power { 0.06 } else { 0.0 };
            self.level_l += (idle_level - self.level_l) * (dt * 8.0).min(1.0);
            self.level_r += (idle_level - self.level_r) * (dt * 8.0).min(1.0);
            self.peak_l = (self.peak_l - dt * 0.45).max(self.level_l);
            self.peak_r = (self.peak_r - dt * 0.45).max(self.level_r);
            return;
        }

        self.anim_phase += dt * 3.6;
        let p = self.anim_phase;

        let mut avg_energy = 0.0_f32;
        for i in 0..SPECTRUM_BAR_COUNT {
            let t = i as f32 / (SPECTRUM_BAR_COUNT - 1) as f32;
            let freq = 20.0 * (1000.0_f32).powf(t);

            let w1 = (p * 1.45 + (i as f32) * 0.32).sin();
            let w2 = (p * 2.65 + (i as f32) * 0.58).cos() * 0.45;
            let w3 = (p * 0.85 - (i as f32) * 0.21).sin() * 0.25;

            let pink_tilt = 0.48 - t * 0.22;
            let mut height = pink_tilt + 0.19 * w1 + 0.12 * w2 + 0.08 * w3;

            let bass_weight = (1.0 - (t * 3.2).min(1.0)).powf(1.3);
            let clarity_weight = ((t - 0.45).max(0.0) / 0.55).powf(1.2);
            height += (preset.bass_boost / 10.0) * 0.28 * bass_weight;
            height += (preset.clarity / 10.0) * 0.22 * clarity_weight;
            height += (preset.ambience / 10.0) * 0.08;
            height *= 0.78 + (preset.dynamic_boost / 10.0) * 0.34 + self.normalization * 0.14;

            let eq_db = self.raw_response_at_freq(freq, &preset.bands);
            height += (eq_db / 24.0).clamp(-0.35, 0.35);
            height *= self.power_anim;

            let target = height.clamp(0.04, 0.98);
            self.spectrum_bars[i] += (target - self.spectrum_bars[i]) * (dt * 11.0).min(1.0);
            if self.spectrum_bars[i] >= self.peak_holds[i] {
                self.peak_holds[i] = self.spectrum_bars[i];
            } else {
                self.peak_holds[i] = (self.peak_holds[i] - dt * 0.24).max(self.spectrum_bars[i]);
            }
            avg_energy += self.spectrum_bars[i];
        }

        avg_energy /= SPECTRUM_BAR_COUNT as f32;
        let master_scale = (1.0 + self.master_gain / 24.0).clamp(0.4, 1.45);
        let base_meter = (avg_energy * 1.45 * master_scale).clamp(0.06, 0.98);

        let pan_l = (1.0 - self.balance.max(0.0)).clamp(0.15, 1.0);
        let pan_r = (1.0 + self.balance.min(0.0)).clamp(0.15, 1.0);
        let target_l = (base_meter * pan_l * (1.0 + 0.04 * (p * 3.1).sin())).clamp(0.0, 1.0);
        let target_r = (base_meter * pan_r * (1.0 + 0.04 * (p * 2.9 + 0.7).cos())).clamp(0.0, 1.0);

        self.level_l += (target_l - self.level_l) * (dt * 14.0).min(1.0);
        self.level_r += (target_r - self.level_r) * (dt * 14.0).min(1.0);

        self.peak_l = if self.level_l >= self.peak_l {
            self.level_l
        } else {
            (self.peak_l - dt * 0.22).max(self.level_l)
        };
        self.peak_r = if self.level_r >= self.peak_r {
            self.level_r
        } else {
            (self.peak_r - dt * 0.22).max(self.level_r)
        };
    }

    pub fn reset_audio_settings(&mut self) {
        self.master_gain = 0.0;
        self.balance = 0.0;
        self.filter_q = 1.0;
        self.normalization = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::presets::default_factory_presets;

    #[test]
    fn bypass_and_power_off_flatten_response() {
        let mut dsp = DspEngine::default();
        let bands = vec![EqBand::new(1000.0, 6.0)];

        assert!((dsp.response_at_freq(1000.0, &bands) - 6.0).abs() < 0.05);

        dsp.ab_bypass = true;
        assert_eq!(dsp.response_at_freq(1000.0, &bands), 0.0);

        dsp.ab_bypass = false;
        dsp.power = false;
        assert_eq!(dsp.response_at_freq(1000.0, &bands), 0.0);
    }

    #[test]
    fn spectrum_bars_decay_when_powered_off() {
        let mut dsp = DspEngine::default();
        let preset = default_factory_presets().remove(0);

        for _ in 0..30 {
            dsp.update_animation(0.033, &preset);
        }
        assert!(dsp.spectrum_bars.iter().any(|&v| v > 0.1));

        dsp.power = false;
        for _ in 0..90 {
            dsp.update_animation(0.033, &preset);
        }
        assert!(dsp.spectrum_bars.iter().all(|&v| v < 0.02));
    }

    #[test]
    fn stereo_balance_tilts_meters() {
        let mut dsp = DspEngine {
            balance: -0.8,
            ..Default::default()
        };
        let preset = default_factory_presets().remove(0);
        for _ in 0..40 {
            dsp.update_animation(0.033, &preset);
        }
        assert!(dsp.level_l > dsp.level_r);
        assert!(dsp.peak_l >= dsp.level_l);
    }

    #[test]
    fn animated_response_scales_with_power_anim() {
        let mut dsp = DspEngine::default();
        let bands = vec![EqBand::new(1000.0, 8.0)];
        dsp.power_anim = 0.5;
        let half = dsp.animated_response_at_freq(1000.0, &bands);
        assert!((half - 4.0).abs() < 0.05);

        dsp.power_anim = 0.0;
        assert_eq!(dsp.animated_response_at_freq(1000.0, &bands), 0.0);
        assert!(dsp.output_dbfs() <= -0.1 && dsp.output_dbfs() >= -60.0);
    }
}
