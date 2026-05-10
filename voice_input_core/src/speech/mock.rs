//! Mock speech recognizer for testing and demos.
//!
//! Returns dummy transcriptions from an internal list with configurable
//! delays. Partial results are emitted as the "audio" is fed, and a
//! final result is delivered on `stop()`.
//!
//! Enabled via the `mock` feature flag.

use super::traits::{SpeechError, SpeechRecognizer};

/// Configuration for the mock recognizer.
#[derive(Debug, Clone)]
pub struct MockRecognizerConfig {
    /// Transcripts to cycle through.
    pub transcripts: Vec<String>,
    /// Number of `feed_audio` calls before emitting a partial result.
    pub partial_delay: usize,
}

impl Default for MockRecognizerConfig {
    fn default() -> Self {
        Self {
            transcripts: vec![
                "Hello, this is a mock transcription.".into(),
                "这是一条模拟语音识别结果。".into(),
                "混合中英文 mixed Chinese-English text 测试。".into(),
            ],
            partial_delay: 5,
        }
    }
}

/// Mock speech recognizer.
///
/// Cycles through a preset list of transcriptions. Partial results are
/// emitted during `feed_audio` calls; the final result is delivered on
/// `stop()`.
///
/// # Example
/// ```
/// use voice_input_core::speech::{MockRecognizer, SpeechRecognizer};
///
/// let mut rec = MockRecognizer::default();
/// rec.start("en-US", Box::new(|text, is_final| {
///     println!("{} ({})", text, is_final);
/// })).unwrap();
/// for _ in 0..10 {
///     rec.feed_audio(&[0.0_f32; 256]).unwrap();
/// }
/// rec.stop().unwrap();
/// ```
pub struct MockRecognizer {
    config: MockRecognizerConfig,
    transcript_index: usize,
    feed_count: usize,
    partial_chars: usize,
    current_transcript: String,
    callback: Option<Box<dyn Fn(String, bool) + Send>>,
    started: bool,
}

impl MockRecognizer {
    /// Create a new mock recognizer with the given configuration.
    pub fn new(config: MockRecognizerConfig) -> Self {
        let transcript = config.transcripts.first().cloned().unwrap_or_default();
        Self {
            config,
            transcript_index: 0,
            feed_count: 0,
            partial_chars: 0,
            current_transcript: transcript,
            callback: None,
            started: false,
        }
    }

    /// Return a reference to the current configuration.
    pub fn config(&self) -> &MockRecognizerConfig {
        &self.config
    }
}

impl Default for MockRecognizer {
    fn default() -> Self {
        Self::new(MockRecognizerConfig::default())
    }
}

impl SpeechRecognizer for MockRecognizer {
    fn start(
        &mut self,
        _language: &str,
        on_result: Box<dyn Fn(String, bool) + Send>,
    ) -> Result<(), SpeechError> {
        self.callback = Some(on_result);
        self.feed_count = 0;
        self.partial_chars = 0;
        self.started = true;
        // Cycle to the next transcript
        self.current_transcript = self.config.transcripts
            [self.transcript_index % self.config.transcripts.len()]
        .clone();
        self.transcript_index = self.transcript_index.wrapping_add(1);
        Ok(())
    }

    fn feed_audio(&mut self, _data: &[f32]) -> Result<(), SpeechError> {
        if !self.started {
            return Err(SpeechError::InvalidState(
                "MockRecognizer not started".into(),
            ));
        }
        self.feed_count += 1;

        // Emit partial result every `partial_delay` feeds
        if self.feed_count % self.config.partial_delay == 0 {
            // Grow the partial by some characters
            let total_chars = self.current_transcript.chars().count();
            self.partial_chars = (self.partial_chars + 3).min(total_chars);
            let partial: String = self
                .current_transcript
                .chars()
                .take(self.partial_chars)
                .collect();

            if let Some(ref cb) = self.callback {
                let is_final = self.partial_chars >= total_chars;
                cb(partial, is_final);
            }
        }
        Ok(())
    }

    fn stop(&mut self) -> Result<(), SpeechError> {
        if !self.started {
            return Err(SpeechError::InvalidState(
                "MockRecognizer not started".into(),
            ));
        }
        self.started = false;

        // Emit final result
        if let Some(ref cb) = self.callback {
            cb(self.current_transcript.clone(), true);
        }
        self.callback = None;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    #[test]
    fn mock_delivers_partial_and_final() {
        let results = std::sync::Arc::new(Mutex::new(Vec::new()));
        let r = results.clone();

        let mut rec = MockRecognizer::new(MockRecognizerConfig {
            transcripts: vec!["Hello world".into()],
            partial_delay: 2,
        });

        rec.start("en-US", Box::new(move |text, is_final| {
            r.lock().unwrap().push((text, is_final));
        }))
        .unwrap();

        // Feed several times to trigger partials
        rec.feed_audio(&[0.0; 256]).unwrap();
        rec.feed_audio(&[0.0; 256]).unwrap(); // partial
        rec.feed_audio(&[0.0; 256]).unwrap();
        rec.feed_audio(&[0.0; 256]).unwrap(); // partial
        rec.stop().unwrap(); // final

        let results = results.lock().unwrap();
        assert!(!results.is_empty(), "Should have at least partial results");
        let last = results.last().unwrap();
        assert!(last.1, "Last result should be final");
    }

    #[test]
    fn mock_errors_if_not_started() {
        let mut rec = MockRecognizer::default();
        assert!(rec.feed_audio(&[0.0; 256]).is_err());
        assert!(rec.stop().is_err());
    }
}
