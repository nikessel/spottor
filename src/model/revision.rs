//! Revisions: a short blake3 hash over the meaning-bearing fields of an item.

use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Twelve lower-case hex digits of a blake3 hash.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Revision(String);

/// Why a text is not a revision.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` is not a revision: twelve lower-case hex digits")]
pub struct RevisionError(String);

impl Revision {
    /// Length in hex digits.
    pub const LEN: usize = 12;

    /// Hash the canonical JSON of a meaning value.
    pub fn of(meaning: &serde_json::Value) -> Revision {
        // The compact text of a `Value`: its maps are sorted, so the text is stable.
        Revision::of_bytes(meaning.to_string().as_bytes())
    }

    /// Hash raw bytes (a report's markdown, say).
    pub fn of_bytes(bytes: &[u8]) -> Revision {
        let hex = blake3::hash(bytes).to_hex();
        Revision(hex.as_str()[..Revision::LEN].to_owned())
    }

    /// Parse twelve hex digits.
    ///
    /// # Errors
    ///
    /// Fails when the text is not twelve lower-case hex digits.
    pub fn parse(s: &str) -> Result<Revision, RevisionError> {
        if s.len() == Revision::LEN
            && s.bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            Ok(Revision(s.to_owned()))
        } else {
            Err(RevisionError(s.to_owned()))
        }
    }
}

impl fmt::Display for Revision {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Serialize for Revision {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for Revision {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        Revision::parse(&s).map_err(serde::de::Error::custom)
    }
}
