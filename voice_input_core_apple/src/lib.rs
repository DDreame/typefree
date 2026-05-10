//! # voice_input_core_apple
//!
//! Apple platform (macOS/iOS) implementations for `voice_input_core` traits.
//!
//! This crate provides:
//! - `SFSpeechRecognizer` integration
//! - Input method switching via Carbon/Cocoa
//! - Clipboard access via `NSPasteboard`
//! - Paste simulation via `CGEvent`
//!
//! ## Platform Support
//! - macOS 12.0+
//! - iOS 15.0+

use voice_input_core::input::{Clipboard, InputMethodManager, PasteSimulator};
use voice_input_core::language::LanguageStore;
use voice_input_core::speech::SpeechRecognizer;

/// Apple platform speech recognizer stub.
///
/// Will wrap `SFSpeechRecognizer` for real speech-to-text on Apple platforms.
pub struct AppleSpeechRecognizer;

impl SpeechRecognizer for AppleSpeechRecognizer {
    fn start(
        &mut self,
        _language: &str,
        _on_result: Box<dyn Fn(String, bool) + Send>,
    ) -> Result<(), voice_input_core::speech::SpeechError> {
        unimplemented!("Apple SFSpeechRecognizer integration not yet implemented")
    }

    fn feed_audio(&mut self, _data: &[f32]) -> Result<(), voice_input_core::speech::SpeechError> {
        unimplemented!("Apple SFSpeechRecognizer integration not yet implemented")
    }

    fn stop(&mut self) -> Result<(), voice_input_core::speech::SpeechError> {
        unimplemented!("Apple SFSpeechRecognizer integration not yet implemented")
    }
}

/// Apple input method manager stub.
///
/// Wraps Carbon Text Input Sources API for CJK detection and switching.
pub struct AppleInputMethodManager;

impl InputMethodManager for AppleInputMethodManager {
    fn is_cjk_active(&self) -> bool {
        // Placeholder: will query TISCopyCurrentKeyboardInputSource
        false
    }

    fn switch_to_ascii(&self) -> Result<(), voice_input_core::input::InputMethodError> {
        // Placeholder: will call TISSelectInputSource for U.S. layout
        Ok(())
    }

    fn restore_previous(&self) -> Result<(), voice_input_core::input::InputMethodError> {
        // Placeholder: will restore saved input source
        Ok(())
    }
}

/// Apple clipboard implementation stub.
///
/// Wraps NSPasteboard for clipboard operations.
pub struct AppleClipboard;

impl Clipboard for AppleClipboard {
    fn read(&self) -> Result<String, voice_input_core::input::ClipboardError> {
        unimplemented!("NSPasteboard integration not yet implemented")
    }

    fn write(&self, _text: &str) -> Result<(), voice_input_core::input::ClipboardError> {
        unimplemented!("NSPasteboard integration not yet implemented")
    }
}

/// Apple paste simulator stub.
///
/// Uses CGEvent to simulate Cmd+V keystroke.
pub struct ApplePasteSimulator;

impl PasteSimulator for ApplePasteSimulator {
    fn simulate_paste(&self) -> Result<(), voice_input_core::input::PasteError> {
        unimplemented!("CGEvent paste simulation not yet implemented")
    }
}

/// Apple UserDefaults-backed language store.
pub struct AppleLanguageStore;

impl LanguageStore for AppleLanguageStore {
    fn get(&self) -> String {
        unimplemented!("UserDefaults language storage not yet implemented")
    }

    fn set(&self, _tag: &str) -> Result<(), voice_input_core::language::LanguageError> {
        unimplemented!("UserDefaults language storage not yet implemented")
    }
}
