//! Global voice input state.
//!
//! Defines the top-level [`VoiceInputState`] enum representing the overall
//! engine status, and provides a thread-safe engine state container.

/// Global voice input engine state.
///
/// This mirrors the recognition state machine but adds engine-level states
/// like `Refining` (LLM post-processing) and `Error`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VoiceInputState {
    /// Engine is idle, no session active.
    Idle,
    /// Actively recording audio.
    Recording,
    /// Audio is being transcribed (partial results available).
    Transcribing(String),
    /// Transcription is being refined by the LLM.
    Refining,
    /// Transcription complete (final text available).
    Done,
    /// An unrecoverable error occurred.
    Error(String),
}
