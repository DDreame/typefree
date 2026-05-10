//! LLM refinement client configuration.

/// Configuration for the LLM refinement client.
///
/// # Example
/// ```
/// use voice_input_core::llm::LlmConfig;
///
/// let config = LlmConfig {
///     api_key: "sk-...".into(),
///     enabled: true,
///     ..Default::default()
/// };
/// ```
#[derive(Debug, Clone)]
pub struct LlmConfig {
    /// Base URL for the OpenAI-compatible API.
    pub api_base_url: String,
    /// API key for authentication.
    pub api_key: String,
    /// Model name to use.
    pub model: String,
    /// Whether LLM refinement is enabled.
    pub enabled: bool,
    /// Request timeout in seconds (default: 5).
    pub timeout_secs: u64,
}

impl Default for LlmConfig {
    fn default() -> Self {
        Self {
            api_base_url: "https://api.openai.com".to_string(),
            api_key: String::new(),
            model: "gpt-3.5-turbo".to_string(),
            enabled: false,
            timeout_secs: 5,
        }
    }
}
