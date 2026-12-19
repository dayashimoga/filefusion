//! Pure-Rust audio enhancement DSP (`15.1.2`):
//! - Fade-in / fade-out envelope ramps
//! - 10-band parametric peaking EQ (RBJ Audio EQ Cookbook biquads)
//! - Adaptive RMS voice noise gate fallback
//! - Honest local ONNX voice-denoise backend probe (`RNNoise` / `DeepFilterNet`)

use std::f64::consts::PI;
use std::path::Path;

/// Standard ISO 10-band center frequencies (Hz) for parametric EQ.
pub const EQ_BAND_FREQUENCIES_HZ: [f64; 10] = [
    31.25, 62.5, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0,
];

/// Available local voice denoising backends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VoiceDenoiseBackend {
    /// Always-available pure-Rust adaptive noise-floor gate (zero external model).
    ClassicalSpectralGate,
    /// Local `RNNoise` ONNX model when present on disk.
    RnNoiseOnnx,
    /// Local `DeepFilterNet` ONNX model when present on disk.
    DeepFilterNetOnnx,
}

impl VoiceDenoiseBackend {
    /// Short identifier for CLI/telemetry reporting.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ClassicalSpectralGate => "adaptive-gate",
            Self::RnNoiseOnnx => "rnnoise-onnx",
            Self::DeepFilterNetOnnx => "deepfilternet-onnx",
        }
    }
}

/// Detects the highest-quality local voice denoising backend available without network access.
#[must_use]
pub fn detect_available_denoise_backend(model_dir: Option<&Path>) -> VoiceDenoiseBackend {
    if let Some(dir) = model_dir {
        if dir.join("deepfilternet.onnx").is_file() {
            return VoiceDenoiseBackend::DeepFilterNetOnnx;
        }
        if dir.join("rnnoise.onnx").is_file() {
            return VoiceDenoiseBackend::RnNoiseOnnx;
        }
    }
    VoiceDenoiseBackend::ClassicalSpectralGate
}

/// Applies smooth linear fade-in and fade-out ramps to interleaved or single-channel PCM.
pub fn apply_fade_in_out(
    samples: &mut [f32],
    sample_rate: u32,
    fade_in_sec: f64,
    fade_out_sec: f64,
) {
    let len = samples.len();
    if len == 0 || sample_rate == 0 {
        return;
    }

    let sr = f64::from(sample_rate);
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let fade_in_len = (fade_in_sec.max(0.0) * sr).round() as usize;
    let fade_in_clamped = fade_in_len.min(len);
    for (i, s) in samples.iter_mut().take(fade_in_clamped).enumerate() {
        #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
        let gain = (i as f64 / fade_in_clamped.max(1) as f64) as f32;
        *s *= gain;
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let fade_out_len = (fade_out_sec.max(0.0) * sr).round() as usize;
    let fade_out_clamped = fade_out_len.min(len);
    let start_out = len.saturating_sub(fade_out_clamped);
    for (offset, s) in samples.iter_mut().skip(start_out).enumerate() {
        let remaining = fade_out_clamped.saturating_sub(offset);
        #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
        let gain = (remaining as f64 / fade_out_clamped.max(1) as f64) as f32;
        *s *= gain;
    }
}

/// Applies a 10-band RBJ peaking biquad EQ cascade in-place (`gains_db` clamped to `[-12, +12]` dB).
pub fn apply_parametric_eq_10band(samples: &mut [f32], sample_rate: f64, gains_db: &[f64; 10]) {
    if samples.is_empty() || sample_rate <= 0.0 {
        return;
    }
    let nyquist = sample_rate * 0.49;

    for (band_idx, &raw_gain) in gains_db.iter().enumerate() {
        let db = raw_gain.clamp(-12.0, 12.0);
        if db.abs() < 0.05 {
            continue;
        }
        let freq = EQ_BAND_FREQUENCIES_HZ[band_idx];
        if freq >= nyquist {
            continue;
        }
        apply_peaking_biquad(samples, sample_rate, freq, db, 1.414);
    }
}

fn apply_peaking_biquad(samples: &mut [f32], sample_rate: f64, freq: f64, gain_db: f64, q: f64) {
    let a = 10.0_f64.powf(gain_db / 40.0);
    let omega = (2.0 * PI * freq) / sample_rate;
    let sin_w = omega.sin();
    let cos_w = omega.cos();
    let alpha = sin_w / (2.0 * q);

    let b0 = 1.0 + alpha * a;
    let b1 = -2.0 * cos_w;
    let b2 = 1.0 - alpha * a;
    let a0 = 1.0 + alpha / a;
    let a1 = -2.0 * cos_w;
    let a2 = 1.0 - alpha / a;

    let nb0 = b0 / a0;
    let nb1 = b1 / a0;
    let nb2 = b2 / a0;
    let na1 = a1 / a0;
    let na2 = a2 / a0;

    let mut x1 = 0.0_f64;
    let mut x2 = 0.0_f64;
    let mut y1 = 0.0_f64;
    let mut y2 = 0.0_f64;

    for s in samples.iter_mut() {
        let x0 = f64::from(*s);
        let y0 = nb0 * x0 + nb1 * x1 + nb2 * x2 - na1 * y1 - na2 * y2;
        x2 = x1;
        x1 = x0;
        y2 = y1;
        y1 = y0;
        #[allow(clippy::cast_possible_truncation)]
        {
            *s = y0.clamp(-1.0, 1.0) as f32;
        }
    }
}

/// Applies an adaptive RMS voice noise gate (`strength` in `0.0..=1.0`).
/// Attenuates quiet background hiss frames below the estimated noise floor while keeping speech intact.
pub fn apply_voice_denoise_gate(samples: &mut [f32], sample_rate: u32, strength: f64) {
    let amt = strength.clamp(0.0, 1.0);
    if samples.is_empty() || sample_rate == 0 || amt <= 0.01 {
        return;
    }

    let frame_size = ((sample_rate as usize) / 50).max(16); // ~20 ms analysis frames
    let mut frame_rms: Vec<f64> = Vec::with_capacity(samples.len().div_ceil(frame_size));
    for chunk in samples.chunks(frame_size) {
        let sum_sq: f64 = chunk.iter().map(|&v| f64::from(v) * f64::from(v)).sum();
        #[allow(clippy::cast_precision_loss)]
        let rms = (sum_sq / chunk.len().max(1) as f64).sqrt();
        frame_rms.push(rms);
    }

    let mut sorted = frame_rms.clone();
    sorted.sort_by(f64::total_cmp);
    // Use the 20th percentile as a conservative noise-floor estimate.
    let floor_idx = (sorted.len() / 5).min(sorted.len().saturating_sub(1));
    let noise_floor = sorted.get(floor_idx).copied().unwrap_or(0.0);
    let threshold = (noise_floor * (1.2 + amt * 2.5)).max(0.002 * amt);
    let attenuation = 1.0 - (amt * 0.85);

    let mut smoothed_gain = 1.0_f64;
    for (frame_idx, chunk) in samples.chunks_mut(frame_size).enumerate() {
        let rms = frame_rms.get(frame_idx).copied().unwrap_or(0.0);
        let target_gain = if rms < threshold { attenuation } else { 1.0 };
        // Fast attack (open quickly on speech), gentle release (avoid pumping).
        let coeff = if target_gain > smoothed_gain {
            0.65
        } else {
            0.25
        };
        smoothed_gain += (target_gain - smoothed_gain) * coeff;
        #[allow(clippy::cast_possible_truncation)]
        let g = smoothed_gain as f32;
        for s in chunk.iter_mut() {
            *s *= g;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fade_ramps_zero_edges_and_preserve_center() {
        let mut buf = vec![1.0_f32; 1000];
        apply_fade_in_out(&mut buf, 1000, 0.1, 0.1);
        assert!(buf[0].abs() < 1e-5);
        assert!((buf[500] - 1.0).abs() < 1e-5);
        assert!(buf[999] < 0.02);
    }

    #[test]
    fn parametric_eq_changes_signal_energy() {
        let sr = 48_000.0_f64;
        let mut sine: Vec<f32> = (0..4800)
            .map(|i| {
                #[allow(clippy::cast_possible_truncation)]
                let v = (2.0 * PI * 1000.0 * f64::from(i) / sr).sin() as f32 * 0.2;
                v
            })
            .collect();
        let orig_rms: f64 = (sine.iter().map(|&x| f64::from(x * x)).sum::<f64>() / 4800.0).sqrt();

        let mut gains = [0.0_f64; 10];
        gains[5] = 6.0; // +6 dB @ 1 kHz
        apply_parametric_eq_10band(&mut sine, sr, &gains);
        let boosted_rms: f64 =
            (sine.iter().map(|&x| f64::from(x * x)).sum::<f64>() / 4800.0).sqrt();
        assert!(boosted_rms > orig_rms * 1.4);
    }

    #[test]
    fn denoise_gate_attenuates_low_noise_floor() {
        let sr = 16_000_u32;
        let mut signal = vec![0.005_f32; (sr / 2) as usize];
        signal.reserve((sr / 2) as usize);
        for i in 0..(sr / 2) {
            #[allow(clippy::cast_possible_truncation)]
            let s = (2.0 * PI * 440.0 * f64::from(i) / f64::from(sr)).sin() as f32 * 0.4;
            signal.push(s);
        }
        let quiet_before: f64 = signal[..8000].iter().map(|&v| f64::from(v.abs())).sum();
        apply_voice_denoise_gate(&mut signal, sr, 0.85);
        let quiet_after: f64 = signal[..8000].iter().map(|&v| f64::from(v.abs())).sum();
        let loud_after: f64 = signal[8000..].iter().map(|&v| f64::from(v.abs())).sum();
        assert!(quiet_after < quiet_before * 0.5);
        assert!(loud_after > 1000.0);
    }

    #[test]
    fn detects_classical_fallback_without_onnx_models() {
        assert_eq!(
            detect_available_denoise_backend(None),
            VoiceDenoiseBackend::ClassicalSpectralGate
        );
    }
}
