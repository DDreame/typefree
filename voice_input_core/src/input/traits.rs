//! Input method and clipboard abstraction traits.
//!
//! These traits define the platform-independent interface for:
//! - Detecting and switching input methods (for CJK-safe paste)
//! - Clipboard read/write operations
//! - Paste key simulation
//!
//! Platform companion crates implement these traits using OS-specific APIs.

use crate::error::VoiceError;

/// Error type for input method operations.
pub type InputMethodError = VoiceError;

/// Error type for clipboard operations.
pub type ClipboardError = VoiceError;

/// Error type for paste simulation.
pub type PasteError = VoiceError;

/// Trait for detecting and switching input methods.
///
/// This is needed for safe paste in CJK contexts — if a CJK IME is active
/// when paste is simulated, the keystroke may be consumed by the IME rather
/// than the target application.
pub trait InputMethodManager: Send + Sync {
    /// Check whether a CJK (Chinese/Japanese/Korean) input method is
    /// currently active.
    fn is_cjk_active(&self) -> bool;

    /// Switch the current input method to ASCII (e.g., U.S. layout).
    fn switch_to_ascii(&self) -> Result<(), InputMethodError>;

    /// Restore the previously active input method.
    fn restore_previous(&self) -> Result<(), InputMethodError>;
}

/// Trait for clipboard read/write operations.
pub trait Clipboard: Send + Sync {
    /// Read the current clipboard content as text.
    fn read(&self) -> Result<String, ClipboardError>;

    /// Write text to the clipboard.
    fn write(&self, text: &str) -> Result<(), ClipboardError>;
}

/// Trait for simulating paste keystroke (Ctrl+V / Cmd+V).
///
/// The actual key injection is performed by the platform layer.
pub trait PasteSimulator: Send + Sync {
    /// Simulate a paste keystroke (platform-dependent: Ctrl+V or Cmd+V).
    fn simulate_paste(&self) -> Result<(), PasteError>;
}
