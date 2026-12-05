//! The controlled language: dictionary, vocabulary, statement shapes and lint (area LANG).
//!
//! A word of a statement is a term of the spec's dictionary or of its own area's, a built-in word
//! or term, or a plain word of the repository's vocabulary. Requirements and needs follow the
//! pattern of a requirement with a declared subject; each item records the revision of each term
//! it uses, so that a new definition makes it due for review.

pub mod builtin;
pub mod check;
pub mod ears;
pub mod lexicon;
pub mod terms;
pub mod text;
pub mod token;
pub mod vocab;

pub use check::{check, check_with, item_texts};
pub use lexicon::{Home, Lexicon, Lexicons, Scope, TermRef, resolve, scope_of};
pub use terms::{StaleTerm, record_terms, stale_terms, term_revision, used_terms};
pub use text::{Analysis, Finding, Limits, TextKind, analyse};

use crate::diag::Registry;

/// Register the language checks.
pub fn register(r: &mut Registry) {
    r.register("lang", check::check);
}
