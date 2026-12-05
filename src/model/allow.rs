//! Justified warnings: an item may allow a diagnostic code on itself, giving the reason.

use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::diag::{Code, Floor};
use crate::model::text::NonEmptyText;

/// The codes an item allows on itself, each with the reason (a sentence, or `@key` naming a
/// shared reason of the spec). A code that does not exist, a code that always stays an error, or an
/// empty reason, does not read.
///
/// On disk, a map from code id (`L005`) to reason; a code's name is read too, and written as its id.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Allows(BTreeMap<Code, NonEmptyText>);

impl Allows {
    /// No code allowed.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The reason the item gives for `code`, if it allows it.
    pub fn reason(&self, code: Code) -> Option<&str> {
        self.0.get(&code).map(NonEmptyText::as_str)
    }

    /// Allow `code` with `reason`; a code that always stays an error is refused.
    ///
    /// # Errors
    ///
    /// Fails with `AllowError::Fixed` when the code always stays an error.
    pub fn insert(&mut self, code: Code, reason: NonEmptyText) -> Result<(), AllowError> {
        if code.floor() == Floor::Fixed {
            return Err(AllowError::Fixed(code.id()));
        }
        self.0.insert(code, reason);
        Ok(())
    }

    /// Every allowed code with its reason.
    pub fn iter(&self) -> impl Iterator<Item = (Code, &str)> {
        self.0.iter().map(|(c, r)| (*c, r.as_str()))
    }
}

/// Why an allow entry does not read.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum AllowError {
    /// No such code.
    #[error(
        "`{key}` is no diagnostic code; an allow names a code by its id or name{hint}",
        hint = crate::diag::did_you_mean(*.nearest)
    )]
    UnknownCode {
        /// The key.
        key: String,
        /// The code id or name nearest it, if one is near.
        nearest: Option<&'static str>,
    },
    /// An allow of a code that always stays an error.
    #[error(
        "{0} always stays an error and cannot be allowed: it means the spec does not read right"
    )]
    Fixed(&'static str),
    /// An allow with no reason.
    #[error("the allow of {0} gives no reason; an allow says why the warning does not apply")]
    NoReason(&'static str),
}

impl Serialize for Allows {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        // Sorted by id, as every map keyed by name is on disk.
        let by_id: BTreeMap<&str, &NonEmptyText> =
            self.0.iter().map(|(c, r)| (c.id(), r)).collect();
        s.collect_map(by_id)
    }
}

impl<'de> Deserialize<'de> for Allows {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let raw = BTreeMap::<String, String>::deserialize(d)?;
        let mut out = Allows::default();
        for (key, reason) in raw {
            let code = Code::find(&key).ok_or_else(|| {
                serde::de::Error::custom(AllowError::UnknownCode {
                    nearest: Code::nearest(&key, false),
                    key: key.clone(),
                })
            })?;
            let reason = NonEmptyText::new(reason)
                .map_err(|_| serde::de::Error::custom(AllowError::NoReason(code.id())))?;
            out.insert(code, reason).map_err(serde::de::Error::custom)?;
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_allow_reads_by_id_or_name_and_writes_by_id() {
        let a: Allows =
            serde_json::from_str(r#"{"need-without-group": "@one-user", "M013": "Only one way."}"#)
                .unwrap();
        assert_eq!(a.reason(Code::NeedWithoutGroup), Some("@one-user"));
        let text = serde_json::to_string(&a).unwrap();
        assert_eq!(text, r#"{"M009":"@one-user","M013":"Only one way."}"#);
    }

    #[test]
    fn an_unknown_code_or_an_empty_reason_does_not_read() {
        assert!(serde_json::from_str::<Allows>(r#"{"X999": "Why."}"#).is_err());
        assert!(serde_json::from_str::<Allows>(r#"{"M009": " "}"#).is_err());
    }

    #[test]
    fn a_code_that_always_stays_an_error_is_not_allowed() {
        assert!(serde_json::from_str::<Allows>(r#"{"M001": "It is fine."}"#).is_err());
        let mut a = Allows::default();
        assert_eq!(
            a.insert(Code::IdHeldTwice, NonEmptyText::new("It is fine.").unwrap()),
            Err(AllowError::Fixed("M002"))
        );
    }
}
