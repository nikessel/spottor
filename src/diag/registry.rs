//! The check registry: each area registers passes that read a spec and return diagnostics.

use std::path::Path;

use jiff::civil::Date;

use super::{Diagnostic, Floor, Subject};
use crate::model::Spec;
use crate::store::{Config, Repo};

/// What a check pass may read besides the spec.
#[derive(Debug, Clone, Copy)]
pub struct Ctx<'a> {
    /// Today's date (the only outside input).
    pub today: Date,
    /// The spec's directory, relative to the repository root (for paths in diagnostics).
    pub spec_dir: &'a Path,
    /// The configuration in force for the spec.
    pub config: &'a Config,
    /// The repository the spec lives in (content is read from its working tree).
    pub repo: &'a Repo,
}

/// Whether the item a diagnostic is about allows its code, with a reason. A code that always stays
/// an error is never allowed.
fn allowed(spec: &Spec, d: &Diagnostic) -> bool {
    if d.code.floor() == Floor::Fixed {
        return false;
    }
    match &d.subject {
        Subject::Item(id) => spec
            .item(id)
            .is_some_and(|i| i.core().allow.reason(d.code).is_some()),
        _ => false,
    }
}

/// One named check pass.
#[derive(Debug, Clone, Copy)]
pub struct CheckPass {
    /// A short name, for tracing which pass reported what.
    pub name: &'static str,
    /// The pass.
    pub run: fn(&Spec, &Ctx<'_>) -> Vec<Diagnostic>,
}

/// The passes `check` and every write run.
#[derive(Debug, Clone, Default)]
pub struct Registry {
    passes: Vec<CheckPass>,
}

impl Registry {
    /// An empty registry.
    pub fn new() -> Registry {
        Registry::default()
    }

    /// Every pass spottor ships: each area adds its own `register` call here.
    pub fn standard() -> Registry {
        let mut r = Registry::new();
        crate::model::checks::register(&mut r);
        crate::lang::register(&mut r);
        crate::review::register(&mut r);
        crate::anchor::register(&mut r);
        crate::auto::register(&mut r);
        crate::rel::register(&mut r);
        r
    }

    /// Add a pass.
    pub fn register(&mut self, name: &'static str, run: fn(&Spec, &Ctx<'_>) -> Vec<Diagnostic>) {
        self.passes.push(CheckPass { name, run });
    }

    /// Run every pass. A diagnostic about an item that allows its code on itself is dropped, and
    /// so are the warnings about an act that is deferred.
    pub fn run(&self, spec: &Spec, ctx: &Ctx<'_>) -> Vec<Diagnostic> {
        self.passes
            .iter()
            .flat_map(|p| (p.run)(spec, ctx))
            .filter(|d| !allowed(spec, d))
            .filter(|d| !crate::review::held_back(spec, ctx, d))
            .collect()
    }

    /// The registered passes.
    pub fn passes(&self) -> &[CheckPass] {
        &self.passes
    }
}
