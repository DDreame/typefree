//! Speech recognition abstraction.
//!
//! Defines the [`SpeechRecognizer`] trait and provides:
//! - [`MockRecognizer`] (`mock` feature) — dummy recognizer for testing
//! - [`SysRecognizer`] (`sys-standalone` feature) — placeholder for platform APIs
//! - [`RecognitionState`] — state machine for session lifecycle

pub mod state_machine;

#[cfg(feature = "mock")]
pub mod mock;
#[cfg(feature = "mock")]
pub use mock::MockRecognizer;

#[cfg(feature = "sys-standalone")]
pub mod sys;
#[cfg(feature = "sys-standalone")]
pub use sys::SysRecognizer;

#[cfg(feature = "api")]
pub mod api;
#[cfg(feature = "api")]
pub use api::{ApiRecognizer, ApiRecognizerConfig};

pub mod traits;
pub use traits::{SpeechError, SpeechRecognizer};
pub use state_machine::RecognitionState;
