//! Text an item holds in words, such as a reason: never empty.

use std::fmt;
use std::ops::Deref;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// Text with at least one character that is not white space. On disk, a string; an empty or
/// blank string does not read.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct NonEmptyText(String);

/// Why text does not read: it is empty or only white space.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("the text is empty; it needs at least one word")]
pub struct EmptyText;

impl NonEmptyText {
    /// The text, unless it is empty or only white space.
    ///
    /// # Errors
    ///
    /// Fails when the text is empty or only white space.
    pub fn new(s: impl Into<String>) -> Result<NonEmptyText, EmptyText> {
        let s = s.into();
        if s.trim().is_empty() {
            Err(EmptyText)
        } else {
            Ok(NonEmptyText(s))
        }
    }

    /// The text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for NonEmptyText {
    type Error = EmptyText;
    fn try_from(s: String) -> Result<Self, EmptyText> {
        NonEmptyText::new(s)
    }
}

impl From<NonEmptyText> for String {
    fn from(t: NonEmptyText) -> String {
        t.0
    }
}

impl FromStr for NonEmptyText {
    type Err = EmptyText;
    fn from_str(s: &str) -> Result<Self, EmptyText> {
        NonEmptyText::new(s)
    }
}

impl Deref for NonEmptyText {
    type Target = str;
    fn deref(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for NonEmptyText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Whether `s` is a key: words of lower-case letters and digits, each joined to the next by one
/// of `joins` (`second-user`, `no_files`).
pub(crate) fn is_key(s: &str, joins: &[char]) -> bool {
    s.split(joins).all(|w| {
        !w.is_empty()
            && w.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_or_blank_text_does_not_read() {
        for s in ["\"\"", "\"  \\n\""] {
            assert!(serde_json::from_str::<NonEmptyText>(s).is_err(), "{s} read");
        }
        let t: NonEmptyText = serde_json::from_str("\"It waits.\"").unwrap();
        assert_eq!(t.as_str(), "It waits.");
        assert_eq!(serde_json::to_string(&t).unwrap(), "\"It waits.\"");
    }
}
