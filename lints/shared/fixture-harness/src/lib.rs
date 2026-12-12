//! The `// FIRE` fixture harness for `dev_lints` and the repos' own lint libraries.
//!
//! A lint library keeps its fixtures in `ui/<lint>/*.rs`. Each line that must get a diagnostic ends
//! in `// FIRE`; every other line must get none. Every lint has at least one fixture that fires and
//! one clean twin with no marker, which holds the legitimate shapes the lint must leave alone.
//! [`run_ui_dir`] runs every fixture through the dylint driver with the library under test loaded
//! (`dylint-driver rustc <fixture> … -A warnings -D unknown_lints -D <lint>`) and compares the
//! lines of the driver's diagnostics with the markers.
//!
//! A fixture that needs another crate names it in a header line, `//@ aux: <crate>`; the harness
//! compiles `ui/auxiliary/<crate>.rs` as an rlib and passes it with `--extern` (not `ui/aux/`: `aux`
//! is a reserved file name on Windows, where git cannot check it out). Aux crates stand in for the
//! real ones (`syn`, `quote`, `serde`) with just the paths the lints match. Aux crates are built in
//! header order, each linked against the ones before it; an aux source with a
//! `//@ proc-macro` line is built as a proc-macro crate (the mock of an attribute macro such as
//! `#[rstest]`).
//!
//! A fixture that needs extra rustc flags names them in `//@ rustc-flags: <flags>`, e.g.
//! `--test`, so `#[test]` functions and `#[cfg(test)]` modules survive expansion for a late lint.
//!
//! A lint that reads configuration gets it as dylint's `DYLINT_TOML`: `<fixture stem>.toml` beside
//! the fixture, else `ui/<lint>/dylint.toml`, else none, so the lint's defaults apply.
//!
//! The library and toolchain come from the environment that `scripts/test.sh` sets
//! ([`Stack::from_env`]).

mod check;
mod run;
mod stack;
mod ui;

pub use check::{FIRE_MARKER, FixtureFailure, Problem};
pub use run::FixtureRun;
pub use stack::{LIBRARY_VAR, Stack, TOOLCHAIN_VAR};
pub use ui::{lint_dirs, run_ui_dir};
