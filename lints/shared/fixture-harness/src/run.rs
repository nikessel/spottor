//! One fixture run: its aux crates, the driver argv and environment, and the run itself.
use crate::check::{self, DriverOutput, FixtureFailure};
use crate::stack::Stack;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The edition every fixture and aux crate is compiled under.
const EDITION: &str = "2024";

/// The header line naming an aux crate a fixture links against.
const AUX_HEADER: &str = "//@ aux:";

/// The header line of an aux crate that is a proc-macro crate (an attribute macro's mock).
const PROC_MACRO_HEADER: &str = "//@ proc-macro";

/// The header line giving a fixture extra rustc flags, whitespace-separated (e.g. `--test`, so
/// `#[test]` functions and `#[cfg(test)]` modules survive expansion).
const RUSTC_FLAGS_HEADER: &str = "//@ rustc-flags:";

/// One lint's run of one fixture through the dylint driver.
///
/// The driver is run directly as `dylint-driver rustc <fixture> …`, with:
/// - `-A warnings`, then `-A` for each of the library's other lints, then `-D unknown_lints`, then
///   `-D <lint>` (a later flag wins, so a misspelt
///   `<lint>` is an error instead of a run where every unmarked fixture passes);
/// - `DYLINT_LIBS` naming the library under test;
/// - `RUSTUP_TOOLCHAIN` and `LD_LIBRARY_PATH` set to the pinned toolchain, so the driver loads its
///   `librustc_driver` and compiles against the same sysroot;
/// - no `DYLINT_RUSTFLAGS`: the driver appends it after the argv, so an inherited `-D warnings`
///   would undo `-A warnings`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixtureRun {
    stack: Stack,
    lint: String,
    others: Vec<String>,
}

impl FixtureRun {
    /// A run of `lint` through `stack`.
    #[must_use]
    pub fn new(stack: &Stack, lint: &str) -> Self {
        Self {
            stack: stack.clone(),
            lint: lint.to_owned(),
            others: Vec::new(),
        }
    }

    /// This run, with `others` allowed: the library's other lints are declared `Deny`, so
    /// `-A warnings` does not silence them, and a fixture tests one lint only.
    #[must_use]
    pub fn allowing<'a>(mut self, others: impl IntoIterator<Item = &'a str>) -> Self {
        self.others = others
            .into_iter()
            .filter(|other| *other != self.lint)
            .map(str::to_owned)
            .collect();
        self
    }

    /// The lint this run denies.
    #[must_use]
    pub fn lint(&self) -> &str {
        &self.lint
    }

    /// The driver's argv after the program, for `fixture` linked against `aux` (crate name and
    /// library), with its output written to `out_dir`. A fixture's `//@ rustc-flags:` follow it.
    #[must_use]
    pub fn args(&self, fixture: &Path, aux: &[(String, PathBuf)], out_dir: &Path) -> Vec<OsString> {
        let mut args = vec![OsString::from("rustc"), fixture.as_os_str().to_owned()];
        args.extend(
            [
                "--edition",
                EDITION,
                "--crate-type",
                "lib",
                "--emit",
                "metadata",
                "--out-dir",
            ]
            .map(OsString::from),
        );
        args.push(out_dir.as_os_str().to_owned());
        args.push(OsString::from("-L"));
        args.push(out_dir.as_os_str().to_owned());
        for (name, rlib) in aux {
            args.push(OsString::from("--extern"));
            let mut spec = OsString::from(format!("{name}="));
            spec.push(rlib.as_os_str());
            args.push(spec);
        }
        args.extend(["-A", "warnings"].map(OsString::from));
        for other in &self.others {
            args.push(OsString::from("-A"));
            args.push(OsString::from(other));
        }
        args.extend(["-D", "unknown_lints", "-D"].map(OsString::from));
        args.push(OsString::from(&self.lint));
        args
    }

    /// A command running `program` under the pinned toolchain.
    fn toolchain_command(&self, program: &Path) -> Command {
        let lib = self.stack.toolchain_lib();
        let ld_library_path = match std::env::var_os("LD_LIBRARY_PATH") {
            Some(inherited) if !inherited.is_empty() => {
                let mut path = lib.into_os_string();
                path.push(":");
                path.push(inherited);
                path
            }
            _ => lib.into_os_string(),
        };
        let mut command = Command::new(program);
        command
            .env("RUSTUP_HOME", self.stack.rustup_home())
            .env("RUSTUP_TOOLCHAIN", self.stack.toolchain())
            .env("LD_LIBRARY_PATH", ld_library_path)
            .env_remove("DYLINT_RUSTFLAGS")
            .env_remove("RUSTFLAGS");
        command
    }

    /// Compile each aux crate `fixture` names into `out_dir`, in header order, returning its name
    /// and library. An aux crate links against the ones named before it; one whose source has a
    /// `//@ proc-macro` line is built as a proc-macro crate.
    fn build_aux(&self, fixture: &Path, source: &str, out_dir: &Path) -> Vec<(String, PathBuf)> {
        let aux_dir = fixture
            .parent()
            .and_then(Path::parent)
            .map(|ui| ui.join("auxiliary"))
            .unwrap_or_else(|| panic!("{} is not in ui/<lint>/", fixture.display()));
        let mut built: Vec<(String, PathBuf)> = Vec::new();
        for name in aux_names(source) {
            let src = aux_dir.join(format!("{name}.rs"));
            let aux_source = std::fs::read_to_string(&src)
                .unwrap_or_else(|err| panic!("read {}: {err}", src.display()));
            let proc_macro = aux_source
                .lines()
                .any(|line| line.trim() == PROC_MACRO_HEADER);
            let crate_type = if proc_macro { "proc-macro" } else { "rlib" };
            let mut command = self.toolchain_command(Path::new("rustc"));
            command
                .arg(&src)
                .args([
                    "--edition",
                    EDITION,
                    "--crate-type",
                    crate_type,
                    "--crate-name",
                ])
                .arg(&name)
                .arg("--out-dir")
                .arg(out_dir)
                .arg("-L")
                .arg(out_dir);
            if proc_macro {
                // As Cargo does: the sysroot's `proc_macro` is not in the extern prelude otherwise.
                command.args(["--extern", "proc_macro"]);
            }
            for (dep, lib) in &built {
                let mut spec = OsString::from(format!("{dep}="));
                spec.push(lib.as_os_str());
                command.arg("--extern").arg(spec);
            }
            let output = command
                .output()
                .unwrap_or_else(|err| panic!("run rustc on {}: {err}", src.display()));
            assert!(
                output.status.success(),
                "aux crate {} does not compile:\n{}",
                src.display(),
                String::from_utf8_lossy(&output.stderr)
            );
            let file = if proc_macro {
                format!("lib{name}.so")
            } else {
                format!("lib{name}.rlib")
            };
            built.push((name, out_dir.join(file)));
        }
        built
    }

    /// Run the driver on `fixture` and compare its diagnostics with the fixture's `// FIRE` markers.
    ///
    /// # Errors
    /// A [`FixtureFailure`] listing every disagreement, and every driver output that is not a plain
    /// lint diagnostic (an unknown lint, a compile error, a loader failure).
    ///
    /// # Panics
    /// If the fixture cannot be read, the scratch out dir cannot be made, an aux crate does not
    /// compile, or the driver cannot be started.
    pub fn run(&self, fixture: &Path) -> Result<(), FixtureFailure> {
        let source = std::fs::read_to_string(fixture)
            .unwrap_or_else(|err| panic!("read {}: {err}", fixture.display()));
        let out_dir = tempfile::tempdir()
            .unwrap_or_else(|err| panic!("a scratch out dir for {}: {err}", fixture.display()));
        let aux = self.build_aux(fixture, &source, out_dir.path());
        let libs = serde_json::to_string(&[self.stack.library()])
            .unwrap_or_else(|err| panic!("DYLINT_LIBS as JSON: {err}"));
        let mut command = self.toolchain_command(self.stack.driver());
        command
            .args(self.args(fixture, &aux, out_dir.path()))
            .args(rustc_flags(&source))
            .env("DYLINT_LIBS", libs)
            .env_remove("DYLINT_TOML");
        if let Some(config) = config(fixture) {
            command.env("DYLINT_TOML", config);
        }
        let output = command.output().unwrap_or_else(|err| {
            panic!(
                "run {} on {}: {err}",
                self.stack.driver().display(),
                fixture.display()
            )
        });
        check::check(fixture, &source, &DriverOutput::from(&output))
    }
}

/// The configuration a fixture runs under: `<fixture stem>.toml` beside it, else the lint
/// directory's `dylint.toml`, else none (the lint's defaults).
fn config(fixture: &Path) -> Option<String> {
    let own = fixture.with_extension("toml");
    let shared = fixture.parent().map(|dir| dir.join("dylint.toml"));
    [Some(own), shared]
        .into_iter()
        .flatten()
        .find(|path| path.is_file())
        .map(|path| {
            std::fs::read_to_string(&path)
                .unwrap_or_else(|err| panic!("read {}: {err}", path.display()))
        })
}

/// The flags of a fixture's `//@ rustc-flags:` header lines, appended after the run's own argv.
fn rustc_flags(source: &str) -> Vec<String> {
    source
        .lines()
        .filter_map(|line| line.trim().strip_prefix(RUSTC_FLAGS_HEADER))
        .flat_map(str::split_whitespace)
        .map(str::to_owned)
        .collect()
}

/// The crate names of a fixture's `//@ aux: <crate>` header lines.
fn aux_names(source: &str) -> Vec<String> {
    source
        .lines()
        .filter_map(|line| line.trim().strip_prefix(AUX_HEADER))
        .map(|name| name.trim().to_owned())
        .collect()
}
