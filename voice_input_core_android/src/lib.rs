//! # voice_input_core_android
//!
//! Android platform implementations for `voice_input_core` traits.
//!
//! This crate provides:
//! - `MediaRecorder` / `AudioRecord` integration
//! - `SpeechRecognizer` intents
//! - Clipboard manager access
//!
//! ## Platform Support
//! - Android API 24+

use voice_input_core::input::{Clipboard, InputMethodManager, PasteSimulator};
use voice_input_core::language::LanguageStore;
use voice_input_core::speech::SpeechRecognizer;

/// Android speech recognizer stub.
pub struct AndroidSpeechRecognizer;

impl SpeechRecognizer for AndroidSpeechRecognizer {
    fn start(
        &mut self,
        _language: &str,
        _on_result: Box<dyn Fn(String, bool) + Send>,
    ) -> Result<(), voice_input_core::speech::SpeechError> {
        unimplemented!("Android SpeechRecognizer integration not yet implemented")
    }

    fn feed_audio(&mut self, _data: &[f32]) -> Result<(), voice_input_core::speech::SpeechError> {
        unimplemented!("Android SpeechRecognizer integration not yet implemented")
    }

    fn stop(&mut self) -> Result<(), voice_input_core::speech::SpeechError> {
        unimplemented!("Android SpeechRecognizer integration not yet implemented")
    }
}

/// Android input method manager stub.
pub struct AndroidInputMethodManager;

impl InputMethodManager for AndroidInputMethodManager {
    fn is_cjk_active(&self) -> bool {
        false
    }

    fn switch_to_ascii(&self) -> Result<(), voice_input_core::input::InputMethodError> {
        Ok(())
    }

    fn restore_previous(&self) -> Result<(), voice_input_core::input::InputMethodError> {
        Ok(())
    }
}

/// Android clipboard implementation stub.
pub struct AndroidClipboard;

impl Clipboard for AndroidClipboard {
    fn read(&self) -> Result<String, voice_input_core::input::ClipboardError> {
        unimplemented!("Android ClipboardManager not yet implemented")
    }

    fn write(&self, _text: &str) -> Result<(), voice_input_core::input::ClipboardError> {
        unimplemented!("Android ClipboardManager not yet implemented")
    }
}

/// Android paste simulator stub.
pub struct AndroidPasteSimulator;

impl PasteSimulator for AndroidPasteSimulator {
    fn simulate_paste(&self) -> Result<(), voice_input_core::input::PasteError> {
        unimplemented!("Android paste simulation not yet implemented")
    }
}

/// Android SharedPreferences-backed language store.
pub struct AndroidLanguageStore;

impl LanguageStore for AndroidLanguageStore {
    fn get(&self) -> String {
        unimplemented!("SharedPreferences language storage not yet implemented")
    }

    fn set(&self, _tag: &str) -> Result<(), voice_input_core::language::LanguageError> {
        unimplemented!("SharedPreferences language storage not yet implemented")
    }
}
