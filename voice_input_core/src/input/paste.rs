//! Safe paste orchestration logic.
//!
//! The `paste_text` function orchestrates a safe paste that handles CJK
//! input method switching:
//!
//! ```text
//! 1. Save current clipboard content
//! 2. If CJK IME active, switch to ASCII
//! 3. Copy text to clipboard
//! 4. Simulate paste (Ctrl+V / Cmd+V)
//! 5. Wait for paste completion (delay or signal)
//! 6. If switched, restore previous IME
//! 7. Restore saved clipboard content
//! ```
//!
//! The library does NOT call OS APIs directly — it depends on trait objects
//! injected by the platform layer.

use crate::error::VoiceError;
use super::traits::{Clipboard, InputMethodManager, PasteSimulator};

/// Error type for paste operations.
pub type PasteError = VoiceError;

/// Configuration for the paste operation.
#[derive(Debug, Clone)]
pub struct PasteConfig {
    /// Delay in milliseconds to wait for paste to complete before restoring
    /// the input method and clipboard (default: 100).
    pub completion_delay_ms: u64,
}

impl Default for PasteConfig {
    fn default() -> Self {
        Self {
            completion_delay_ms: 100,
        }
    }
}

/// Orchestrate a platform-safe paste operation.
///
/// # Arguments
/// * `text` — The text to paste.
/// * `ime` — Platform input method manager.
/// * `clipboard` — Platform clipboard.
/// * `paste_sim` — Platform paste simulator.
/// * `config` — Paste configuration (delay, etc.).
/// * `wait_delay` — Function to wait for the given duration in milliseconds.
///
/// # Returns
/// `Ok(())` on success, or an error describing what failed.
///
/// # Panics
/// This function does not panic. All errors are returned.
pub fn paste_text(
    text: &str,
    ime: &dyn InputMethodManager,
    clipboard: &dyn Clipboard,
    paste_sim: &dyn PasteSimulator,
    config: &PasteConfig,
    wait_delay: &dyn Fn(u64),
) -> Result<(), PasteError> {
    // 1. Save current clipboard content
    let saved = clipboard.read().unwrap_or_default();

    // 2. If CJK IME is active, switch to ASCII
    let switched = ime.is_cjk_active();
    if switched {
        ime.switch_to_ascii().map_err(|e| {
            PasteError::InputMethod(format!("Failed to switch to ASCII: {}", e))
        })?;
    }

    // 3. Copy text to clipboard
    clipboard.write(text).map_err(|e| {
        // Attempt to restore clipboard before returning error
        let _ = clipboard.write(&saved);
        PasteError::Clipboard(format!("Failed to write to clipboard: {}", e))
    })?;

    // 4. Simulate paste
    let paste_result = paste_sim.simulate_paste();

    // 5. Wait for paste to complete
    wait_delay(config.completion_delay_ms);

    // 6. If switched, restore previous IME
    if switched {
        let _ = ime.restore_previous();
    }

    // 7. Restore saved clipboard content
    let _ = clipboard.write(&saved);

    // Check paste result after cleanup
    paste_result.map_err(|e| PasteError::Paste(format!("Paste simulation failed: {}", e)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::traits::{Clipboard, InputMethodManager, PasteSimulator, InputMethodError, ClipboardError};
    use std::sync::Mutex;

    struct MockIme {
        is_cjk: bool,
        switched_to_ascii: Mutex<bool>,
        restored: Mutex<bool>,
    }

    impl MockIme {
        fn new(is_cjk: bool) -> Self {
            Self {
                is_cjk,
                switched_to_ascii: Mutex::new(false),
                restored: Mutex::new(false),
            }
        }
    }

    impl InputMethodManager for MockIme {
        fn is_cjk_active(&self) -> bool {
            self.is_cjk
        }

        fn switch_to_ascii(&self) -> Result<(), InputMethodError> {
            *self.switched_to_ascii.lock().unwrap() = true;
            Ok(())
        }

        fn restore_previous(&self) -> Result<(), InputMethodError> {
            *self.restored.lock().unwrap() = true;
            Ok(())
        }
    }

    struct MockClipboard {
        content: Mutex<String>,
    }

    impl MockClipboard {
        fn new(initial: &str) -> Self {
            Self { content: Mutex::new(initial.to_string()) }
        }
    }

    impl Clipboard for MockClipboard {
        fn read(&self) -> Result<String, ClipboardError> {
            Ok(self.content.lock().unwrap().clone())
        }

        fn write(&self, text: &str) -> Result<(), ClipboardError> {
            *self.content.lock().unwrap() = text.to_string();
            Ok(())
        }
    }

    struct MockPasteSimulator;

    impl PasteSimulator for MockPasteSimulator {
        fn simulate_paste(&self) -> Result<(), PasteError> {
            Ok(())
        }
    }

    #[test]
    fn paste_without_cjk_does_not_switch() {
        let ime = MockIme::new(false);
        let clipboard = MockClipboard::new("old content");
        let paste_sim = MockPasteSimulator;
        let config = PasteConfig { completion_delay_ms: 0 };

        paste_text("hello", &ime, &clipboard, &paste_sim, &config, &|_| {}).unwrap();

        assert!(!*ime.switched_to_ascii.lock().unwrap());
        assert!(!*ime.restored.lock().unwrap());
        // Clipboard should be restored
        assert_eq!(clipboard.read().unwrap(), "old content");
    }

    #[test]
    fn paste_with_cjk_switches_and_restores() {
        let ime = MockIme::new(true);
        let clipboard = MockClipboard::new("old content");
        let paste_sim = MockPasteSimulator;
        let config = PasteConfig { completion_delay_ms: 0 };

        paste_text("你好", &ime, &clipboard, &paste_sim, &config, &|_| {}).unwrap();

        assert!(*ime.switched_to_ascii.lock().unwrap());
        assert!(*ime.restored.lock().unwrap());
        assert_eq!(clipboard.read().unwrap(), "old content");
    }
}
