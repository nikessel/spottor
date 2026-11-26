//! Review: what brings an item back (changed citations, fallen grades, review points, deferrals
//! that come back, fired events and backstops), deferral of acts, weak grounds, and the changes
//! the `review`, `defer` and `fire` commands make.
//!
//! Other areas ask whether an act is deferred with [`deferral::deferred`], or tag a diagnostic
//! with its act ([`crate::diag::Diagnostic::about`]): the registry then holds it back while that
//! act of its subject is deferred.

pub mod change;
pub mod checks;
pub mod config;
pub mod context;
pub mod deferral;
pub mod due;
pub mod points;
pub mod text;
pub mod weak;

pub use checks::register;
pub use deferral::held_back;
