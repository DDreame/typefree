//! Speech recognition trait and error types.
//!
//! The [`SpeechRecognizer`] trait defines the interface for speech-to-text
//! engines. Implementations include:
//! - [`MockRecognizer`](super::mock::MockRecognizer) (behind `mock` feature)
//! - [`SysRecognizer`](super::sys::SysRecognizer) (placeholder for platform
//!   implementations)

use crate::error::VoiceError;

/// Alias for errors produced by speech recognizer operations.
pub type SpeechError = VoiceError;

/// Trait for speech recognition engines.
///
/// # Lifecycle
/// ```text
/// start() → feed_audio() (repeated) → stop()
///              ↓
///     on_result callback invoked with (text, is_final)
/// ```
///
/// # Example (mock)
/// ```
/// use voice_input_core::speech::SpeechRecognizer;
/// use voice_input_core::speech::MockRecognizer;
///
/// let mut rec = MockRecognizer::default();
/// rec.start("en-US", Box::new(|text, is_final| {
///     println!("{} ({})", text, if is_final { "final" } else { "partial" });
/// })).unwrap();
/// rec.feed_audio(&[0.1_f32; 512]).unwrap();
/// rec.stop().unwrap();
/// ```
pub trait SpeechRecognizer: Send {
    /// Start a recognition session with the given BCP-47 language tag.
    ///
    /// The `on_result` callback receives the transcribed text and a flag
    /// indicating whether this is a final result (`true`) or a partial
    /// hypothesis (`false`).
    fn start(
        &mut self,
        language: &str,
        on_result: Box<dyn Fn(String, bool) + Send>,
    ) -> Result<(), SpeechError>;

    /// Feed raw mono `f32` PCM audio samples to the recognizer.
    fn feed_audio(&mut self, data: &[f32]) -> Result<(), SpeechError>;

    /// Stop the recognition session and finalize any pending results.
    fn stop(&mut self) -> Result<(), SpeechError>;
}
