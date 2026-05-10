//! # voice_input_core
//!
//! Platform-agnostic foundation for voice-typing applications targeting
//! macOS, Windows, iOS, and Android.
//!
//! ## Architecture
//!
//! The library is organized into modules:
//! - **audio** — PCM ring buffer, RMS metering, envelope follower
//! - **speech** — Speech recognition trait + mock/sys implementations
//! - **language** — BCP-47 validation and language persistence
//! - **input** — Input method, clipboard, and paste orchestration
//! - **llm** — Conservative LLM refinement client
//! - **events** — Event bus for state/transcription/meter updates
//! - **state** — Global engine state enum
//!
//! ## Porting to a New Platform
//!
//! 1. Create a new companion crate (e.g., `voice_input_core_linux`).
//! 2. Implement the platform traits:
//!    - [`speech::SpeechRecognizer`]
//!    - [`language::LanguageStore`]
//!    - [`input::InputMethodManager`]
//!    - [`input::Clipboard`]
//!    - [`input::PasteSimulator`]
//! 3. Wire them into a [`VoiceEngine`] instance.
//!
//! ## Feature Flags
//! - `std` (default) — Enable std library, threading
//! - `alloc` — Enable heap allocations
//! - `mock` — Mock speech recognizer for testing/demos
//! - `sys-standalone` — Placeholder system recognizer
//! - `api` — OpenAI-compatible transcription API client (reqwest + hound)
//! - `async` — LLM refinement client (reqwest + tokio)

#![cfg_attr(not(feature = "std"), no_std)]

#[cfg(feature = "alloc")]
extern crate alloc;

#[cfg(not(feature = "std"))]
use core as std;

pub mod audio;
pub mod error;
pub mod events;
pub mod input;
pub mod language;
pub mod llm;
pub mod speech;
pub mod state;

use error::VoiceError;
use events::EventBus;
use language::{LanguageStore, MemoryStore};
use std::sync::{Arc, RwLock};

#[cfg(feature = "api")]
use speech::ApiRecognizer;

#[cfg(all(feature = "mock", not(feature = "api")))]
use speech::MockRecognizer;

#[cfg(all(feature = "sys-standalone", not(feature = "mock"), not(feature = "api")))]
use speech::SysRecognizer;

use audio::AudioMeter;
pub use state::VoiceInputState;
use speech::SpeechRecognizer;

/// The core voice input engine.
///
/// Wraps all subsystems (audio, speech, language, events) behind a unified API
/// that can be exposed via FFI or used directly from Rust.
///
/// # Example
/// ```no_run
/// use voice_input_core::VoiceEngine;
///
/// let engine = VoiceEngine::new("en-US").unwrap();
/// engine.start_recording();
/// engine.feed_pcm(&[0.0_f32; 256]);
/// let bars = engine.poll_meter();
/// engine.stop_recording();
/// ```
pub struct VoiceEngine {
    event_bus: Arc<EventBus>,
    language_store: Arc<dyn LanguageStore>,
    audio_meter: Arc<RwLock<AudioMeter>>,
    recognizer: Arc<RwLock<Box<dyn SpeechRecognizer>>>,
    state: Arc<RwLock<VoiceInputState>>,
    llm_config: Arc<RwLock<llm::LlmConfig>>,
}

impl VoiceEngine {
    /// Create a new `VoiceEngine` with the given initial language tag.
    ///
    /// Uses [`MemoryStore`] for language persistence and
    /// [`MockRecognizer`] for speech recognition (when `mock` feature
    /// is enabled).
    pub fn new(initial_language: &str) -> Result<Self, VoiceError> {
        if !language::validate_language_tag(initial_language) {
            return Err(VoiceError::InvalidLanguage(initial_language.to_string()));
        }

        let event_bus = Arc::new(EventBus::new());
        let language_store: Arc<dyn LanguageStore> =
            Arc::new(MemoryStore::new(initial_language));
        let audio_meter = AudioMeter::with_defaults(8192)
            .ok_or_else(|| VoiceError::Other("Failed to create audio meter".into()))?;

        #[cfg(feature = "api")]
        let recognizer: Box<dyn SpeechRecognizer> = {
            let mut r = ApiRecognizer::default();
            let bus = event_bus.clone();
            let _ = r.start(initial_language, Box::new(move |text, is_final| {
                bus.emit(&events::VoiceEvent::TranscriptionUpdate {
                    text: text.clone(),
                    is_final,
                });
            }));
            Box::new(r)
        };

        #[cfg(all(not(feature = "api"), feature = "mock"))]
        let recognizer: Box<dyn SpeechRecognizer> = {
            let mut r = MockRecognizer::default();
            let bus = event_bus.clone();
            let _ = r.start(initial_language, Box::new(move |text, is_final| {
                bus.emit(&events::VoiceEvent::TranscriptionUpdate {
                    text: text.clone(),
                    is_final,
                });
            }));
            Box::new(r)
        };

        #[cfg(all(not(feature = "api"), not(feature = "mock"), feature = "sys-standalone"))]
        let recognizer: Box<dyn SpeechRecognizer> = {
            let bus = event_bus.clone();
            let mut r = SysRecognizer::default();
            let _ = r.start(initial_language, Box::new(move |text, is_final| {
                bus.emit(&events::VoiceEvent::TranscriptionUpdate {
                    text: text.clone(),
                    is_final,
                });
            }));
            Box::new(r)
        };

        Ok(Self {
            event_bus,
            language_store,
            audio_meter: Arc::new(RwLock::new(audio_meter)),
            recognizer: Arc::new(RwLock::new(recognizer)),
            state: Arc::new(RwLock::new(VoiceInputState::Idle)),
            llm_config: Arc::new(RwLock::new(llm::LlmConfig::default())),
        })
    }

    /// Set the current language.
    ///
    /// Returns an error if the tag is not valid BCP-47.
    pub fn set_language(&self, tag: &str) -> Result<(), VoiceError> {
        if !language::validate_language_tag(tag) {
            return Err(VoiceError::InvalidLanguage(tag.to_string()));
        }
        self.language_store.set(tag)
    }

    /// Get the current language tag.
    pub fn get_language(&self) -> String {
        self.language_store.get()
    }

    /// Set the LLM refinement configuration.
    pub fn set_llm_config(&self, config: llm::LlmConfig) {
        *self.llm_config.write().unwrap() = config;
    }

    /// Get a clone of the current LLM configuration.
    pub fn get_llm_config(&self) -> llm::LlmConfig {
        self.llm_config.read().unwrap().clone()
    }

    /// Start recording and begin a recognition session.
    pub fn start_recording(&self) {
        self.set_state(VoiceInputState::Recording);
        self.event_bus
            .emit(&events::VoiceEvent::StateChanged(VoiceInputState::Recording));
    }

    /// Feed raw PCM `f32` samples into the audio pipeline.
    pub fn feed_pcm(&self, samples: &[f32]) {
        // Feed into audio meter
        {
            let mut meter = self.audio_meter.write().unwrap();
            meter.feed_samples(samples);
        }

        // Feed into speech recognizer
        {
            let mut rec = self.recognizer.write().unwrap();
            let _ = rec.feed_audio(samples);
        }

        // Update state if we're recording
        {
            let state = self.state.read().unwrap();
            if *state == VoiceInputState::Recording {
                drop(state);
                self.set_state(VoiceInputState::Transcribing(String::new()));
                self.event_bus
                    .emit(&events::VoiceEvent::StateChanged(
                        VoiceInputState::Transcribing(String::new()),
                    ));
            }
        }
    }

    /// Stop recording and finalize the recognition session.
    pub fn stop_recording(&self) {
        {
            let mut rec = self.recognizer.write().unwrap();
            let _ = rec.stop();
        }

        self.set_state(VoiceInputState::Done);
        self.event_bus
            .emit(&events::VoiceEvent::StateChanged(VoiceInputState::Done));
    }

    /// Poll the current meter bar amplitudes for UI rendering.
    ///
    /// Returns 5 amplitude values in [0.0, 1.0].
    pub fn poll_meter(&self) -> [f32; 5] {
        let mut meter = self.audio_meter.write().unwrap();
        let bars = meter.poll_bars_jittered();
        self.event_bus
            .emit(&events::VoiceEvent::RmsUpdate(bars));
        bars
    }

    /// Subscribe to engine events.
    pub fn subscribe<F>(&self, callback: F)
    where
        F: Fn(&events::VoiceEvent) + Send + Sync + 'static,
    {
        self.event_bus.subscribe(Box::new(callback));
    }

    /// Get the current engine state.
    pub fn state(&self) -> VoiceInputState {
        self.state.read().unwrap().clone()
    }

    /// Get a reference to the event bus.
    pub fn event_bus(&self) -> &Arc<EventBus> {
        &self.event_bus
    }

    /// Get a reference to the audio meter (for direct access).
    pub fn audio_meter(&self) -> &Arc<RwLock<AudioMeter>> {
        &self.audio_meter
    }

    /// Reset the engine to idle state.
    pub fn reset(&self) {
        {
            let mut meter = self.audio_meter.write().unwrap();
            meter.reset();
        }
        self.set_state(VoiceInputState::Idle);
        self.event_bus
            .emit(&events::VoiceEvent::StateChanged(VoiceInputState::Idle));
    }

    fn set_state(&self, new_state: VoiceInputState) {
        let mut state = self.state.write().unwrap();
        *state = new_state;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn engine_creation_validates_language() {
        let engine = VoiceEngine::new("en-US");
        assert!(engine.is_ok());

        let bad = VoiceEngine::new("invalid!!!");
        assert!(bad.is_err());
    }

    #[test]
    fn engine_set_language() {
        let engine = VoiceEngine::new("en-US").unwrap();
        assert_eq!(engine.get_language(), "en-US");
        engine.set_language("zh-CN").unwrap();
        assert_eq!(engine.get_language(), "zh-CN");
    }

    #[test]
    fn engine_state_transitions() {
        let engine = VoiceEngine::new("en-US").unwrap();
        assert_eq!(engine.state(), VoiceInputState::Idle);
        engine.start_recording();
        assert_eq!(engine.state(), VoiceInputState::Recording);
        engine.feed_pcm(&[0.0_f32; 256]);
        assert!(matches!(engine.state(), VoiceInputState::Transcribing(_)));
        engine.stop_recording();
        assert_eq!(engine.state(), VoiceInputState::Done);
    }

    #[test]
    fn engine_poll_meter_returns_5_bars() {
        let engine = VoiceEngine::new("en-US").unwrap();
        let bars = engine.poll_meter();
        assert_eq!(bars.len(), 5);
        for &b in &bars {
            assert!(b >= 0.0 && b <= 1.0);
        }
    }
}
