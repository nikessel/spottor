//! Views: the markdown pages rendered from a spec and committed beside it (area VIEW), and
//! `show`, one item in a terminal or as JSON.
//!
//! The views live in `<spec>/views/`. They are a pure function of the spec: the same spec gives
//! the same bytes, and nothing in them depends on today's date, so committed views stay in step
//! until the spec changes. Once the directory exists, every write through the transaction
//! rewrites the views it changes, and `check` reports a view that is out of step.

pub mod pages;
pub mod show;
mod step;
pub mod text;

pub use step::{ViewChange, ViewError, changes, committed, in_step, sync};

use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::model::Spec;

/// The directory of the views, in the spec directory.
pub const VIEWS_DIR: &str = "views";

/// Every view of a spec, as bytes, by path relative to the spec directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Views {
    files: BTreeMap<PathBuf, Vec<u8>>,
}

impl Views {
    /// Render every view of the spec.
    pub fn of(spec: &Spec) -> Views {
        let files = pages::render_all(spec)
            .into_iter()
            .map(|(rel, text)| (PathBuf::from(VIEWS_DIR).join(rel), text.into_bytes()))
            .collect();
        Views { files }
    }

    /// The files, by path relative to the spec directory.
    pub fn files(&self) -> &BTreeMap<PathBuf, Vec<u8>> {
        &self.files
    }
}
