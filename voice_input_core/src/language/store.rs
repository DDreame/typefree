//! Language persistence abstraction.
//!
//! The [`LanguageStore`] trait provides get/set operations for the current
//! language preference. Implementations include:
//! - [`MemoryStore`] for headless / testing scenarios
//! - Platform stores (UserDefaults, Registry, SharedPreferences) in companion
//!   crates

use crate::error::VoiceError;

/// Error type for language store operations.
pub type LanguageError = VoiceError;

/// Trait for persisting the user's language preference.
///
/// Platform implementations should use the OS-native persistence mechanism:
/// - Apple: `UserDefaults`
/// - Windows: Registry
/// - Android: `SharedPreferences`
pub trait LanguageStore: Send + Sync {
    /// Get the currently stored language tag (e.g., `"en-US"`).
    fn get(&self) -> String;

    /// Store a new language tag.
    fn set(&self, tag: &str) -> Result<(), LanguageError>;
}

/// In-memory language store backed by `std::sync::RwLock<String>`.
///
/// Suitable for headless usage and testing.
///
/// # Example
/// ```
/// use voice_input_core::language::{LanguageStore, MemoryStore};
///
/// let store = MemoryStore::new("en-US");
/// assert_eq!(store.get(), "en-US");
/// store.set("zh-CN").unwrap();
/// assert_eq!(store.get(), "zh-CN");
/// ```
pub struct MemoryStore {
    inner: std::sync::RwLock<String>,
}

impl MemoryStore {
    /// Create a new `MemoryStore` with an initial language tag.
    pub fn new(initial: &str) -> Self {
        Self {
            inner: std::sync::RwLock::new(initial.to_string()),
        }
    }
}

impl LanguageStore for MemoryStore {
    fn get(&self) -> String {
        self.inner.read().unwrap().clone()
    }

    fn set(&self, tag: &str) -> Result<(), LanguageError> {
        let mut val = self.inner.write().unwrap();
        *val = tag.to_string();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_store_get_set() {
        let store = MemoryStore::new("en-US");
        assert_eq!(store.get(), "en-US");
        store.set("ja-JP").unwrap();
        assert_eq!(store.get(), "ja-JP");
    }
}
