//! Lint enforcers: a lint is an enforcer only when the manifest's `[lints]` denies or forbids it,
//! or, for a lint of a dylint library, when a crate root's
//! `#![cfg_attr(dylint_lib = "LIB", deny(NAME))]` does.

use std::fmt;

use syn::punctuated::Punctuated;
use syn::{AttrStyle, Expr, ExprLit, Lit, Meta, Token};

/// A lint level in a manifest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LintLevel {
    /// Allowed.
    Allow,
    /// A warning.
    Warn,
    /// An error.
    Deny,
    /// An error that cannot be allowed lower down.
    Forbid,
}

impl LintLevel {
    fn parse(s: &str) -> Option<LintLevel> {
        match s {
            "allow" => Some(LintLevel::Allow),
            "warn" => Some(LintLevel::Warn),
            "deny" => Some(LintLevel::Deny),
            "forbid" => Some(LintLevel::Forbid),
            _ => None,
        }
    }

    /// Whether the build fails on the lint.
    pub fn denies(self) -> bool {
        matches!(self, LintLevel::Deny | LintLevel::Forbid)
    }
}

impl fmt::Display for LintLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            LintLevel::Allow => "allow",
            LintLevel::Warn => "warn",
            LintLevel::Deny => "deny",
            LintLevel::Forbid => "forbid",
        })
    }
}

/// A lint named by a selector: `lints::NAME` (a rustc lint) or `lints::TOOL::NAME`; in a Rust
/// file, `lints::LIB::NAME` (a lint of the dylint library `LIB`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lint {
    /// `rust`, `clippy`, `rustdoc`; or the dylint library.
    pub tool: String,
    /// The lint's name.
    pub name: String,
}

impl Lint {
    /// The lint a part path names, if it names one.
    pub fn from_path(path: &[String]) -> Option<Lint> {
        match path {
            [l, name] if l == "lints" => Some(Lint {
                tool: "rust".into(),
                name: name.clone(),
            }),
            [l, tool, name] if l == "lints" => Some(Lint {
                tool: tool.clone(),
                name: name.clone(),
            }),
            _ => None,
        }
    }

    /// The dylint lint a part path of a Rust file names, if it names one: `lints::LIB::NAME`.
    pub fn dylint_from_path(path: &[String]) -> Option<Lint> {
        match path {
            [l, lib, name] if l == "lints" => Some(Lint {
                tool: lib.clone(),
                name: name.clone(),
            }),
            _ => None,
        }
    }

    /// The text an anchor on the lint hashes: the lint and its level.
    pub fn text(&self, level: LintLevel) -> String {
        format!("{}::{} = {level}\n", self.tool, self.name)
    }

    /// How to deny the lint in `file`, the manifest or the crate root that sets its level.
    pub fn how_to_deny(&self, file: &str) -> String {
        if file == "Cargo.toml" || file.ends_with("/Cargo.toml") {
            "set it to \"deny\" or \"forbid\" in the manifest's [lints]".to_owned()
        } else {
            format!(
                "deny it in the crate root: `#![cfg_attr(dylint_lib = \"{}\", deny({}))]`",
                self.tool, self.name
            )
        }
    }
}

impl fmt::Display for Lint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.tool == "rust" {
            f.write_str(&self.name)
        } else {
            write!(f, "{}::{}", self.tool, self.name)
        }
    }
}

/// Why a manifest cannot be read.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CargoError {
    /// Not valid TOML.
    #[error("the manifest is not valid TOML: {0}")]
    Toml(String),
    /// A level that is not a lint level.
    #[error("the manifest gives {lint} the level `{level}`, which is not a lint level")]
    BadLevel {
        /// The lint.
        lint: String,
        /// The value.
        level: String,
    },
}

/// The level the manifest gives a lint in `[lints]`, else in `[workspace.lints]`.
///
/// # Errors
///
/// Fails with `CargoError::Toml` when the manifest is not TOML, and `CargoError::BadLevel` when the
/// level it gives the lint is not a lint level.
pub fn lint_level(manifest: &str, lint: &Lint) -> Result<Option<LintLevel>, CargoError> {
    let table: toml::Table =
        toml::from_str(manifest).map_err(|e| CargoError::Toml(e.to_string()))?;
    let lints = table.get("lints").and_then(|l| l.as_table());
    let ws = table
        .get("workspace")
        .and_then(|w| w.get("lints"))
        .and_then(|l| l.as_table());
    for scope in [lints, ws].into_iter().flatten() {
        let Some(v) = scope.get(&lint.tool).and_then(|t| t.get(&lint.name)) else {
            continue;
        };
        let word = match v {
            toml::Value::String(s) => Some(s.as_str()),
            toml::Value::Table(t) => t.get("level").and_then(|l| l.as_str()),
            _ => None,
        };
        return word
            .and_then(LintLevel::parse)
            .map(Some)
            .ok_or_else(|| CargoError::BadLevel {
                lint: lint.to_string(),
                level: v.to_string(),
            });
    }
    Ok(None)
}

/// The level a crate root gives a lint of a dylint library: the last of its inner attributes
/// `#![cfg_attr(dylint_lib = "LIB", LEVEL(NAME, ..))]` that names the lint. `None` when none names
/// it, or the source does not parse (which the file's parts report).
pub fn dylint_level(src: &str, lint: &Lint) -> Option<LintLevel> {
    let file = syn::parse_file(src).ok()?;
    let mut level = None;
    for attr in &file.attrs {
        if !matches!(attr.style, AttrStyle::Inner(_)) || !attr.path().is_ident("cfg_attr") {
            continue;
        }
        let Ok(args) = attr.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated) else {
            continue;
        };
        let mut args = args.iter();
        let Some(Meta::NameValue(cfg)) = args.next() else {
            continue;
        };
        let for_lib = cfg.path.is_ident("dylint_lib")
            && matches!(&cfg.value, Expr::Lit(ExprLit { lit: Lit::Str(s), .. }) if s.value() == lint.tool);
        if !for_lib {
            continue;
        }
        for set in args {
            let Meta::List(set) = set else {
                continue;
            };
            let Some(lv) = set
                .path
                .get_ident()
                .and_then(|i| LintLevel::parse(&i.to_string()))
            else {
                continue;
            };
            // A list that is not lint paths names no lint.
            let Ok(names) =
                set.parse_args_with(Punctuated::<syn::Path, Token![,]>::parse_terminated)
            else {
                continue;
            };
            if names.iter().any(|n| n.is_ident(&lint.name)) {
                level = Some(lv);
            }
        }
    }
    level
}

#[cfg(test)]
mod tests {
    use super::*;

    const MANIFEST: &str = r#"
[package]
name = "x"

[lints.rust]
unsafe_code = "forbid"
dead_code = "warn"

[lints.clippy]
unwrap_used = { level = "deny", priority = 1 }

[workspace.lints.clippy]
panic = "deny"
"#;

    fn lint(path: &str) -> Lint {
        let p: Vec<String> = path.split("::").map(str::to_owned).collect();
        Lint::from_path(&p).unwrap()
    }

    #[test]
    fn a_lint_level_is_read_from_lints_then_workspace_lints() {
        let level = |p: &str| lint_level(MANIFEST, &lint(p)).unwrap();
        assert_eq!(level("lints::unsafe_code"), Some(LintLevel::Forbid));
        assert_eq!(level("lints::clippy::unwrap_used"), Some(LintLevel::Deny));
        assert_eq!(level("lints::clippy::panic"), Some(LintLevel::Deny));
        assert_eq!(level("lints::dead_code"), Some(LintLevel::Warn));
        assert_eq!(level("lints::clippy::todo"), None);
        assert!(level("lints::unsafe_code").is_some_and(LintLevel::denies));
        assert!(!level("lints::dead_code").is_some_and(LintLevel::denies));
    }

    const CRATE_ROOT: &str = r#"
//! A crate.
#![cfg_attr(dylint_lib = "dev_lints", deny(string_error, lossy_as_conversion))]
#![cfg_attr(dylint_lib = "dev_lints", warn(branch_in_test))]
#![cfg_attr(dylint_lib = "other", forbid(string_error))]
#![cfg_attr(dylint_lib = "dev_lints", allow(lossy_as_conversion))]
#![deny(missing_docs)]

fn main() {}
"#;

    fn dylint(lib: &str, name: &str) -> Lint {
        Lint {
            tool: lib.into(),
            name: name.into(),
        }
    }

    #[test]
    fn a_dylint_level_is_read_from_the_crate_roots_cfg_attr_for_its_library() {
        let level = |lib, name| dylint_level(CRATE_ROOT, &dylint(lib, name));
        assert_eq!(level("dev_lints", "string_error"), Some(LintLevel::Deny));
        assert_eq!(level("dev_lints", "branch_in_test"), Some(LintLevel::Warn));
        assert_eq!(level("other", "string_error"), Some(LintLevel::Forbid));
        // A later attribute sets the level again, as rustc reads them.
        assert_eq!(
            level("dev_lints", "lossy_as_conversion"),
            Some(LintLevel::Allow)
        );
        assert_eq!(level("dev_lints", "missing_docs"), None);
        assert_eq!(level("third", "string_error"), None);
        assert_eq!(dylint_level("fn (", &dylint("dev_lints", "x")), None);
    }

    #[test]
    fn a_dylint_lint_is_named_by_lints_lib_name() {
        let p = |s: &str| s.split("::").map(str::to_owned).collect::<Vec<_>>();
        assert_eq!(
            Lint::dylint_from_path(&p("lints::dev_lints::string_error")),
            Some(dylint("dev_lints", "string_error"))
        );
        assert_eq!(Lint::dylint_from_path(&p("lints::string_error")), None);
        assert_eq!(
            Lint::dylint_from_path(&p("x::dev_lints::string_error")),
            None
        );
        assert_eq!(
            dylint("dev_lints", "x").how_to_deny("src/main.rs"),
            "deny it in the crate root: `#![cfg_attr(dylint_lib = \"dev_lints\", deny(x))]`"
        );
    }
}
