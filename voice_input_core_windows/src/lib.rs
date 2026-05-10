//! # voice_input_core_windows
//!
//! Windows platform implementations for `voice_input_core` traits.
//!
//! This crate provides:
//! - `System.Speech` or Azure Cognitive Services integration
//! - Keyboard layout detection for CJK
//! - Clipboard access via `clipboard-win`
//! - Paste simulation via `SendInput`

use voice_input_core::input::{Clipboard, InputMethodManager, PasteSimulator};
use voice_input_core::language::LanguageStore;
use voice_input_core::speech::SpeechRecognizer;

/// Windows speech recognizer stub.
pub struct WindowsSpeechRecognizer;

impl SpeechRecognizer for WindowsSpeechRecognizer {
    fn start(
        &mut self,
        _language: &str,
        _on_result: Box<dyn Fn(String, bool) + Send>,
    ) -> Result<(), voice_input_core::speech::SpeechError> {
        unimplemented!("Windows SpeechRecognizer integration not yet implemented")
    }

    fn feed_audio(&mut self, _data: &[f32]) -> Result<(), voice_input_core::speech::SpeechError> {
        unimplemented!("Windows SpeechRecognizer integration not yet implemented")
    }

    fn stop(&mut self) -> Result<(), voice_input_core::speech::SpeechError> {
        unimplemented!("Windows SpeechRecognizer integration not yet implemented")
    }
}

/// Windows input method manager stub.
pub struct WindowsInputMethodManager;

impl InputMethodManager for WindowsInputMethodManager {
    fn is_cjk_active(&self) -> bool {
        // Placeholder: will check current keyboard layout via GetKeyboardLayout
        false
    }

    fn switch_to_ascii(&self) -> Result<(), voice_input_core::input::InputMethodError> {
        // Placeholder: will call LoadKeyboardLayoutW("00000409")
        Ok(())
    }

    fn restore_previous(&self) -> Result<(), voice_input_core::input::InputMethodError> {
        // Placeholder: will restore saved layout
        Ok(())
    }
}

/// Windows clipboard implementation stub.
pub struct WindowsClipboard;

impl Clipboard for WindowsClipboard {
    fn read(&self) -> Result<String, voice_input_core::input::ClipboardError> {
        unimplemented!("Clipboard-win integration not yet implemented")
    }

    fn write(&self, _text: &str) -> Result<(), voice_input_core::input::ClipboardError> {
        unimplemented!("Clipboard-win integration not yet implemented")
    }
}

/// Windows paste simulator stub.
pub struct WindowsPasteSimulator;

impl PasteSimulator for WindowsPasteSimulator {
    fn simulate_paste(&self) -> Result<(), voice_input_core::input::PasteError> {
        unimplemented!("SendInput paste simulation not yet implemented")
    }
}

/// Windows Registry-backed language store.
pub struct WindowsLanguageStore;

impl LanguageStore for WindowsLanguageStore {
    fn get(&self) -> String {
        unimplemented!("Registry language storage not yet implemented")
    }

    fn set(&self, _tag: &str) -> Result<(), voice_input_core::language::LanguageError> {
        unimplemented!("Registry language storage not yet implemented")
    }
}
