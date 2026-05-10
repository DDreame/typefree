//! Rolling RMS (Root Mean Square) computation for audio metering.
//!
//! Computes the RMS energy of a rolling window of PCM samples and converts it
//! to a dBFS (decibels relative to full scale) value with a configurable
//! noise floor.
//!
//! Also computes 5 frequency-weighted amplitude values ("bars") from the
//! envelope value, simulating a center-weighted spectral distribution.

/// Configuration for the RMS meter.
#[derive(Debug, Clone)]
pub struct RmsConfig {
    /// Number of samples in the rolling RMS window (default: 256).
    pub window_size: usize,
    /// dBFS floor in dB (default: -60.0). Values below this are clamped.
    pub floor_db: f32,
    /// Weights for the 5 output bars (default: [0.5, 0.8, 1.0, 0.75, 0.55]).
    pub bar_weights: [f32; 5],
}

impl Default for RmsConfig {
    fn default() -> Self {
        Self {
            window_size: 256,
            floor_db: -60.0,
            bar_weights: [0.5, 0.8, 1.0, 0.75, 0.55],
        }
    }
}

/// Rolling RMS meter that accumulates a square-sum over the configured window.
pub struct RmsMeter {
    config: RmsConfig,
    buffer: Vec<f32>,
    position: usize,
    filled: bool,
    sum_squares: f64,
}

impl RmsMeter {
    /// Create a new RMS meter with the given configuration.
    pub fn new(config: RmsConfig) -> Self {
        let buffer = vec![0.0_f32; config.window_size];
        Self {
            config,
            buffer,
            position: 0,
            filled: false,
            sum_squares: 0.0,
        }
    }

    /// Feed a single sample into the meter and return the current RMS value
    /// in dBFS.
    ///
    /// Returns `(rms_db, linear_rms)` where `rms_db` is the dBFS value
    /// (clamped to `floor_db`) and `linear_rms` is the raw RMS in [0.0, 1.0].
    pub fn process_sample(&mut self, sample: f32) -> (f32, f32) {
        let old = self.buffer[self.position];
        self.buffer[self.position] = sample;

        // Update rolling sum of squares
        self.sum_squares -= (old * old) as f64;
        self.sum_squares += (sample * sample) as f64;

        self.position += 1;
        if self.position >= self.config.window_size {
            self.position = 0;
            self.filled = true;
        }

        let effective_window = if self.filled {
            self.config.window_size
        } else {
            self.position
        };

        let rms = if effective_window > 0 {
            let mean_square = self.sum_squares / effective_window as f64;
            (mean_square.sqrt() as f32).min(1.0)
        } else {
            0.0
        };

        // Convert to dBFS: 20 * log10(rms), with special case for rms == 0
        let db = if rms > 1e-10 {
            20.0 * rms.log10()
        } else {
            self.config.floor_db
        };

        let clamped_db = db.max(self.config.floor_db);
        (clamped_db, rms)
    }

    /// Compute the 5 frequency-weighted bar amplitudes from an envelope value.
    ///
    /// The envelope value should be in linear scale [0.0, 1.0]. Each bar is
    /// the product of the envelope and its corresponding weight.
    pub fn compute_bars(&self, envelope: f32) -> [f32; 5] {
        let mut bars = [0.0_f32; 5];
        for (i, &w) in self.config.bar_weights.iter().enumerate() {
            bars[i] = (envelope * w).clamp(0.0, 1.0);
        }
        bars
    }

    /// Return the current window size configuration.
    pub fn window_size(&self) -> usize {
        self.config.window_size
    }

    /// Reset the meter state.
    pub fn reset(&mut self) {
        self.buffer.fill(0.0);
        self.position = 0;
        self.filled = false;
        self.sum_squares = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_input_produces_floor_db() {
        let mut meter = RmsMeter::new(RmsConfig::default());
        // Feed 256 zeros
        for _ in 0..256 {
            let (db, _) = meter.process_sample(0.0);
            assert!(db <= -60.0);
        }
    }

    #[test]
    fn full_scale_input_produces_near_zero_db() {
        let mut meter = RmsMeter::new(RmsConfig::default());
        // Feed full-scale sine
        for i in 0..256 {
            let val = (i as f32 * 0.1).sin();
            meter.process_sample(val);
        }
        let (db, rms) = meter.process_sample(0.0);
        // Sine wave RMS = peak/sqrt(2) ≈ 0.707, so dB ≈ -3
        assert!(db > -10.0);
        assert!(rms > 0.0 && rms <= 1.0);
    }

    #[test]
    fn bar_weights_are_in_range() {
        let meter = RmsMeter::new(RmsConfig::default());
        let bars = meter.compute_bars(0.5);
        for (i, &b) in bars.iter().enumerate() {
            assert!(b >= 0.0 && b <= 0.5, "bar[{}] = {} out of range", i, b);
        }
        // Center bar (index 2) should be the highest with weight 1.0
        assert!(bars[2] >= bars[0]);
        assert!(bars[2] >= bars[4]);
    }

    #[test]
    fn bar_weights_with_envelope_1() {
        let meter = RmsMeter::new(RmsConfig::default());
        let bars = meter.compute_bars(1.0);
        let expected = [0.5, 0.8, 1.0, 0.75, 0.55];
        for (i, (&b, &e)) in bars.iter().zip(expected.iter()).enumerate() {
            assert!((b - e).abs() < 1e-6, "bar[{}]: {} != {}", i, b, e);
        }
    }

    #[test]
    fn db_conversion_is_correct() {
        let mut meter = RmsMeter::new(RmsConfig::default());
        // Feed constant 1.0
        for _ in 0..256 {
            meter.process_sample(1.0);
        }
        let (db, rms) = meter.process_sample(1.0);
        // RMS = 1.0, dB = 20*log10(1) = 0
        assert!((db - 0.0).abs() < 0.5);
        assert!((rms - 1.0).abs() < 0.01);
    }
}
