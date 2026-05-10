//! Unified error types for the voice input core library.

/// Common error type used across all modules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VoiceError {
    /// The operation was called in the wrong state.
    InvalidState(String),
    /// An invalid language tag was provided.
    InvalidLanguage(String),
    /// An I/O or system error occurred.
    Io(String),
    /// Clipboard operation failed.
    Clipboard(String),
    /// Input method operation failed.
    InputMethod(String),
    /// Paste simulation failed.
    Paste(String),
    /// An LLM request failed or timed out.
    Llm(String),
    /// A generic error.
    Other(String),
}

impl core::fmt::Display for VoiceError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            VoiceError::InvalidState(msg) => write!(f, "Invalid state: {}", msg),
            VoiceError::InvalidLanguage(msg) => write!(f, "Invalid language: {}", msg),
            VoiceError::Io(msg) => write!(f, "I/O error: {}", msg),
            VoiceError::Clipboard(msg) => write!(f, "Clipboard error: {}", msg),
            VoiceError::InputMethod(msg) => write!(f, "Input method error: {}", msg),
            VoiceError::Paste(msg) => write!(f, "Paste error: {}", msg),
            VoiceError::Llm(msg) => write!(f, "LLM error: {}", msg),
            VoiceError::Other(msg) => write!(f, "{}", msg),
        }
    }
}

impl std::error::Error for VoiceError {}
