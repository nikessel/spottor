//! Governed content: anchors, hashing, drift and governed directories (area ANCHOR).
//!
//! A requirement anchors what implements it and what enforces it. Each anchor names a selector
//! (see [`selector`]), whose record in `code.json` holds the git hash of what it selected when
//! reviewed; `check` reports an anchor whose content changed (drift, with the diff where git holds the reviewed content), moved
//! or is gone. The configuration's `[govern]` names the directories whose every file is governed or
//! excluded with a reason; no content file holds a spec id; `which` leads from a file to its items.

pub mod checks;
pub mod content;
pub mod drift;
pub mod govern;
pub mod hash;
pub mod index;
pub mod resolve;
pub mod selector;
pub mod which;

use jiff::civil::Date;

use content::ContentError;
use resolve::ResolveError;

use crate::diag::Registry;
use crate::model::Spec;
use crate::model::id::{ItemId, RequirementId};
use crate::model::kinds::Requirement;
use crate::model::lifecycle::Lifecycle;
use crate::model::point::Act;
use crate::parse::{ParserMap, Session};
use crate::store::{Config, ConfigError, Repo};
use content::Worktree;
use resolve::Resolver;

/// Why an anchor command could not run.
#[derive(Debug, thiserror::Error)]
pub enum AnchorError {
    /// Content could not be read or kept in git.
    #[error(transparent)]
    Content(#[from] ContentError),
    /// A selector selects nothing.
    #[error(transparent)]
    Resolve(#[from] ResolveError),
    /// A selector does not parse.
    #[error(transparent)]
    Selector(#[from] selector::SelectorError),
    /// The list of allowed parsers could not be used.
    #[error(transparent)]
    Trust(#[from] crate::parse::trust::TrustError),
    /// The code cannot enforce as the class named.
    #[error(transparent)]
    Enforcer(#[from] EnforcerRefusal),
}

/// Why code cannot enforce a requirement as the class named.
#[derive(Debug, thiserror::Error)]
pub enum EnforcerRefusal {
    /// A test enforcer that names a part other than a test function.
    #[error(
        "{0} is not a test: a test is a function with an attribute whose last segment is `test`"
    )]
    NotATest(selector::Target),
    /// A lint enforcer whose lint the manifest does not deny.
    #[error(
        "the lint {lint} is set to {level} in {file}; a lint enforcer must be denied or forbidden"
    )]
    LintNotDenied {
        /// The lint.
        lint: crate::parse::cargo::Lint,
        /// The level the manifest gives it.
        level: crate::parse::cargo::LintLevel,
        /// The manifest.
        file: selector::RelPath,
    },
}

/// Register the checks of governed content.
pub fn register(r: &mut Registry) {
    r.register("anchors", checks::anchors);
    r.register("governed-content", govern::check);
}

/// A resolver for a repository, with the parsers its configuration maps.
///
/// # Errors
///
/// Fails with `ConfigError::Section` when `[parsers]` does not read or maps an extension to
/// something other than a parser.
pub fn resolver<'a>(repo: &'a Repo, config: &Config) -> Result<Resolver<'a>, ConfigError> {
    let map = ParserMap::from_config(config)?;
    Ok(Resolver::new(Worktree::new(repo), Session::new(repo, map)))
}

/// Whether the build of a requirement is deferred on `today`, by itself or by its area (the review
/// area judges when a deferral comes back).
pub fn build_deferred(spec: &Spec, id: &RequirementId, today: Date) -> bool {
    crate::review::deferral::deferred(spec, &ItemId::Requirement(id.clone()), Act::Build, today)
        .is_some()
}

/// How far a requirement is built.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Build<'a> {
    /// No implementation anchor: nothing of it is built.
    Planned,
    /// Implementation anchors, and a note of what of the statement they do not do yet.
    Partly(&'a str),
    /// Implementation anchors and no such note: built in full.
    Built,
}

/// How far a requirement is built. A note of what is not built counts only beside an
/// implementation anchor; with none, the requirement is planned.
pub fn build_of(req: &Requirement) -> Build<'_> {
    match (&req.anchors.unbuilt, req.anchors.implementation.is_empty()) {
        (_, true) => Build::Planned,
        (Some(missing), false) => Build::Partly(missing),
        (None, false) => Build::Built,
    }
}

/// Whether a requirement is built in full.
pub fn is_built(req: &Requirement) -> bool {
    build_of(req) == Build::Built
}

/// How many of the active requirements are built, in full or in part.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuiltShare {
    /// Active requirements built in full.
    pub built: usize,
    /// Active requirements built in part.
    pub partly: usize,
    /// Active requirements.
    pub active: usize,
}

impl BuiltShare {
    /// Count a spec.
    pub fn of(spec: &Spec) -> BuiltShare {
        let mut share = BuiltShare {
            built: 0,
            partly: 0,
            active: 0,
        };
        for r in spec.requirements.values() {
            if !matches!(r.core.status, Lifecycle::Active { .. }) {
                continue;
            }
            share.active += 1;
            match build_of(r) {
                Build::Built => share.built += 1,
                Build::Partly(_) => share.partly += 1,
                Build::Planned => {}
            }
        }
        share
    }

    /// Active requirements with nothing built.
    pub fn planned(self) -> usize {
        self.active - self.built - self.partly
    }

    /// `12 of 40 active requirements built (30%), 3 partly built, 25 planned`.
    pub fn summary(self) -> String {
        let pct = (self.built * 100).checked_div(self.active).unwrap_or(0);
        let partly = match self.partly {
            0 => String::new(),
            n => format!(", {n} partly built"),
        };
        format!(
            "{} of {} active requirements built ({pct}%){partly}, {} planned",
            self.built,
            self.active,
            self.planned()
        )
    }
}
