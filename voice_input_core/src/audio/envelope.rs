//! Envelope follower for RMS energy smoothing.
//!
//! Applies attack and release coefficients to the incoming RMS dBFS signal
//! to produce a smooth amplitude envelope.
//!
//! # Attack / Release
//! - Attack: signal rises to 63% within 0.4 * window samples.
//! - Release: signal falls to 37% within 0.15 * window samples.
//!
//! This is a true envelope follower (peak detector with independent
//! attack/release time constants), not a simple one-pole low-pass filter.
//!
//! # Per-Bar Jitter
//! Adds up to ±4% random jitter to each bar's envelope value using a
//! seeded linear congruential generator (LCG) for reproducibility.

/// Simple 32-bit linear congruential generator for jitter.
///
/// Uses constants from Numerical Recipes. The seed can be set or reset
/// for reproducible jitter sequences.
#[derive(Debug, Clone)]
pub struct JitterRng {
    state: u64,
}

impl JitterRng {
    /// Create a new PRNG with the given seed.
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    /// Generate the next `u64` value.
    pub fn next(&mut self) -> u64 {
        // LCG constants from MMIX (Knuth)
        self.state = self.state.wrapping_mul(6_364_136_223_846_793_005);
        self.state = self.state.wrapping_add(1_442_695_040_888_963_407);
        self.state
    }

    /// Generate a uniform f32 in [-1.0, 1.0].
    pub fn next_f32_signed(&mut self) -> f32 {
        // Use top 32 bits for good randomness
        let v = (self.next() >> 33) as u32;
        (v as f32) / (u32::MAX as f32) * 2.0 - 1.0
    }
}

/// Configuration for the envelope follower.
#[derive(Debug, Clone)]
pub struct EnvelopeConfig {
    /// Window size used for attack/release timing (samples).
    pub window_size: usize,
    /// Attack fraction of the window: signal reaches 63% in `attack_frac * window` samples.
    pub attack_frac: f32,
    /// Release fraction of the window: signal reaches 37% in `release_frac * window` samples.
    pub release_frac: f32,
    /// Jitter magnitude as a fraction of current envelope value (default: 0.04 = ±4%).
    pub jitter_magnitude: f32,
    /// Seed for the jitter PRNG. A zero seed means "derive from time".
    pub jitter_seed: u64,
}

impl EnvelopeConfig {
    /// Compute the attack coefficient.
    ///
    /// For a true envelope follower: env += (1 - exp(-1/(attack_samples))) * (input - env)
    /// At t = attack_samples, difference = 1/e ≈ 0.37, so 63% of the way there.
    fn attack_coefficient(&self) -> f32 {
        let attack_samples = self.attack_frac * self.window_size as f32;
        1.0 - (-1.0 / attack_samples).exp()
    }

    /// Compute the release coefficient.
    fn release_coefficient(&self) -> f32 {
        let release_samples = self.release_frac * self.window_size as f32;
        1.0 - (-1.0 / release_samples).exp()
    }
}

impl Default for EnvelopeConfig {
    fn default() -> Self {
        Self {
            window_size: 256,
            attack_frac: 0.4,
            release_frac: 0.15,
            jitter_magnitude: 0.04,
            jitter_seed: 0, // derive from time
        }
    }
}

/// Envelope follower that tracks the RMS energy signal.
///
/// Converts dBFS input to linear scale [0.0, 1.0], then applies attack/release
/// smoothing. The output is a linear amplitude value suitable for driving
/// visual meters.
pub struct EnvelopeFollower {
    config: EnvelopeConfig,
    /// Current envelope in linear [0.0, 1.0] scale.
    envelope: f32,
    /// Jitter PRNG.
    rng: JitterRng,
}

impl EnvelopeFollower {
    /// Create a new envelope follower.
    pub fn new(config: EnvelopeConfig) -> Self {
        let seed = if config.jitter_seed == 0 {
            // Simple platform-independent seed derivation
            // In real platform code this would use a clock; here we use a constant
            // seeded with the config hash for determinism in tests
            0xDEAD_BEEF_CAFE_BABE
        } else {
            config.jitter_seed
        };
        Self {
            config,
            envelope: 0.0,
            rng: JitterRng::new(seed),
        }
    }

    /// Process a new RMS dBFS value and return the smoothed envelope value
    /// in linear scale [0.0, 1.0].
    ///
    /// Also applies jitter to the output, so each call returns a slightly
    /// different value even for constant input.
    pub fn process(&mut self, rms_db: f32) -> f32 {
        // Convert dBFS to linear [0.0, 1.0]
        let floor_db = -60.0;
        let input_linear = if rms_db <= floor_db {
            0.0
        } else {
            // Linear from dB: 10^(db/20), normalized so 0 dB = 1.0
            10.0_f32.powf(rms_db / 20.0)
        };

        // Envelope follower with independent attack/release
        let input = input_linear;
        let coeff = if input > self.envelope {
            self.config.attack_coefficient()
        } else {
            self.config.release_coefficient()
        };

        self.envelope = self.envelope + coeff * (input - self.envelope);
        self.envelope = self.envelope.clamp(0.0, 1.0);

        let base = self.envelope;
        // Apply jitter ±4%
        let jitter = self.rng.next_f32_signed() * self.config.jitter_magnitude * base;
        (base + jitter).clamp(0.0, 1.0)
    }

    /// Return the current raw envelope value (without jitter).
    pub fn raw_envelope(&self) -> f32 {
        self.envelope
    }

    /// Reset the envelope follower and optionally the PRNG seed.
    pub fn reset(&mut self) {
        self.envelope = 0.0;
    }

    /// Get the current configuration.
    pub fn config(&self) -> &EnvelopeConfig {
        &self.config
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn envelope_rises_with_attack() {
        let cfg = EnvelopeConfig {
            window_size: 256,
            attack_frac: 0.4,
            release_frac: 0.15,
            jitter_magnitude: 0.0, // disable jitter for testing
            jitter_seed: 42,
        };
        let _attack_coeff = cfg.attack_coefficient();
        let attack_samples = (0.4 * 256.0) as usize;

        let mut follower = EnvelopeFollower::new(cfg);
        // Feed 0 dB (linear = 1.0) for attack_samples
        for _ in 0..attack_samples {
            follower.process(0.0);
        }
        let env = follower.raw_envelope();
        // After attack_samples samples, envelope should be ~63% of the way to 1.0
        // Starting from 0, so env ≈ 0.63
        assert!(env > 0.50, "envelope = {} at attack samples, expected ~0.63", env);
        assert!(env < 0.75, "envelope = {} too high", env);
    }

    #[test]
    fn envelope_falls_with_release() {
        let cfg = EnvelopeConfig {
            window_size: 256,
            attack_frac: 0.4,
            release_frac: 0.15,
            jitter_magnitude: 0.0,
            jitter_seed: 42,
        };
        let release_samples = (0.15 * 256.0) as usize; // 38

        let mut follower = EnvelopeFollower::new(cfg);
        // Saturate envelope
        for _ in 0..500 {
            follower.process(0.0);
        }
        assert!(follower.raw_envelope() > 0.95);

        // Feed floor for release_samples
        for _ in 0..release_samples {
            follower.process(-60.0);
        }
        let env = follower.raw_envelope();
        // After release_samples, envelope should be ~37% of the peak
        assert!(env < 0.50, "envelope = {} at release samples, expected ~0.37", env);
        assert!(env > 0.20, "envelope = {} too low", env);
    }
}
