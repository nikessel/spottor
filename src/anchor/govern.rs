//! Governed directories: each content file in them is governed by an item or excluded with a
//! reason (`[govern]`), and no content file holds a spec id.
//!
//! ```toml
//! [govern]
//! dirs = ["src", "tests"]
//! exclude = { "tests/fixtures/**" = "Test data, not behaviour." }
//! ids_allowed = { "docs/format.md" = "Shows ids as examples of the format." }
//! ```
//!
//! A pattern is a path (matching it and everything below it) or a glob: `*` and `?` within one
//! component, `**` across components.

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;

use super::content::{ContentError, Worktree};
use super::selector::Target;
use crate::diag::{Code, Ctx, Diagnostic, Subject};
use crate::model::Spec;
use crate::model::id::ItemId;
use crate::store::{Config, ConfigError};

/// `[govern]`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GovernSection {
    /// The directories the spec governs, relative to the root.
    #[serde(default)]
    pub dirs: Vec<String>,
    /// Patterns of files no item needs to govern, each with its reason.
    #[serde(default)]
    pub exclude: BTreeMap<String, String>,
    /// Patterns of files that may hold spec ids, each with its reason.
    #[serde(default)]
    pub ids_allowed: BTreeMap<String, String>,
}

impl GovernSection {
    /// Read `[govern]`; a pattern without a reason is an error.
    ///
    /// # Errors
    ///
    /// Fails with `ConfigError::Section` when the section does not deserialize, a pattern gives no
    /// reason, or a directory is not relative to the root.
    pub fn from_config(config: &Config) -> Result<GovernSection, ConfigError> {
        let Some(mut g) = config.section::<GovernSection>("govern")? else {
            // No section: no governed directories and no exclusions.
            return Ok(GovernSection::default());
        };
        for (pattern, reason) in g.exclude.iter().chain(&g.ids_allowed) {
            if reason.trim().is_empty() {
                return Err(ConfigError::Section {
                    section: "govern".into(),
                    message: format!("`{pattern}` gives no reason"),
                });
            }
        }
        for d in &g.dirs {
            if d.is_empty() || d.starts_with('/') || d.split('/').any(|c| c == "..") {
                return Err(ConfigError::Section {
                    section: "govern".into(),
                    message: format!("`{d}` is not a directory relative to the root"),
                });
            }
        }
        // `.` is the root, and `./src/` is `src`.
        for d in &mut g.dirs {
            let mut rest = d.trim_end_matches('/');
            while let Some(r) = rest.strip_prefix("./") {
                rest = r.trim_start_matches('/');
            }
            *d = if rest == "." {
                String::new()
            } else {
                rest.to_owned()
            };
        }
        Ok(g)
    }
}

/// Whether a glob pattern matches a path (see the module documentation).
pub fn pattern_matches(pattern: &str, path: &str) -> bool {
    let pattern = pattern.trim_end_matches('/');
    if !pattern.contains(['*', '?']) {
        return path == pattern
            || (path.starts_with(pattern) && path.as_bytes().get(pattern.len()) == Some(&b'/'));
    }
    glob(pattern.as_bytes(), path.as_bytes())
}

fn glob(p: &[u8], s: &[u8]) -> bool {
    match p {
        [] => s.is_empty(),
        [b'*', b'*', rest @ ..] => {
            let rest = rest.strip_prefix(b"/").unwrap_or(rest);
            if rest.is_empty() {
                // A trailing `**` matches everything below.
                return true;
            }
            splits(s).any(|(head, tail)| head.last().is_none_or(|c| *c == b'/') && glob(rest, tail))
                || glob(rest, s)
        }
        [b'*', rest @ ..] => splits(s)
            .take_while(|(head, _)| head.last().is_none_or(|c| *c != b'/'))
            .any(|(_, tail)| glob(rest, tail)),
        [b'?', rest @ ..] => s
            .split_first()
            .is_some_and(|(c, tail)| *c != b'/' && glob(rest, tail)),
        [c, rest @ ..] => s
            .split_first()
            .is_some_and(|(first, tail)| first == c && glob(rest, tail)),
    }
}

/// Each way to cut `s` in two, from an empty head to an empty tail.
fn splits(s: &[u8]) -> impl Iterator<Item = (&[u8], &[u8])> {
    (0..=s.len()).filter_map(|i| s.split_at_checked(i))
}

/// Every id the spec has given: live, retired, tombstoned, moved to, unreadable.
pub fn given_ids(spec: &Spec) -> BTreeSet<String> {
    spec.items()
        .map(|(id, _)| id.to_string())
        .chain(spec.tombstones.keys().map(ItemId::to_string))
        .chain(spec.unreadable.iter().map(ItemId::to_string))
        .collect()
}

/// The spec ids written in some bytes, each with the line of its first mention.
pub fn ids_in(bytes: &[u8], given: &BTreeSet<String>) -> Vec<(String, usize)> {
    let word = |b: u8| b.is_ascii_alphanumeric() || b == b'-' || b == b'_';
    let mut found: BTreeMap<String, usize> = BTreeMap::new();
    for (n, text) in bytes.split(|b| *b == b'\n').enumerate() {
        for w in text.split(|b| !word(*b)).filter(|w| !w.is_empty()) {
            let w = String::from_utf8_lossy(w);
            let w = w.trim_end_matches(['-', '_']);
            if given.contains(w) && ItemId::parse(w).is_ok() {
                found.entry(w.to_owned()).or_insert(n + 1);
            }
        }
    }
    let mut v: Vec<(String, usize)> = found.into_iter().collect();
    v.sort_by_key(|(_, l)| *l);
    v
}

/// The paths every live requirement's and guard's anchors name, and the directories they name.
fn anchored(spec: &Spec) -> (BTreeSet<String>, Vec<String>) {
    let mut files = BTreeSet::new();
    let mut dirs = Vec::new();
    for h in spec.anchored() {
        if h.retired {
            continue;
        }
        for (_, a) in h.anchors {
            match Target::parse(a.as_str()) {
                Ok(Target::Dir(d)) => dirs.push(d.as_str().to_owned()),
                Ok(t) => {
                    files.insert(t.path().as_str().to_owned());
                }
                // A selector that does not parse is reported by the anchor check.
                Err(_) => {}
            }
        }
    }
    (files, dirs)
}

/// The check of governed directories and of spec ids in content.
pub fn check(spec: &Spec, ctx: &Ctx<'_>) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    let g = match GovernSection::from_config(ctx.config) {
        Ok(g) => g,
        Err(e) => {
            out.push(Diagnostic::new(
                Code::BadContentConfig,
                Subject::Spec,
                e.to_string(),
            ));
            return out;
        }
    };
    let (files, dirs) = anchored(spec);
    if g.dirs.is_empty() && files.is_empty() && dirs.is_empty() {
        return out;
    }
    let wt = Worktree::new(ctx.repo);
    if let Err(e) = scan(spec, ctx, &g, &wt, &files, &dirs, &mut out) {
        out.push(Diagnostic::new(
            Code::ContentUnreadable,
            Subject::Spec,
            e.to_string(),
        ));
    }
    out
}

fn scan(
    spec: &Spec,
    ctx: &Ctx<'_>,
    g: &GovernSection,
    wt: &Worktree<'_>,
    files: &BTreeSet<String>,
    dirs: &[String],
    out: &mut Vec<Diagnostic>,
) -> Result<(), ContentError> {
    let spec_dir = ctx.spec_dir.to_string_lossy().replace('\\', "/");
    let in_spec = |f: &str| {
        !spec_dir.is_empty()
            && spec_dir != "."
            && (f.starts_with(&spec_dir) && f.as_bytes().get(spec_dir.len()) == Some(&b'/'))
    };
    let mut content: BTreeSet<&str> = BTreeSet::new();
    for d in &g.dirs {
        let under = wt.files_under(d.trim_end_matches('/'))?;
        if under.is_empty() {
            out.push(Diagnostic::new(
                Code::BadContentConfig,
                Subject::Spec,
                format!("the governed directory {d} holds no content file"),
            ));
        }
        for f in under {
            if in_spec(f) {
                continue;
            }
            content.insert(f);
            let governed = files.contains(f)
                || dirs
                    .iter()
                    .any(|d| f.starts_with(d.as_str()) && f.as_bytes().get(d.len()) == Some(&b'/'));
            let excluded = g.exclude.keys().any(|p| pattern_matches(p, f));
            if !governed && !excluded {
                out.push(
                    Diagnostic::new(
                        Code::UngovernedFile,
                        Subject::File(f.into()),
                        format!("{f} is in a governed directory, but no item governs it and no rule excludes it"),
                    )
                    .at(f)
                    .help("anchor an item to it, or exclude it with a reason in [govern] exclude"),
                );
            }
        }
    }
    for f in files {
        if wt.is_file(f)? && !in_spec(f) {
            content.insert(f.as_str());
        }
    }
    let given = given_ids(spec);
    for f in content {
        if g.ids_allowed.keys().any(|p| pattern_matches(p, f)) {
            continue;
        }
        // One file that does not read is reported, and the rest are still scanned.
        let bytes = match wt.read(f) {
            Ok(b) => b,
            Err(e) => {
                out.push(
                    Diagnostic::new(
                        Code::ContentUnreadable,
                        Subject::File(f.into()),
                        e.to_string(),
                    )
                    .at(f),
                );
                continue;
            }
        };
        let ids = ids_in(&bytes, &given);
        if let Some((_, line)) = ids.first() {
            let list: Vec<&str> = ids.iter().map(|(i, _)| i.as_str()).collect();
            out.push(
                Diagnostic::new(
                    Code::SpecIdInContent,
                    Subject::File(f.into()),
                    format!("{f} holds the spec id {} (first on line {line})", list.join(", ")),
                )
                .at(format!("{f}:{line}"))
                .help("links run from the spec to the content; `spottor which FILE` leads from a file to its items"),
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patterns_match_paths_and_globs() {
        assert!(pattern_matches("tests/fixtures", "tests/fixtures/a/b.json"));
        assert!(pattern_matches("tests/fixtures/", "tests/fixtures/a.json"));
        assert!(!pattern_matches("tests/fix", "tests/fixtures/a.json"));
        assert!(pattern_matches("src/*.rs", "src/a.rs"));
        assert!(!pattern_matches("src/*.rs", "src/x/a.rs"));
        assert!(pattern_matches("src/**/*.rs", "src/x/y/a.rs"));
        assert!(pattern_matches("src/**/*.rs", "src/a.rs"));
        assert!(pattern_matches("**/README.md", "a/b/README.md"));
        assert!(pattern_matches("tests/**", "tests/a.rs"));
        assert!(pattern_matches(
            "tests/fixtures/**",
            "tests/fixtures/a/b.json"
        ));
        assert!(!pattern_matches("tests/**", "src/a.rs"));
        assert!(pattern_matches("a?.md", "ab.md"));
    }

    #[test]
    fn only_ids_the_spec_has_given_count_as_spec_ids() {
        let given: BTreeSet<String> = ["ZZ-R001".to_owned(), "NEED-901".to_owned()].into();
        let text = b"// see ZZ-R001.\nlet x = \"ZZ-R002\";\n/* NEED-901 */ ZZ-R0011 xZZ-R001\n";
        let ids = ids_in(text, &given);
        assert_eq!(
            ids,
            vec![("ZZ-R001".to_owned(), 1), ("NEED-901".to_owned(), 3)]
        );
    }
}
