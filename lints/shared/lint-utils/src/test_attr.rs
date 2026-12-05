//! Test functions as written, for pre-expansion lints.
//!
//! A non-test build drops `#[test]` functions during expansion, and `#[rstest]`, `#[test_case]`
//! and `#[tokio::test]` rewrite theirs, so a lint about test bodies reads the attributes before
//! expansion: a test is a function carrying an attribute whose last path segment is one of
//! [`TEST_ATTRS`] (`#[test]`, `#[tokio::test]`, `#[rstest]`, `#[test_case(..)]`, ...).
use rustc_ast::{Attribute, Fn, Item, ItemKind};

/// The last path segments of the attributes that make a function a test.
pub const TEST_ATTRS: &[&str] = &["test", "rstest", "test_case"];

/// Returns `true` when `attr`'s path ends in one of [`TEST_ATTRS`].
pub fn is_test_attr(attr: &Attribute) -> bool {
    attr.path()
        .last()
        .is_some_and(|last| TEST_ATTRS.contains(&last.as_str()))
}

/// The function `item` declares, when it is a test.
pub fn test_fn(item: &Item) -> Option<&Fn> {
    match &item.kind {
        ItemKind::Fn(func) if item.attrs.iter().any(is_test_attr) => Some(func),
        _ => None,
    }
}
