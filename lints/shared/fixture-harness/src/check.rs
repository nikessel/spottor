//! Marker matching: the driver's rendered diagnostics against a fixture's `// FIRE` lines.
//!
//! The driver output is rustc's human format (what the spike recorded, and what a person reading a
//! failure wants to see). Each diagnostic starts with an unindented `error…:`/`warning…:` header;
//! its primary location is the first ` --> <path>:<line>:<col>` line after it. Matching is per file
//! (the fixture's file name) by line number, as a set: a marked line needs at least one diagnostic,
//! an unmarked line must get none.
use std::collections::BTreeSet;
use std::fmt;
use std::path::{Path, PathBuf};
use std::process::Output;

/// The marker ending a line that must get a diagnostic.
pub const FIRE_MARKER: &str = "// FIRE";

/// One way a fixture run disagrees with its fixture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    /// The driver failed without printing any diagnostic (a loader failure, a signal), or was
    /// killed. `status` is `None` for a signal.
    DriverFailed { status: Option<i32>, output: String },
    /// rustc reported an unknown lint: a misspelt `-D <lint>` or a misspelt name in the fixture.
    UnknownLint { header: String },
    /// A compile error (an `E####` code): the fixture does not compile, so its fires mean nothing.
    CompileError { header: String },
    /// A diagnostic with no location, other than rustc's closing summary.
    Unlocated { header: String },
    /// A diagnostic located in another file than the fixture.
    OutsideFixture { header: String, location: String },
    /// A `// FIRE` line that got no diagnostic.
    MissingFire { line: usize },
    /// A line without `// FIRE` that got a diagnostic.
    UnmarkedFire { line: usize },
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DriverFailed {
                status: Some(code),
                output,
            } => write!(
                f,
                "the driver exited {code} without a diagnostic; its output:\n{output}"
            ),
            Self::DriverFailed {
                status: None,
                output,
            } => write!(
                f,
                "the driver was killed by a signal; its output:\n{output}"
            ),
            Self::UnknownLint { header } => write!(f, "unknown lint: {header}"),
            Self::CompileError { header } => write!(f, "the fixture does not compile: {header}"),
            Self::Unlocated { header } => write!(f, "a diagnostic with no location: {header}"),
            Self::OutsideFixture { header, location } => {
                write!(
                    f,
                    "a diagnostic outside the fixture, at {location}: {header}"
                )
            }
            Self::MissingFire { line } => {
                write!(
                    f,
                    "line {line}: marked `{FIRE_MARKER}` but got no diagnostic"
                )
            }
            Self::UnmarkedFire { line } => {
                write!(
                    f,
                    "line {line}: got a diagnostic but is not marked `{FIRE_MARKER}`"
                )
            }
        }
    }
}

/// A fixture whose run disagrees with its markers: the fixture and every problem, in output order
/// and then line order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixtureFailure {
    fixture: PathBuf,
    problems: Vec<Problem>,
}

impl FixtureFailure {
    /// The fixture file.
    #[must_use]
    pub fn fixture(&self) -> &Path {
        &self.fixture
    }

    /// Every problem found; never empty.
    #[must_use]
    pub fn problems(&self) -> &[Problem] {
        &self.problems
    }
}

impl fmt::Display for FixtureFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:", self.fixture.display())?;
        for problem in &self.problems {
            write!(f, "\n  - {problem}")?;
        }
        Ok(())
    }
}

impl std::error::Error for FixtureFailure {}

/// What the driver did: its exit code (`None` for a signal) and its stderr, where rustc writes
/// diagnostics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DriverOutput {
    status: Option<i32>,
    stderr: String,
}

impl From<&Output> for DriverOutput {
    fn from(output: &Output) -> Self {
        Self {
            status: output.status.code(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        }
    }
}

/// Compare `output` with the `// FIRE` markers of `source`, the text of `fixture`.
pub(crate) fn check(
    fixture: &Path,
    source: &str,
    output: &DriverOutput,
) -> Result<(), FixtureFailure> {
    let diagnostics = diagnostics(&output.stderr);
    let mut problems = Vec::new();
    if driver_failed(output, &diagnostics) {
        problems.push(Problem::DriverFailed {
            status: output.status,
            output: output.stderr.clone(),
        });
    }
    let mut fired = BTreeSet::new();
    for diagnostic in &diagnostics {
        match diagnostic.classify(fixture) {
            Class::Summary => {}
            Class::Fire(line) => {
                fired.insert(line);
            }
            Class::Problem(problem) => problems.push(problem),
        }
    }
    let marked = marked_lines(source);
    problems.extend(
        marked
            .difference(&fired)
            .map(|&line| Problem::MissingFire { line }),
    );
    problems.extend(
        fired
            .difference(&marked)
            .map(|&line| Problem::UnmarkedFire { line }),
    );
    if problems.is_empty() {
        Ok(())
    } else {
        Err(FixtureFailure {
            fixture: fixture.to_path_buf(),
            problems,
        })
    }
}

/// A killed driver, or a non-zero exit that printed no diagnostic to explain it (the stable-toolchain
/// `librustc_driver-….so: cannot open shared object file` case), is a failure in itself, never "no
/// diagnostics, so no fires".
fn driver_failed(output: &DriverOutput, diagnostics: &[Diagnostic<'_>]) -> bool {
    match output.status {
        None => true,
        Some(0) => false,
        Some(_) => diagnostics.iter().all(Diagnostic::is_summary),
    }
}

/// The 1-based numbers of the lines carrying [`FIRE_MARKER`] (followed by nothing or whitespace).
fn marked_lines(source: &str) -> BTreeSet<usize> {
    (1..)
        .zip(source.lines())
        .filter(|(_, line)| {
            line.split_once(FIRE_MARKER)
                .is_some_and(|(_, rest)| rest.chars().next().is_none_or(char::is_whitespace))
        })
        .map(|(number, _)| number)
        .collect()
}

/// One rendered diagnostic: its header line and its primary location, if any.
struct Diagnostic<'a> {
    header: &'a str,
    message: &'a str,
    compiler_error: bool,
    location: Option<Location<'a>>,
}

/// A ` --> <path>:<line>:<col>` location.
struct Location<'a> {
    path: &'a str,
    line: usize,
}

/// What one diagnostic means for the fixture.
enum Class {
    /// rustc's closing `aborting due to …` / `N warnings emitted` line.
    Summary,
    /// A lint diagnostic on this fixture line.
    Fire(usize),
    Problem(Problem),
}

impl Diagnostic<'_> {
    fn is_summary(&self) -> bool {
        self.message.starts_with("aborting due to") || self.message.ends_with(" emitted")
    }

    fn classify(&self, fixture: &Path) -> Class {
        let header = self.header.to_owned();
        if self.message.starts_with("unknown lint") {
            return Class::Problem(Problem::UnknownLint { header });
        }
        if self.is_summary() {
            return Class::Summary;
        }
        if self.compiler_error {
            return Class::Problem(Problem::CompileError { header });
        }
        let Some(location) = &self.location else {
            return Class::Problem(Problem::Unlocated { header });
        };
        if Path::new(location.path).file_name() != fixture.file_name() {
            return Class::Problem(Problem::OutsideFixture {
                header,
                location: format!("{}:{}", location.path, location.line),
            });
        }
        Class::Fire(location.line)
    }
}

/// Every diagnostic in rendered rustc output, in order.
fn diagnostics(stderr: &str) -> Vec<Diagnostic<'_>> {
    let mut found: Vec<Diagnostic<'_>> = Vec::new();
    for line in stderr.lines() {
        if let Some(diagnostic) = header(line) {
            found.push(diagnostic);
        } else if let Some(last) = found.last_mut().filter(|last| last.location.is_none()) {
            last.location = location(line);
        }
    }
    found
}

/// A header line: `error: …`, `error[E0602]: …`, `warning: …`, unindented.
fn header(line: &str) -> Option<Diagnostic<'_>> {
    let rest = line
        .strip_prefix("error")
        .or_else(|| line.strip_prefix("warning"))?;
    let (code, rest) = match rest.strip_prefix('[') {
        Some(coded) => {
            let (code, after) = coded.split_once(']')?;
            (Some(code), after)
        }
        None => (None, rest),
    };
    let message = rest.strip_prefix(": ")?;
    Some(Diagnostic {
        header: line,
        message,
        compiler_error: code.is_some_and(is_compiler_code),
        location: None,
    })
}

/// `E` and four digits: rustc's own error codes. Lints carry none in the human format.
fn is_compiler_code(code: &str) -> bool {
    code.strip_prefix('E')
        .is_some_and(|digits| digits.len() == 4 && digits.bytes().all(|byte| byte.is_ascii_digit()))
}

/// A ` --> <path>:<line>:<col>` line (any indentation).
fn location(line: &str) -> Option<Location<'_>> {
    let spec = line.trim_start().strip_prefix("--> ")?;
    let mut parts = spec.rsplitn(3, ':');
    let _column = parts.next()?;
    let line = parts.next()?.parse().ok()?;
    let path = parts.next()?;
    Some(Location { path, line })
}
