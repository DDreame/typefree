//! System speech recognizer placeholder.
//!
//! This module provides a placeholder implementation that will dispatch to
//! platform-specific system speech recognition APIs via FFI. The actual
//! implementations live in companion crates:
//! - `voice_input_core_apple` — `SFSpeechRecognizer`
//! - `voice_input_core_windows` — `System.Speech` / Azure
//! - `voice_input_core_android` — `SpeechRecognizer` intent
//!
//! Enabled via the `sys-standalone` feature flag.

use super::traits::{SpeechError, SpeechRecognizer};

/// Placeholder system speech recognizer.
///
/// All methods log a warning and return `Ok(())`. Real implementations
/// should be provided by platform companion crates.
pub struct SysRecognizer {
    started: bool,
}

impl SysRecognizer {
    /// Create a new placeholder system recognizer.
    pub fn new() -> Self {
        Self { started: false }
    }
}

impl Default for SysRecognizer {
    fn default() -> Self {
        Self::new()
    }
}

impl SpeechRecognizer for SysRecognizer {
    fn start(
        &mut self,
        _language: &str,
        _on_result: Box<dyn Fn(String, bool) + Send>,
    ) -> Result<(), SpeechError> {
        log::warn!("SysRecognizer::start called — platform implementation not provided");
        self.started = true;
        Ok(())
    }

    fn feed_audio(&mut self, _data: &[f32]) -> Result<(), SpeechError> {
        if !self.started {
            return Err(SpeechError::InvalidState("SysRecognizer not started".into()));
        }
        Ok(())
    }

    fn stop(&mut self) -> Result<(), SpeechError> {
        if !self.started {
            return Err(SpeechError::InvalidState("SysRecognizer not started".into()));
        }
        self.started = false;
        Ok(())
    }
}
