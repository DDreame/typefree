//! Event bus and event definitions for the voice input engine.
//!
//! The event bus allows platform layers to subscribe to engine events
//! including state changes, transcription updates, RMS meter readings,
//! warnings, and errors.
//!
//! # Thread Safety
//! The event bus uses `Arc<RwLock<>>` internally and is `Send + Sync`.

use crate::state::VoiceInputState;
use std::sync::RwLock;

/// Events emitted by the voice input engine.
#[derive(Debug, Clone)]
pub enum VoiceEvent {
    /// The engine state changed.
    StateChanged(VoiceInputState),

    /// Transcription update with text and is_final flag.
    TranscriptionUpdate {
        /// The transcribed text (partial or final).
        text: String,
        /// Whether this is a final result.
        is_final: bool,
    },

    /// RMS meter update with 5 bar amplitudes [0.0, 1.0].
    RmsUpdate([f32; 5]),

    /// Non-fatal warning (e.g., LLM timeout falling back to raw text).
    Warning(String),

    /// Fatal or recoverable error.
    Error(String),
}

/// Type alias for event subscribers.
type Subscriber = Box<dyn Fn(&VoiceEvent) + Send + Sync>;

/// Event bus for broadcasting engine events to subscribers.
///
/// # Example
/// ```
/// use voice_input_core::events::{EventBus, VoiceEvent};
///
/// let bus = EventBus::new();
/// bus.subscribe(Box::new(|e| match e {
///     VoiceEvent::StateChanged(state) => println!("State: {:?}", state),
///     _ => {}
/// }));
/// bus.emit(&VoiceEvent::Warning("test".into()));
/// ```
pub struct EventBus {
    subscribers: RwLock<Vec<Subscriber>>,
}

impl EventBus {
    /// Create a new, empty event bus.
    pub fn new() -> Self {
        Self {
            subscribers: RwLock::new(Vec::new()),
        }
    }

    /// Subscribe to all events. Returns the number of current subscribers.
    pub fn subscribe(&self, callback: Subscriber) {
        let mut subs = self.subscribers.write().unwrap();
        subs.push(callback);
    }

    /// Emit an event to all subscribers.
    pub fn emit(&self, event: &VoiceEvent) {
        let subs = self.subscribers.read().unwrap();
        for sub in subs.iter() {
            sub(event);
        }
    }

    /// Remove all subscribers.
    pub fn clear(&self) {
        let mut subs = self.subscribers.write().unwrap();
        subs.clear();
    }

    /// Return the number of current subscribers.
    pub fn subscriber_count(&self) -> usize {
        self.subscribers.read().unwrap().len()
    }
}

impl Default for EventBus {
    fn default() -> Self {
        Self::new()
    }
}
