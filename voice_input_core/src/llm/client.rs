//! Asynchronous LLM refinement client.
//!
//! Sends transcribed text to an OpenAI-compatible API (`/v1/chat/completions`)
//! for conservative proofreading of speech recognition output.
//!
//! # Timeout & Error Handling
//! - Request timeout: 5 seconds (configurable)
//! - On timeout or HTTP error: returns the original text unchanged and emits
//!   a warning via the event bus.
//!
//! # Async
//! This module requires the `async` feature flag, which pulls in `reqwest`
//! and `tokio`.

use crate::error::VoiceError;
use super::config::LlmConfig;

/// Error type for LLM operations.
pub type LlmError = VoiceError;

/// The fixed system prompt for the LLM proofreader.
#[cfg_attr(not(feature = "async"), allow(dead_code))]
const SYSTEM_PROMPT: &str = "\
You are a strict proofreader for speech recognition output. Your ONLY task is to \
fix obvious homophone or mistranscription errors, especially in mixed Chinese-English \
contexts. For example: 配森 → Python, 杰森 → JSON, 破特 → port. Never rewrite, \
rephrase, or polish any correct content. If the input appears already correct, return \
it exactly as received. Output only the corrected text, with no extra commentary.";

/// Send transcribed text to the LLM for refinement.
///
/// Returns the refined text on success, or the original text unchanged on
/// error (with a warning emitted via the `on_warning` callback).
///
/// # Arguments
/// * `transcript` — The raw transcribed text to refine.
/// * `config` — LLM client configuration.
/// * `on_warning` — Callback for warning events (e.g., timeout).
///
/// Requires the `async` feature flag.
#[cfg(feature = "async")]
pub async fn refine(
    transcript: &str,
    config: &LlmConfig,
    on_warning: Option<&dyn Fn(&str)>,
) -> Result<String, LlmError> {
    if !config.enabled || config.api_key.is_empty() {
        return Ok(transcript.to_string());
    }

    let url = format!("{}/v1/chat/completions", config.api_base_url.trim_end_matches('/'));

    let body = serde_json::json!({
        "model": config.model,
        "messages": [
            {"role": "system", "content": SYSTEM_PROMPT},
            {"role": "user", "content": transcript}
        ],
        "temperature": 0.0,
        "max_tokens": 2048
    });

    let client = reqwest::Client::new();
    let request = client
        .post(&url)
        .header("Authorization", format!("Bearer {}", config.api_key))
        .header("Content-Type", "application/json")
        .json(&body)
        .timeout(std::time::Duration::from_secs(config.timeout_secs));

    match request.send().await {
        Ok(response) => {
            if !response.status().is_success() {
                let status = response.status();
                let body_text = response.text().await.unwrap_or_default();
                if let Some(warn) = on_warning {
                    warn(&format!(
                        "LLM API returned {}: {} — returning original text",
                        status, body_text
                    ));
                }
                return Ok(transcript.to_string());
            }

            let json: serde_json::Value = response.json().await.map_err(|e| {
                if let Some(warn) = on_warning {
                    warn(&format!("Failed to parse LLM response: {}", e));
                }
                LlmError::Llm(e.to_string())
            })?;

            let content = json["choices"][0]["message"]["content"]
                .as_str()
                .unwrap_or(transcript)
                .trim()
                .to_string();

            Ok(content)
        }
        Err(e) => {
            if let Some(warn) = on_warning {
                warn(&format!("LLM request failed: {} — returning original text", e));
            }
            Ok(transcript.to_string())
        }
    }
}

/// Test the LLM API connection by sending a simple "Hello world" message.
///
/// Returns `Ok(())` if the API responds successfully, or an error.
///
/// Requires the `async` feature flag.
#[cfg(feature = "async")]
pub async fn test_connection(config: &LlmConfig) -> Result<(), LlmError> {
    let url = format!("{}/v1/chat/completions", config.api_base_url.trim_end_matches('/'));

    let body = serde_json::json!({
        "model": config.model,
        "messages": [
            {"role": "user", "content": "Hello world"}
        ],
        "temperature": 0.0,
        "max_tokens": 16
    });

    let client = reqwest::Client::new();
    let response = client
        .post(&url)
        .header("Authorization", format!("Bearer {}", config.api_key))
        .header("Content-Type", "application/json")
        .json(&body)
        .timeout(std::time::Duration::from_secs(config.timeout_secs))
        .send()
        .await
        .map_err(|e| LlmError::Llm(format!("Connection test failed: {}", e)))?;

    if response.status().is_success() {
        Ok(())
    } else {
        let status = response.status();
        let body_text = response.text().await.unwrap_or_default();
        Err(LlmError::Llm(format!(
            "Connection test returned {}: {}",
            status, body_text
        )))
    }
}

/// Synchronous stub for environments without async.
///
/// Always returns the original transcript unchanged with a warning.
#[cfg(not(feature = "async"))]
pub fn refine(
    transcript: &str,
    _config: &LlmConfig,
    on_warning: Option<&dyn Fn(&str)>,
) -> Result<String, LlmError> {
    if let Some(warn) = on_warning {
        warn("LLM refinement requires the 'async' feature flag");
    }
    Ok(transcript.to_string())
}

/// Synchronous stub for environments without async.
#[cfg(not(feature = "async"))]
pub fn test_connection(_config: &LlmConfig) -> Result<(), LlmError> {
    Err(LlmError::Llm(
        "LLM connection test requires the 'async' feature flag".into(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(not(feature = "async"))]
    #[test]
    fn refine_disabled_returns_original() {
        let config = LlmConfig {
            enabled: false,
            ..Default::default()
        };
        let result = refine("test string", &config, None).unwrap();
        assert_eq!(result, "test string");
    }

    #[cfg(not(feature = "async"))]
    #[test]
    fn refine_no_api_key_returns_original() {
        let config = LlmConfig {
            enabled: true,
            api_key: String::new(),
            ..Default::default()
        };
        let result = refine("test string", &config, None).unwrap();
        assert_eq!(result, "test string");
    }

    #[cfg(feature = "async")]
    #[tokio::test]
    async fn refine_disabled_returns_original() {
        let config = LlmConfig {
            enabled: false,
            ..Default::default()
        };
        let result = refine("test string", &config, None).await.unwrap();
        assert_eq!(result, "test string");
    }

    #[cfg(feature = "async")]
    #[tokio::test]
    async fn refine_no_api_key_returns_original() {
        let config = LlmConfig {
            enabled: true,
            api_key: String::new(),
            ..Default::default()
        };
        let result = refine("test string", &config, None).await.unwrap();
        assert_eq!(result, "test string");
    }
}
