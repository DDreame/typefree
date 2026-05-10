//! Audio pipeline for voice input.
//!
//! This module provides the real-time audio metering pipeline:
//! - [`RingBuffer`]: Lock-free SPSC ring buffer for PCM samples.
//! - [`RmsMeter`]: Rolling RMS computation with dBFS conversion.
//! - [`EnvelopeFollower`]: Attack/release envelope smoothing with jitter.
//! - [`AudioMeter`]: Facade combining all of the above.

pub mod envelope;
pub mod meter;
pub mod ring_buffer;
pub mod rms;

#[cfg(feature = "api")]
pub mod recorder;
#[cfg(feature = "api")]
pub use recorder::{AudioRecorder, RecordingHandle, RecorderError};

pub use envelope::{EnvelopeConfig, EnvelopeFollower};
pub use meter::AudioMeter;
pub use ring_buffer::RingBuffer;
pub use rms::{RmsConfig, RmsMeter};
