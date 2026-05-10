//! Recognition state machine.
//!
//! Manages the lifecycle of a speech recognition session:
//! ```text
//! Idle → Listening → Recognizing(partial) ⇄ Recognizing(updated)
//!                        ↓
//!                   Done(final) or Error
//! ```
//!
//! All state transitions are validated — illegal transitions are rejected.

/// States of a speech recognition session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecognitionState {
    /// No active session.
    Idle,
    /// Actively receiving audio, no transcription yet.
    Listening,
    /// Transcription in progress with partial result.
    Recognizing {
        /// The current partial transcription text.
        partial: String,
    },
    /// Session completed with final transcription.
    Done {
        /// The final transcription text.
        final_text: String,
    },
    /// Session terminated due to an error.
    Error {
        /// Human-readable error message.
        message: String,
    },
}

impl RecognitionState {
    /// Attempt to transition from the current state to `next`.
    ///
    /// Returns `Ok(next)` if the transition is valid, `Err` with a message
    /// otherwise.
    pub fn transition(&self, next: RecognitionState) -> Result<RecognitionState, String> {
        match (self, &next) {
            // Idle → anything except Done
            (RecognitionState::Idle, RecognitionState::Done { .. }) => Err(
                "Cannot transition from Idle directly to Done".into(),
            ),
            (RecognitionState::Idle, _) => Ok(next),

            // Listening → Recognizing, Done, Error
            (RecognitionState::Listening, RecognitionState::Idle) => Err(
                "Cannot transition from Listening back to Idle".into(),
            ),
            (RecognitionState::Listening, _) => Ok(next),

            // Recognizing → Recognizing (update), Done, Error
            (RecognitionState::Recognizing { .. }, RecognitionState::Recognizing { .. }) => {
                Ok(next)
            }
            (RecognitionState::Recognizing { .. }, RecognitionState::Done { .. }) => Ok(next),
            (RecognitionState::Recognizing { .. }, RecognitionState::Error { .. }) => Ok(next),
            (RecognitionState::Recognizing { .. }, _) => Err(
                "Recognizing can only transition to Recognizing(update), Done, or Error".into(),
            ),

            // Done → Idle (reset)
            (RecognitionState::Done { .. }, RecognitionState::Idle) => Ok(next),
            (RecognitionState::Done { .. }, _) => Err(
                "Done can only transition to Idle".into(),
            ),

            // Error → Idle (reset)
            (RecognitionState::Error { .. }, RecognitionState::Idle) => Ok(next),
            (RecognitionState::Error { .. }, _) => Err(
                "Error can only transition to Idle".into(),
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idle_to_listening() {
        let next = RecognitionState::Idle
            .transition(RecognitionState::Listening)
            .unwrap();
        assert_eq!(next, RecognitionState::Listening);
    }

    #[test]
    fn idle_to_error() {
        let next = RecognitionState::Idle
            .transition(RecognitionState::Error {
                message: "test".into(),
            })
            .unwrap();
        assert!(matches!(next, RecognitionState::Error { .. }));
    }

    #[test]
    fn idle_to_done_is_invalid() {
        let result = RecognitionState::Idle.transition(RecognitionState::Done {
            final_text: "x".into(),
        });
        assert!(result.is_err());
    }

    #[test]
    fn recognizing_to_done() {
        let result = RecognitionState::Recognizing {
            partial: "partial".into(),
        }
        .transition(RecognitionState::Done {
            final_text: "done".into(),
        });
        assert!(result.is_ok());
    }

    #[test]
    fn done_to_idle_is_valid() {
        let result = RecognitionState::Done {
            final_text: "done".into(),
        }
        .transition(RecognitionState::Idle);
        assert!(result.is_ok());
    }
}
