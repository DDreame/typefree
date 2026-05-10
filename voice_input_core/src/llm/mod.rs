//! LLM refinement client for post-processing speech recognition output.
//!
//! Provides a conservative, asynchronous client that sends transcribed text
//! to an OpenAI-compatible API for homophone/mistranscription correction.

pub mod client;
pub mod config;

pub use client::{refine, test_connection, LlmError};
pub use config::LlmConfig;
