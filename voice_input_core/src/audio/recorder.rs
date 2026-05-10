//! Real-time audio recorder using `cpal`.
//!
//! Captures microphone input and delivers `f32` PCM samples through a
//! callback. This module is enabled by the `api` feature flag.

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::Arc;

/// Error type for audio recording operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecorderError {
    NoDevice,
    DeviceUnavailable(String),
    BuildStreamError(String),
    PlayStreamError(String),
    InvalidConfig(String),
}

impl std::fmt::Display for RecorderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RecorderError::NoDevice => write!(f, "No audio input device found"),
            RecorderError::DeviceUnavailable(s) => write!(f, "Device unavailable: {}", s),
            RecorderError::BuildStreamError(s) => write!(f, "Failed to build stream: {}", s),
            RecorderError::PlayStreamError(s) => write!(f, "Failed to play stream: {}", s),
            RecorderError::InvalidConfig(s) => write!(f, "Invalid config: {}", s),
        }
    }
}

impl std::error::Error for RecorderError {}

/// Simple audio recorder that streams microphone input to a callback.
pub struct AudioRecorder {
    device_name: String,
    sample_rate: u32,
    channels: u16,
}

impl AudioRecorder {
    /// Find the default input device and create a recorder.
    pub fn new() -> Result<Self, RecorderError> {
        let host = cpal::default_host();
        let device = host
            .default_input_device()
            .ok_or(RecorderError::NoDevice)?;

        let name = device.name().unwrap_or_else(|_| "Unknown".to_string());
        log::info!("Using audio input device: {}", name);

        let config = device
            .default_input_config()
            .map_err(|e| RecorderError::InvalidConfig(e.to_string()))?;

        let sample_rate = config.sample_rate().0;
        let channels = config.channels();

        log::info!(
            "Audio config: {} Hz, {} channels, {:?}",
            sample_rate,
            channels,
            config.sample_format()
        );

        Ok(Self {
            device_name: name,
            sample_rate,
            channels,
        })
    }

    /// Return the configured sample rate.
    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    /// Return the number of channels.
    pub fn channels(&self) -> u16 {
        self.channels
    }

    /// Return the device name.
    pub fn device_name(&self) -> &str {
        &self.device_name
    }

    /// Start recording. PCM `f32` samples are delivered to the `on_samples`
    /// callback in real time. Returns a `RecordingHandle` that can be used
    /// to stop the stream.
    ///
    /// # Panics
    /// Panics if called when a recording is already active.
    pub fn start<F>(self, on_samples: F) -> Result<RecordingHandle, RecorderError>
    where
        F: FnMut(&[f32]) + Send + 'static,
    {
        let host = cpal::default_host();
        let device = host
            .default_input_device()
            .ok_or(RecorderError::NoDevice)?;

        let config = device
            .default_input_config()
            .map_err(|e| RecorderError::InvalidConfig(e.to_string()))?;

        let sample_rate = config.sample_rate().0;
        let channels = config.channels();
        let format = config.sample_format();

        let running = Arc::new(AtomicBool::new(true));
        let running_clone = running.clone();

        let (stop_tx, stop_rx) = mpsc::channel::<()>();

        let on_samples = on_samples;

        let stream = match format {
            cpal::SampleFormat::F32 => build_stream_f32(
                &device,
                &config.into(),
                channels,
                running_clone,
                stop_rx,
                on_samples,
            ),
            cpal::SampleFormat::I16 => build_stream_i16(
                &device,
                &config.into(),
                channels,
                running_clone,
                stop_rx,
                on_samples,
            ),
            cpal::SampleFormat::U16 => build_stream_u16(
                &device,
                &config.into(),
                channels,
                running_clone,
                stop_rx,
                on_samples,
            ),
            _ => Err(RecorderError::InvalidConfig(format!(
                "Unsupported sample format: {:?}",
                format
            ))),
        }?;

        stream
            .play()
            .map_err(|e| RecorderError::PlayStreamError(e.to_string()))?;

        Ok(RecordingHandle {
            _stream: stream,
            running,
            sample_rate,
            stop_sender: stop_tx,
        })
    }
}

/// Handle to an active recording session. Drop or call `stop()` to end it.
pub struct RecordingHandle {
    _stream: cpal::Stream,
    running: Arc<AtomicBool>,
    sample_rate: u32,
    stop_sender: Sender<()>,
}

impl RecordingHandle {
    /// Signal the recording to stop. The stream will be dropped when this
    /// handle goes out of scope.
    pub fn stop(self) {
        self.running.store(false, Ordering::Relaxed);
        let _ = self.stop_sender.send(());
        // `_stream` is dropped here, closing the audio device.
    }

    /// Return the sample rate of this recording.
    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }
}

// ---------------------------------------------------------------------------
// Stream builders for each sample format
// ---------------------------------------------------------------------------

fn build_stream_f32(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    channels: u16,
    running: Arc<AtomicBool>,
    _stop_rx: mpsc::Receiver<()>,
    mut callback: impl FnMut(&[f32]) + Send + 'static,
) -> Result<cpal::Stream, RecorderError> {
    let channels = channels as usize;
    let err_fn = |err| eprintln!("Audio stream error: {}", err);

    let stream = device
        .build_input_stream(
            config,
            move |data: &[f32], _info: &cpal::InputCallbackInfo| {
                if !running.load(Ordering::Relaxed) {
                    return;
                }
                // Downmix to mono if needed
                if channels == 1 {
                    callback(data);
                } else {
                    let mono: Vec<f32> = data
                        .chunks(channels)
                        .map(|chunk| chunk.iter().sum::<f32>() / channels as f32)
                        .collect();
                    callback(&mono);
                }
            },
            err_fn,
            None,
        )
        .map_err(|e| RecorderError::BuildStreamError(e.to_string()))?;

    Ok(stream)
}

fn build_stream_i16(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    channels: u16,
    running: Arc<AtomicBool>,
    _stop_rx: mpsc::Receiver<()>,
    mut callback: impl FnMut(&[f32]) + Send + 'static,
) -> Result<cpal::Stream, RecorderError> {
    let channels = channels as usize;
    let err_fn = |err| eprintln!("Audio stream error: {}", err);

    let stream = device
        .build_input_stream(
            config,
            move |data: &[i16], _info: &cpal::InputCallbackInfo| {
                if !running.load(Ordering::Relaxed) {
                    return;
                }
                let f32_data: Vec<f32> = data
                    .iter()
                    .map(|&s| s as f32 / i16::MAX as f32)
                    .collect();
                if channels == 1 {
                    callback(&f32_data);
                } else {
                    let mono: Vec<f32> = f32_data
                        .chunks(channels)
                        .map(|chunk| chunk.iter().sum::<f32>() / channels as f32)
                        .collect();
                    callback(&mono);
                }
            },
            err_fn,
            None,
        )
        .map_err(|e| RecorderError::BuildStreamError(e.to_string()))?;

    Ok(stream)
}

fn build_stream_u16(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    channels: u16,
    running: Arc<AtomicBool>,
    _stop_rx: mpsc::Receiver<()>,
    mut callback: impl FnMut(&[f32]) + Send + 'static,
) -> Result<cpal::Stream, RecorderError> {
    let channels = channels as usize;
    let err_fn = |err| eprintln!("Audio stream error: {}", err);

    let stream = device
        .build_input_stream(
            config,
            move |data: &[u16], _info: &cpal::InputCallbackInfo| {
                if !running.load(Ordering::Relaxed) {
                    return;
                }
                let f32_data: Vec<f32> = data
                    .iter()
                    .map(|&s| (s as f32 / u16::MAX as f32) * 2.0 - 1.0)
                    .collect();
                if channels == 1 {
                    callback(&f32_data);
                } else {
                    let mono: Vec<f32> = f32_data
                        .chunks(channels)
                        .map(|chunk| chunk.iter().sum::<f32>() / channels as f32)
                        .collect();
                    callback(&mono);
                }
            },
            err_fn,
            None,
        )
        .map_err(|e| RecorderError::BuildStreamError(e.to_string()))?;

    Ok(stream)
}
