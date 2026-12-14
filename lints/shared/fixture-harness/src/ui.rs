//! The ui runner: every `ui/<lint>/*.rs` of a lint library, each run with the lint its directory
//! names.
use crate::check::{FIRE_MARKER, FixtureFailure};
use crate::run::FixtureRun;
use crate::stack::Stack;
use std::path::{Path, PathBuf};

/// The directory of shared aux crates, skipped as a lint.
const AUX_DIR: &str = "auxiliary";

/// The lint directories under `ui`, sorted: every subdirectory but `auxiliary`.
///
/// # Panics
/// If `ui` cannot be read.
#[must_use]
pub fn lint_dirs(ui: &Path) -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = read_dir(ui)
        .into_iter()
        .filter(|path| path.is_dir() && path.file_name().is_some_and(|name| name != AUX_DIR))
        .collect();
    dirs.sort();
    dirs
}

/// Run every fixture under `ui` through the stack the environment names ([`Stack::from_env`]),
/// denying the lint its directory names, and fail on any fixture whose diagnostics disagree with
/// its `// FIRE` lines, or any lint without both a firing fixture and a clean twin.
///
/// # Panics
/// If `ui` cannot be read or holds no lint directory, a name is not UTF-8, the stack cannot be
/// found, or any check fails; the message lists every failure.
pub fn run_ui_dir(ui: &Path) {
    let lints = lint_dirs(ui);
    assert!(
        !lints.is_empty(),
        "{} holds no `<lint>/` directory, so nothing would be tested",
        ui.display()
    );
    let stack = Stack::from_env();
    let names: Vec<&str> = lints.iter().map(|dir| file_name(dir)).collect();
    let mut report = Vec::new();
    let mut count = 0;
    for dir in &lints {
        let lint = file_name(dir);
        let fixtures = fixtures(dir);
        count += fixtures.len();
        let marked = fixtures
            .iter()
            .filter(|fixture| read(fixture).contains(FIRE_MARKER))
            .count();
        if marked == 0 {
            report.push(format!(
                "{}: no fixture marks a `{FIRE_MARKER}`",
                dir.display()
            ));
        }
        if marked == fixtures.len() {
            report.push(format!(
                "{}: no clean twin (a fixture with no marker)",
                dir.display()
            ));
        }
        let run = FixtureRun::new(&stack, lint).allowing(names.iter().copied());
        report.extend(
            fixtures
                .iter()
                .filter_map(|fixture| run.run(fixture).err())
                .map(|failure: FixtureFailure| failure.to_string()),
        );
    }
    assert!(
        report.is_empty(),
        "{} problems across {} lints and {count} fixtures in {}:\n{}",
        report.len(),
        lints.len(),
        ui.display(),
        report.join("\n")
    );
}

/// The `.rs` files directly in `dir`, sorted so failures are reported in a stable order.
fn fixtures(dir: &Path) -> Vec<PathBuf> {
    let mut fixtures: Vec<PathBuf> = read_dir(dir)
        .into_iter()
        .filter(|path| path.is_file() && path.extension().is_some_and(|ext| ext == "rs"))
        .collect();
    fixtures.sort();
    fixtures
}

fn read_dir(dir: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(dir)
        .unwrap_or_else(|err| panic!("read {}: {err}", dir.display()))
        .map(|entry| {
            entry
                .unwrap_or_else(|err| panic!("read an entry of {}: {err}", dir.display()))
                .path()
        })
        .collect()
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|err| panic!("read {}: {err}", path.display()))
}

fn file_name(path: &Path) -> &str {
    path.file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_else(|| panic!("{} has no UTF-8 name", path.display()))
}
