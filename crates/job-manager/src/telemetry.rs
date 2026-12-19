//! Resource-Efficiency Telemetry Engine & dynamic auto-tuner (`14.2.1`).
//!
//! Tracks real performance-per-unit-resource metrics:
//! - Throughput per CPU core (`MB/s per CPU core`)
//! - Peak RSS memory amplification (`Peak RSS / Input File Size`)
//! - Space-savings efficiency (`% Bytes Saved per CPU-second`)
//!
//! Feeds rolling observations into [`recommend_auto_tuning`] so worker thread counts
//! and hardware encoder selection adapt automatically within [`ResourceLimits`].

use file_core::ResourceLimits;
use serde::{Deserialize, Serialize};

const BYTES_PER_MIB: f64 = 1_048_576.0;

/// Single completed job resource-efficiency measurement.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EfficiencySample {
    /// Action or codec key (e.g. `"image:webp"`, `"pdf:downsample"`).
    pub operation: String,
    /// Input file size in bytes.
    pub input_bytes: u64,
    /// Output file size in bytes.
    pub output_bytes: u64,
    /// Wall-clock duration in milliseconds.
    pub elapsed_ms: u64,
    /// CPU cores / worker threads allocated to the job (`>= 1`).
    pub active_cores: usize,
    /// Peak resident set size observed during execution in bytes.
    pub peak_rss_bytes: u64,
    /// Derived throughput: `MB/s per CPU core`.
    pub mb_per_sec_per_core: f64,
    /// Derived memory amplification: `Peak RSS / Input File Size`.
    pub rss_to_input_ratio: f64,
    /// Derived compression yield: `% Bytes Saved per CPU-second`.
    pub savings_pct_per_cpu_sec: f64,
}

impl EfficiencySample {
    /// Computes normalized resource-efficiency metrics from raw execution telemetry.
    #[must_use]
    #[allow(clippy::cast_precision_loss)]
    pub fn compute(
        operation: impl Into<String>,
        input_bytes: u64,
        output_bytes: u64,
        elapsed_ms: u64,
        active_cores: usize,
        peak_rss_bytes: u64,
    ) -> Self {
        let cores = active_cores.max(1) as f64;
        let elapsed_secs = (elapsed_ms.max(1) as f64) / 1000.0;
        let cpu_secs = elapsed_secs * cores;
        let input_mib = (input_bytes as f64) / BYTES_PER_MIB;

        let mb_per_sec_per_core = if input_bytes == 0 {
            0.0
        } else {
            (input_mib / elapsed_secs) / cores
        };

        let rss_to_input_ratio = if input_bytes == 0 {
            0.0
        } else {
            (peak_rss_bytes as f64) / (input_bytes as f64)
        };

        let savings_pct = if input_bytes == 0 {
            0.0
        } else {
            (((input_bytes as f64) - (output_bytes as f64)) / (input_bytes as f64)) * 100.0
        };
        let savings_pct_per_cpu_sec = savings_pct / cpu_secs;

        Self {
            operation: operation.into(),
            input_bytes,
            output_bytes,
            elapsed_ms,
            active_cores: active_cores.max(1),
            peak_rss_bytes,
            mb_per_sec_per_core: round3(mb_per_sec_per_core),
            rss_to_input_ratio: round3(rss_to_input_ratio),
            savings_pct_per_cpu_sec: round3(savings_pct_per_cpu_sec),
        }
    }
}

/// Aggregated rolling efficiency summary across multiple jobs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EfficiencySummary {
    /// Total samples aggregated.
    pub sample_count: usize,
    /// Mean `MB/s per CPU core`.
    pub avg_mb_per_sec_per_core: f64,
    /// Mean `Peak RSS / Input File Size`.
    pub avg_rss_to_input_ratio: f64,
    /// Mean `% Bytes Saved per CPU-second`.
    pub avg_savings_pct_per_cpu_sec: f64,
    /// Cumulative net bytes saved (`sum(in) - sum(out)`).
    pub total_bytes_saved: i64,
}

/// Dynamic thread and hardware-encoder tuning recommendation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AutoTuneRecommendation {
    /// Recommended worker thread count clamped to `[1, limits.max_workers]`.
    pub recommended_workers: usize,
    /// Whether hardware encoding should be preferred when available.
    pub prefer_hw_accel: bool,
    /// Concise human-readable rationale.
    pub reason: String,
}

/// Computes rolling efficiency aggregates over `samples`.
#[must_use]
#[allow(clippy::cast_precision_loss)]
pub fn summarize_efficiency(samples: &[EfficiencySample]) -> EfficiencySummary {
    if samples.is_empty() {
        return EfficiencySummary {
            sample_count: 0,
            avg_mb_per_sec_per_core: 0.0,
            avg_rss_to_input_ratio: 0.0,
            avg_savings_pct_per_cpu_sec: 0.0,
            total_bytes_saved: 0,
        };
    }
    let n = samples.len() as f64;
    let sum_mb = samples.iter().map(|s| s.mb_per_sec_per_core).sum::<f64>();
    let sum_rss = samples.iter().map(|s| s.rss_to_input_ratio).sum::<f64>();
    let sum_sav = samples
        .iter()
        .map(|s| s.savings_pct_per_cpu_sec)
        .sum::<f64>();
    let total_saved: i64 = samples.iter().fold(0i64, |acc, s| {
        let delta = i128::from(s.input_bytes) - i128::from(s.output_bytes);
        let clamped = i64::try_from(delta).unwrap_or(if delta.is_negative() {
            i64::MIN
        } else {
            i64::MAX
        });
        acc.saturating_add(clamped)
    });

    EfficiencySummary {
        sample_count: samples.len(),
        avg_mb_per_sec_per_core: round3(sum_mb / n),
        avg_rss_to_input_ratio: round3(sum_rss / n),
        avg_savings_pct_per_cpu_sec: round3(sum_sav / n),
        total_bytes_saved: total_saved,
    }
}

/// Dynamically tunes worker count and hardware encoder preference from rolling telemetry.
#[must_use]
pub fn recommend_auto_tuning(
    samples: &[EfficiencySample],
    limits: &ResourceLimits,
    hw_encoder_available: bool,
) -> AutoTuneRecommendation {
    let max_workers = limits.max_workers.max(1);
    if samples.is_empty() {
        return AutoTuneRecommendation {
            recommended_workers: max_workers,
            prefer_hw_accel: hw_encoder_available,
            reason: "No telemetry samples yet; using configured worker ceiling.".to_string(),
        };
    }

    let summary = summarize_efficiency(samples);
    if summary.avg_rss_to_input_ratio > 8.0 && max_workers > 1 {
        let throttled = (max_workers / 2).max(1);
        return AutoTuneRecommendation {
            recommended_workers: throttled,
            prefer_hw_accel: hw_encoder_available,
            reason: format!(
                "High memory amplification ({:.2}x RSS/input); scaling workers down to {throttled}.",
                summary.avg_rss_to_input_ratio
            ),
        };
    }

    if hw_encoder_available && summary.avg_mb_per_sec_per_core < 5.0 {
        return AutoTuneRecommendation {
            recommended_workers: max_workers,
            prefer_hw_accel: true,
            reason: format!(
                "Low CPU core throughput ({:.2} MB/s/core); prioritizing hardware acceleration.",
                summary.avg_mb_per_sec_per_core
            ),
        };
    }

    AutoTuneRecommendation {
        recommended_workers: max_workers,
        prefer_hw_accel: hw_encoder_available,
        reason: format!(
            "Healthy efficiency ({:.2} MB/s/core, {:.2}x RSS/input); retaining {max_workers} workers.",
            summary.avg_mb_per_sec_per_core, summary.avg_rss_to_input_ratio
        ),
    }
}

fn round3(v: f64) -> f64 {
    if v.is_finite() {
        (v * 1000.0).round() / 1000.0
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_efficiency_metrics_and_auto_tunes_memory_pressure() {
        let sample = EfficiencySample::compute(
            "image:webp",
            10 * 1_048_576,
            4 * 1_048_576,
            2000,
            2,
            20 * 1_048_576,
        );
        assert!((sample.mb_per_sec_per_core - 2.5).abs() < 0.01);
        assert!((sample.rss_to_input_ratio - 2.0).abs() < 0.01);
        assert!((sample.savings_pct_per_cpu_sec - 15.0).abs() < 0.01);

        let limits = ResourceLimits {
            max_workers: 8,
            ..ResourceLimits::default()
        };
        let hw_rec = recommend_auto_tuning(&[sample], &limits, true);
        assert!(hw_rec.prefer_hw_accel);
        assert_eq!(hw_rec.recommended_workers, 8);

        let heavy =
            EfficiencySample::compute("pdf:ocr", 1_048_576, 900_000, 1000, 4, 16 * 1_048_576);
        let mem_rec = recommend_auto_tuning(&[heavy], &limits, false);
        assert_eq!(mem_rec.recommended_workers, 4);
    }
}
