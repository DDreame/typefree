//! BCP-47 language tag validation.
//!
//! Validates language tags like `"en-US"`, `"zh-CN"`, `"ja-JP"`, `"ko-KR"`,
//! `"zh-TW"`, etc. The validation is basic but catches common invalid formats.
//!
//! # Accepted format
//! - Primary language: 2–3 lowercase ASCII letters (ISO 639-1/2)
//! - Optional region: hyphen + 2 uppercase ASCII letters or 3 digits (ISO 3166-1
//!   alpha-2 or UN M.49)

/// Validate a BCP-47 language tag.
///
/// Returns `true` if the tag matches the expected pattern.
///
/// # Examples
/// ```
/// use voice_input_core::language::validate_language_tag;
/// assert!(validate_language_tag("en-US"));
/// assert!(validate_language_tag("zh-CN"));
/// assert!(validate_language_tag("ja-JP"));
/// assert!(!validate_language_tag("invalid!!!"));
/// assert!(!validate_language_tag(""));
/// ```
pub fn validate_language_tag(tag: &str) -> bool {
    if tag.is_empty() || tag.len() > 35 {
        return false;
    }

    let parts: Vec<&str> = tag.split('-').collect();
    if parts.is_empty() || parts.len() > 3 {
        return false;
    }

    // Primary language: 2–3 lowercase ASCII letters
    let primary = parts[0];
    if primary.len() < 2 || primary.len() > 3 {
        return false;
    }
    if !primary.chars().all(|c| c.is_ascii_lowercase()) {
        return false;
    }

    // Optional region subtag
    for part in &parts[1..] {
        if part.len() == 2 {
            // ISO 3166-1 alpha-2: two uppercase letters
            if !part.chars().all(|c| c.is_ascii_uppercase()) {
                return false;
            }
        } else if part.len() == 3 {
            // Could be UN M.49 (digits) or ISO 639-2 extension
            if !part.chars().all(|c| c.is_ascii_alphanumeric()) {
                return false;
            }
        } else {
            return false;
        }
    }

    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_tags() {
        assert!(validate_language_tag("en-US"));
        assert!(validate_language_tag("zh-CN"));
        assert!(validate_language_tag("ja-JP"));
        assert!(validate_language_tag("ko-KR"));
        assert!(validate_language_tag("zh-TW"));
        assert!(validate_language_tag("fr-FR"));
        assert!(validate_language_tag("de-DE"));
        assert!(validate_language_tag("en")); // bare language
    }

    #[test]
    fn invalid_tags() {
        assert!(!validate_language_tag(""));
        assert!(!validate_language_tag("invalid!!!"));
        assert!(!validate_language_tag("EN-US")); // primary must be lowercase
        assert!(!validate_language_tag("en-us")); // region must be uppercase
        assert!(!validate_language_tag("123")); // not letters
        assert!(!validate_language_tag("e")); // too short
        assert!(!validate_language_tag("eng-US-extra")); // too many subtags
    }

    #[test]
    fn three_letter_primary() {
        assert!(validate_language_tag("eng-US"));
        assert!(validate_language_tag("zho-CN"));
    }
}
