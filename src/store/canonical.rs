//! The canonical form of a JSON spec file: fields in type order, two-space indent, final newline.

use serde::Serialize;

/// Why a value cannot be written.
#[derive(Debug, thiserror::Error)]
#[error("cannot write JSON: {0}")]
pub struct CanonicalError(#[from] serde_json::Error);

/// The canonical text of a value.
///
/// # Errors
///
/// Fails when serde cannot serialize the value (a map with keys that are not strings, say).
pub fn to_canonical<T: Serialize>(value: &T) -> Result<String, CanonicalError> {
    let mut text = serde_json::to_string_pretty(value)?;
    text.push('\n');
    Ok(text)
}
