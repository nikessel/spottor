//! Views: the markdown pages rendered from a spec on request (area VIEW), and `show`, one item
//! in a terminal or as JSON.
//!
//! `render` writes the views into `<spec>/views/`, with a `.gitignore` that keeps them out of git:
//! they are generated, so they are not committed. They are a pure function of the spec: the same
//! spec gives the same bytes, and nothing in them depends on today's date.

mod disk;
pub mod pages;
pub mod show;
pub mod text;

pub use disk::{ViewChange, ViewError, changes, written};

use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::model::Spec;

/// The directory of the views, in the spec directory.
pub const VIEWS_DIR: &str = "views";

/// The ignore file `render` writes in the views directory, relative to the spec directory.
pub const IGNORE_FILE: &str = "views/.gitignore";

/// What the ignore file holds: git ignores every file of the directory, itself included.
pub const IGNORE_TEXT: &str =
    "# Written by `spottor render`. The views are generated, so git ignores them.\n*\n";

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
