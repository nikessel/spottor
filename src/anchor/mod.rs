//! Governed content: anchors, hashing, drift and governed directories (area ANCHOR).
//!
//! A requirement anchors what implements it and what enforces it. Each anchor holds a selector
//! (see [`selector`]) and the git hash of what it selected when reviewed; `check` reports an
//! anchor whose content changed (drift, with the diff where git holds the reviewed content), moved
//! or is gone. The configuration's `[govern]` names the directories whose every file is governed or
//! excluded with a reason; no content file holds a spec id; `which` leads from a file to its items.

pub mod checks;
pub mod content;
pub mod drift;
pub mod govern;
pub mod hash;
pub mod resolve;
pub mod selector;
pub mod which;

use jiff::civil::Date;

use content::ContentError;
use resolve::ResolveError;

use crate::diag::Registry;
use crate::model::Spec;
use crate::model::id::RequirementId;
use crate::model::kinds::Requirement;
use crate::model::lifecycle::Lifecycle;
use crate::model::point::{Act, Deferral, Event, Point};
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
    /// The anchor is refused, in words.
    #[error("{0}")]
    Refused(String),
}

/// Register the checks of governed content.
pub fn register(r: &mut Registry) {
    r.register("anchors", checks::anchors);
    r.register("governed-content", govern::check);
}

/// A resolver for a repository, with the parsers its configuration maps.
pub fn resolver<'a>(repo: &'a Repo, config: &Config) -> Result<Resolver<'a>, ConfigError> {
    let map = ParserMap::from_config(config)?;
    Ok(Resolver::new(Worktree::new(repo), Session::new(repo, map)))
}

/// Whether a deferral still waits on `today`: a date not reached, a named event not fired with
/// its backstop not passed, or any other event (its firing is the review area's to judge).
pub fn deferral_waits(spec: &Spec, d: &Deferral, today: Date) -> bool {
    match &d.until {
        Point::Date(date) => *date > today,
        Point::Event(Event::Named { name }) => spec
            .file
            .events
            .get(name)
            .is_none_or(|e| e.fired.is_none() && e.backstop > today),
        Point::Event(_) => true,
    }
}

/// Whether the build of a requirement is deferred on `today`, by itself or by its area.
pub fn build_deferred(spec: &Spec, id: &RequirementId, req: &Requirement, today: Date) -> bool {
    let own = req.core.deferrals.iter();
    let area = spec
        .areas
        .get(id.area())
        .map(|a| a.area.deferrals.iter())
        .into_iter()
        .flatten();
    own.chain(area)
        .any(|d| d.act == Act::Build && deferral_waits(spec, d, today))
}

/// Whether a requirement is built: it has an implementation anchor.
pub fn is_built(req: &Requirement) -> bool {
    !req.anchors.implementation.is_empty()
}

/// The share of built requirements among the active ones.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuiltShare {
    /// Active requirements with an implementation anchor.
    pub built: usize,
    /// Active requirements.
    pub active: usize,
}

impl BuiltShare {
    /// Count a spec.
    pub fn of(spec: &Spec) -> BuiltShare {
        let active: Vec<&Requirement> = spec
            .requirements
            .values()
            .filter(|r| matches!(r.core.status, Lifecycle::Active { .. }))
            .collect();
        BuiltShare {
            built: active.iter().filter(|r| is_built(r)).count(),
            active: active.len(),
        }
    }

    /// `12 of 40 active requirements built (30%)`.
    pub fn summary(self) -> String {
        let pct = (self.built * 100).checked_div(self.active).unwrap_or(0);
        format!(
            "{} of {} active requirements built ({pct}%), {} planned",
            self.built,
            self.active,
            self.active - self.built
        )
    }
}
