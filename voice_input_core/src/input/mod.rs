//! Input method, clipboard, and paste abstraction.
//!
//! Provides traits for platform-independent input method detection,
//! clipboard operations, and the high-level `paste_text` orchestration
//! that handles CJK-safe paste sequences.

pub mod paste;
pub mod traits;

pub use paste::{paste_text, PasteConfig, PasteError};
pub use traits::{Clipboard, ClipboardError, InputMethodError, InputMethodManager, PasteError as PasteTraitError, PasteSimulator};
