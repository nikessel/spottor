//! Early exits that answer, negated checks, other collections, and branches that do not refuse.
use std::collections::HashMap;

#[derive(Debug)]
pub struct Empty;

pub fn total(values: &[u32]) -> Result<u32, Empty> {
    if values.is_empty() {
        return Ok(0);
    }
    Ok(values.iter().sum())
}

pub fn maybe_first(values: &[u32]) -> Option<u32> {
    if values.is_empty() {
        return Some(0);
    }
    values.first().copied()
}

pub fn negated(text: &str) -> Option<&str> {
    if !text.is_empty() {
        return None;
    }
    Some(text)
}

pub fn map(entries: &HashMap<u8, u8>) -> Option<u8> {
    if entries.is_empty() {
        return None;
    }
    entries.values().next().copied()
}

pub fn logs(text: &str, log: &mut Vec<String>) {
    if text.is_empty() {
        log.push("empty".to_owned());
    }
}

pub fn label(text: &str) -> &str {
    if text.is_empty() { "(none)" } else { text }
}

// `None` and `Err` as values, not returned.
pub fn as_values(text: &str) -> (Option<u8>, Result<u8, Empty>) {
    if text.is_empty() {
        let skipped: Option<u8> = None;
        let failed: Result<u8, Empty> = Err(Empty);
        return (skipped, failed);
    }
    (Some(1), Ok(1))
}
