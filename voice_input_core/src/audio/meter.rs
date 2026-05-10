//! Audio meter facade combining ring buffer, RMS computation, and envelope
//! follower into a poll-based interface designed for UI rendering at ~30 Hz.
//!
//! The meter processes incoming PCM samples through the pipeline:
//! ```text
//! PCM samples → RingBuffer → RMS (dBFSS) → EnvelopeFollower → [f32; 5] bars
//! ```
//!
//! The 5 output bars are amplitude values in [0.0, 1.0] suitable for
//! driving vertical bar visualizations in the platform UI.

use super::envelope::{EnvelopeConfig, EnvelopeFollower};
use super::ring_buffer::RingBuffer;
use super::rms::{RmsConfig, RmsMeter};

/// Complete audio meter that processes PCM samples and outputs 5
/// frequency-weighted bar amplitudes.
///
/// # Example
/// ```
/// use voice_input_core::audio::AudioMeter;
///
/// let mut meter = AudioMeter::with_defaults(8192).unwrap();
/// meter.feed_samples(&[0.5_f32; 128]);
/// let bars = meter.poll_bars();
/// assert_eq!(bars.len(), 5);
/// for &b in &bars {
///     assert!(b >= 0.0 && b <= 1.0);
/// }
/// ```
pub struct AudioMeter {
    ring_buffer: RingBuffer,
    rms: RmsMeter,
    envelope: EnvelopeFollower,
    sample_rate: u32,
}

impl AudioMeter {
    /// Create a new `AudioMeter` with custom configurations.
    ///
    /// - `buffer_capacity`: Ring buffer capacity in samples (rounded up to power of 2).
    /// - `sample_rate`: Expected sample rate in Hz (e.g., 16000).
    /// - `rms_config`: RMS meter configuration.
    /// - `envelope_config`: Envelope follower configuration.
    pub fn new(
        buffer_capacity: usize,
        sample_rate: u32,
        rms_config: RmsConfig,
        envelope_config: EnvelopeConfig,
    ) -> Option<Self> {
        let ring_buffer = RingBuffer::new(buffer_capacity)?;
        let rms = RmsMeter::new(rms_config);
        let envelope = EnvelopeFollower::new(envelope_config);
        Some(Self {
            ring_buffer,
            rms,
            envelope,
            sample_rate,
        })
    }

    /// Create a new `AudioMeter` with sensible defaults (256-sample RMS window,
    /// 16 kHz sample rate, standard attack/release).
    pub fn with_defaults(buffer_capacity: usize) -> Option<Self> {
        Self::new(
            buffer_capacity,
            16000,
            RmsConfig::default(),
            EnvelopeConfig::default(),
        )
    }

    /// Feed incoming PCM samples into the pipeline.
    ///
    /// Samples are first written to the ring buffer, then processed one-by-one
    /// through the RMS meter and envelope follower.
    pub fn feed_samples(&mut self, samples: &[f32]) {
        self.ring_buffer.write(samples);

        let mut dest = vec![0.0_f32; samples.len().min(1024)];
        let read = self.ring_buffer.read(&mut dest);
        for &sample in &dest[..read] {
            let (rms_db, _linear_rms) = self.rms.process_sample(sample);
            self.envelope.process(rms_db);
        }
    }

    /// Poll the current 5 bar amplitudes (0.0–1.0) for UI rendering.
    ///
    /// Expected to be called at ~30 Hz by the platform UI layer.
    pub fn poll_bars(&mut self) -> [f32; 5] {
        let env = self.envelope.raw_envelope();
        self.rms.compute_bars(env)
    }

    /// Poll the current bar amplitudes with per-bar jitter applied.
    pub fn poll_bars_jittered(&mut self) -> [f32; 5] {
        let env = self.envelope.process(0.0); // re-process with jitter
        self.rms.compute_bars(env)
    }

    /// Return the current raw RMS value in dBFS.
    pub fn rms_db(&self) -> f32 {
        let env = self.envelope.raw_envelope();
        if env > 1e-10 {
            20.0 * env.log10()
        } else {
            -60.0
        }
    }

    /// Return the configured sample rate.
    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    /// Reset all internal state.
    pub fn reset(&mut self) {
        self.ring_buffer.reset();
        self.rms.reset();
        self.envelope.reset();
    }
}
