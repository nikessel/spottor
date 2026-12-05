//! Lint enforcers: a lint is an enforcer only when the manifest's `[lints]` denies or forbids it.

use std::fmt;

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

/// A lint named by a selector: `lints::NAME` (a rustc lint) or `lints::TOOL::NAME`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lint {
    /// `rust`, `clippy`, `rustdoc`.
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

    /// The text an anchor on the lint hashes: the lint and its level.
    pub fn text(&self, level: LintLevel) -> String {
        format!("{}::{} = {level}\n", self.tool, self.name)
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
}
