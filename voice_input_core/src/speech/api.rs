//! API-based speech recognizer using OpenAI-compatible Whisper transcription.
//!
//! Buffers PCM audio samples during recording, encodes them as WAV on `stop()`,
//! then sends the audio file to a configurable OpenAI-compatible transcription
//! API endpoint.
//!
//! Enabled via the `api` feature flag (which also enables the `async` feature).

use super::traits::{SpeechError, SpeechRecognizer};
use std::io::Cursor;

/// Configuration for the API-based speech recognizer.
#[derive(Debug, Clone)]
pub struct ApiRecognizerConfig {
    /// Base URL of the OpenAI-compatible API (e.g. `http://localhost:8000`).
    pub api_base_url: String,
    /// API key for authentication (can be empty for local services).
    pub api_key: String,
    /// Model name to request from the API.
    pub model: String,
    /// Language hint (ISO-639-1, e.g. "zh", "en").
    pub language: String,
    /// Sample rate of incoming PCM audio.
    pub sample_rate: u32,
    /// Request timeout in seconds.
    pub timeout_secs: u64,
}

impl Default for ApiRecognizerConfig {
    fn default() -> Self {
        Self {
            api_base_url: "http://localhost:8000".to_string(),
            api_key: String::new(),
            model: "Systran/faster-whisper-small".to_string(),
            language: "zh".to_string(),
            sample_rate: 16000,
            timeout_secs: 30,
        }
    }
}

/// API-based speech recognizer.
///
/// Accumulates `f32` PCM samples into an internal buffer. On `stop()` the
/// buffer is encoded as a standard mono WAV file and uploaded to the
/// transcription endpoint. Results are delivered through the callback
/// registered in `start()`.
///
/// Because the Whisper API works on complete files, partial results are
/// **not** emitted during `feed_audio()` — only a single final result is
/// produced when `stop()` is called.
pub struct ApiRecognizer {
    config: ApiRecognizerConfig,
    samples: Vec<f32>,
    callback: Option<Box<dyn Fn(String, bool) + Send>>,
    started: bool,
}

impl ApiRecognizer {
    /// Create a new API recognizer with the given configuration.
    pub fn new(config: ApiRecognizerConfig) -> Self {
        Self {
            config,
            samples: Vec::new(),
            callback: None,
            started: false,
        }
    }
}

impl Default for ApiRecognizer {
    fn default() -> Self {
        Self::new(ApiRecognizerConfig::default())
    }
}

impl SpeechRecognizer for ApiRecognizer {
    fn start(
        &mut self,
        language: &str,
        on_result: Box<dyn Fn(String, bool) + Send>,
    ) -> Result<(), SpeechError> {
        self.callback = Some(on_result);
        self.samples.clear();
        self.started = true;
        // Override language if a non-empty BCP-47 tag is provided.
        if !language.is_empty() && language != "auto" {
            // Extract the primary language subtag (e.g. "zh-CN" -> "zh")
            let primary = language.split('-').next().unwrap_or(language);
            self.config.language = primary.to_string();
        }
        Ok(())
    }

    fn feed_audio(&mut self, data: &[f32]) -> Result<(), SpeechError> {
        if !self.started {
            return Err(SpeechError::InvalidState(
                "ApiRecognizer not started".into(),
            ));
        }
        self.samples.extend_from_slice(data);
        Ok(())
    }

    fn stop(&mut self) -> Result<(), SpeechError> {
        if !self.started {
            return Err(SpeechError::InvalidState(
                "ApiRecognizer not started".into(),
            ));
        }
        self.started = false;

        // Encode accumulated samples as WAV in-memory.
        let wav_bytes = encode_pcm_to_wav(&self.samples, self.config.sample_rate)
            .map_err(|e| SpeechError::Io(format!("WAV encoding failed: {}", e)))?;

        log::info!(
            "Sending {} samples ({} bytes WAV) to transcription API...",
            self.samples.len(),
            wav_bytes.len()
        );

        // Run the blocking HTTP call on the current thread (or a spawned one).
        let result = send_transcription_request(&self.config, wav_bytes);

        match result {
            Ok(text) => {
                if let Some(ref cb) = self.callback {
                    cb(text, true);
                }
            }
            Err(e) => {
                log::error!("Transcription API error: {}", e);
                if let Some(ref cb) = self.callback {
                    cb(format!("[API Error: {}]", e), true);
                }
            }
        }

        self.callback = None;
        Ok(())
    }
}

/// Encode a slice of mono `f32` PCM samples into a standard WAV file.
fn encode_pcm_to_wav(samples: &[f32], sample_rate: u32) -> Result<Vec<u8>, hound::Error> {
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate,
        bits_per_sample: 32,
        sample_format: hound::SampleFormat::Float,
    };

    let mut cursor = Cursor::new(Vec::new());
    {
        let mut writer = hound::WavWriter::new(&mut cursor, spec)?;
        for &sample in samples {
            writer.write_sample(sample)?;
        }
        writer.finalize()?;
    }

    Ok(cursor.into_inner())
}

/// Send the WAV audio to the OpenAI-compatible `/v1/audio/transcriptions` endpoint.
fn send_transcription_request(
    config: &ApiRecognizerConfig,
    wav_bytes: Vec<u8>,
) -> Result<String, String> {
    let url = format!(
        "{}/v1/audio/transcriptions",
        config.api_base_url.trim_end_matches('/')
    );

    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(config.timeout_secs))
        .build()
        .map_err(|e| format!("Failed to build HTTP client: {}", e))?;

    // Build multipart form.
    let file_part = reqwest::blocking::multipart::Part::bytes(wav_bytes)
        .file_name("audio.wav")
        .mime_str("audio/wav")
        .map_err(|e| format!("Invalid MIME type: {}", e))?;

    let form = reqwest::blocking::multipart::Form::new()
        .part("file", file_part)
        .text("model", config.model.clone())
        .text("language", config.language.clone())
        .text("response_format", "json");

    let mut request = client.post(&url).multipart(form);
    if !config.api_key.is_empty() {
        request = request.header(
            "Authorization",
            format!("Bearer {}", config.api_key),
        );
    }

    let response = request
        .send()
        .map_err(|e| format!("HTTP request failed: {}", e))?;

    let status = response.status();
    let body_text = response
        .text()
        .map_err(|e| format!("Failed to read response body: {}", e))?;

    if !status.is_success() {
        return Err(format!("API returned {}: {}", status, body_text));
    }

    // Parse JSON: {"text": "transcribed text"}
    let json: serde_json::Value =
        serde_json::from_str(&body_text).map_err(|e| format!("JSON parse error: {}", e))?;

    let text = json["text"]
        .as_str()
        .ok_or_else(|| format!("Missing 'text' field in response: {}", body_text))?;

    Ok(text.trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    #[test]
    fn api_recorder_start_stop_lifecycle() {
        let mut rec = ApiRecognizer::default();
        let results = Arc::new(Mutex::new(Vec::new()));
        let r = results.clone();

        rec.start("en-US", Box::new(move |text, is_final| {
            r.lock().unwrap().push((text, is_final));
        }))
        .unwrap();

        // Feed some dummy samples
        rec.feed_audio(&[0.0_f32; 256]).unwrap();
        rec.feed_audio(&[0.0_f32; 256]).unwrap();

        // stop() will attempt an HTTP call — in tests this will fail,
        // but the error should be delivered through the callback.
        let _ = rec.stop();

        let results = results.lock().unwrap();
        assert!(!results.is_empty(), "Should have delivered a result (even on error)");
        let last = results.last().unwrap();
        assert!(last.1, "Result should be marked final");
    }

    #[test]
    fn api_recorder_errors_when_not_started() {
        let mut rec = ApiRecognizer::default();
        assert!(rec.feed_audio(&[0.0_f32; 256]).is_err());
        assert!(rec.stop().is_err());
    }

    #[test]
    fn wav_encoding_roundtrip() {
        let samples: Vec<f32> = (0..1000)
            .map(|i| {
                let t = i as f32 / 16000.0;
                (2.0 * std::f32::consts::PI * 440.0 * t).sin() * 0.5
            })
            .collect();

        let wav = encode_pcm_to_wav(&samples, 16000).unwrap();
        assert!(!wav.is_empty());
        // A valid WAV starts with "RIFF"
        assert_eq!(&wav[0..4], b"RIFF");
    }
}
