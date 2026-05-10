//! Language management.
//!
//! Provides BCP-47 language tag validation and a [`LanguageStore`] trait
//! for persisting the user's language preference across sessions.

pub mod bcp47;
pub mod store;

pub use bcp47::validate_language_tag;
pub use store::{LanguageError, LanguageStore, MemoryStore};
