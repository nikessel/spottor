//! Configuration: `spottor.toml` or `.config/spottor.toml` at the root; a nearer `spottor.toml`
//! in a subdirectory overrides key by key.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;

use super::repo::Repo;
use crate::diag::{LevelError, Levels};

/// The configuration file name.
pub const CONFIG_FILE: &str = "spottor.toml";

/// The sections spottor knows; any other is an error, so a typo is not silently ignored.
pub const SECTIONS: [&str; 10] = [
    "spec", "lints", "output", "govern", "activity", "compare", "review", "parsers", "guide",
    "context",
];

/// Why the configuration cannot be used.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    /// A file could not be read.
    #[error("cannot read {}: {source}", path.display())]
    Io {
        /// The file.
        path: PathBuf,
        /// The cause.
        #[source]
        source: io::Error,
    },
    /// A file is not valid TOML.
    #[error("{} is not valid TOML: {source}", path.display())]
    Toml {
        /// The file.
        path: PathBuf,
        /// The cause.
        #[source]
        source: Box<toml::de::Error>,
    },
    /// The spec lies outside the repository the configuration is read for.
    #[error("{} is not inside the repository {}", dir.display(), root.display())]
    OutsideRepo {
        /// The spec directory.
        dir: PathBuf,
        /// The repository root.
        root: PathBuf,
    },
    /// Both root files exist.
    #[error("both spottor.toml and .config/spottor.toml exist at {}; keep one", .0.display())]
    TwoRootFiles(PathBuf),
    /// An unknown section.
    #[error("{} has a section `[{section}]` spottor does not know (known: spec, lints, output, govern, activity, compare, review, parsers, guide, context)", path.display())]
    UnknownSection {
        /// The file.
        path: PathBuf,
        /// The section.
        section: String,
    },
    /// A section has the wrong shape.
    #[error("the `[{section}]` configuration is wrong: {message}")]
    Section {
        /// The section.
        section: String,
        /// What is wrong.
        message: String,
    },
    /// `[lints]` is wrong.
    #[error(transparent)]
    Lints(#[from] LevelError),
}

/// `[spec]`.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpecSection {
    /// The repository's plain vocabulary file, relative to the root.
    pub vocabulary: Option<PathBuf>,
    /// The branch that is the source of truth for ids.
    pub main_branch: Option<String>,
}

/// `[output]`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OutputSection {
    /// Output longer than this many lines goes to a file.
    #[serde(default = "default_limit")]
    pub(crate) limit: usize,
}

fn default_limit() -> usize {
    200
}

impl Default for OutputSection {
    fn default() -> Self {
        OutputSection {
            limit: default_limit(),
        }
    }
}

/// The merged configuration for one directory.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Config {
    table: toml::Table,
    /// The files read, root first.
    pub files: Vec<PathBuf>,
    /// `[spec]`.
    pub spec: SpecSection,
    /// `[lints]`.
    pub lints: Levels,
    /// `[output]`.
    pub output: OutputSection,
    /// The repository root the configuration was read for (relative paths start here).
    pub root: PathBuf,
    /// `[review]`.
    pub review: crate::review::config::ReviewSection,
    /// `[context]`.
    pub context: crate::model::context_config::ContextSection,
}

impl Config {
    /// The configuration for `dir`: the root file, then each `spottor.toml` on the way down.
    ///
    /// # Errors
    ///
    /// Fails with `ConfigError::TwoRootFiles` when both root files exist,
    /// `ConfigError::OutsideRepo` when `dir` is not inside the repository, `ConfigError::Io` or
    /// `ConfigError::Toml` when a file cannot be read or is not TOML, `ConfigError::UnknownSection`
    /// for a section spottor does not know, and `ConfigError::Section` or `ConfigError::Lints` when
    /// a known section is malformed.
    pub fn load(repo: &Repo, dir: &Path) -> Result<Config, ConfigError> {
        let mut files = Vec::new();
        let at_root = repo.root.join(CONFIG_FILE);
        let in_config = repo.root.join(".config").join(CONFIG_FILE);
        match (at_root.is_file(), in_config.is_file()) {
            (true, true) => return Err(ConfigError::TwoRootFiles(repo.root.clone())),
            (true, false) => files.push(at_root),
            (false, true) => files.push(in_config),
            (false, false) => {}
        }
        let below = dir
            .strip_prefix(&repo.root)
            .map_err(|_| ConfigError::OutsideRepo {
                dir: dir.to_owned(),
                root: repo.root.clone(),
            })?;
        let mut here = repo.root.clone();
        for part in below.components() {
            here.push(part);
            let f = here.join(CONFIG_FILE);
            if f.is_file() {
                files.push(f);
            }
        }
        let mut table = toml::Table::new();
        for f in &files {
            let text = fs::read_to_string(f).map_err(|source| ConfigError::Io {
                path: f.clone(),
                source,
            })?;
            let t: toml::Table = toml::from_str(&text).map_err(|source| ConfigError::Toml {
                path: f.clone(),
                source: Box::new(source),
            })?;
            if let Some(bad) = t.keys().find(|k| !SECTIONS.contains(&k.as_str())) {
                return Err(ConfigError::UnknownSection {
                    path: f.clone(),
                    section: bad.clone(),
                });
            }
            merge(&mut table, t);
        }
        let mut config = Config {
            table,
            files,
            root: repo.root.clone(),
            ..Config::default()
        };
        // An absent section means its defaults; a malformed one is an error above.
        config.spec = config.section("spec")?.unwrap_or_else(SpecSection::default);
        config.output = config
            .section("output")?
            .unwrap_or_else(OutputSection::default);
        config.review = config
            .section("review")?
            .unwrap_or_else(crate::review::config::ReviewSection::default);
        config.context = config.section("context")?.unwrap_or_default();
        let lints: BTreeMap<String, String> =
            config.section("lints")?.unwrap_or_else(BTreeMap::new);
        config.lints = Levels::from_table(&lints)?;
        Ok(config)
    }

    /// The repository's plain vocabulary file, if `[spec] vocabulary` names one.
    pub fn vocabulary_file(&self) -> Option<PathBuf> {
        self.spec.vocabulary.as_ref().map(|v| self.root.join(v))
    }

    /// A section, typed; `None` when no file sets it. Other areas read their sections here.
    ///
    /// # Errors
    ///
    /// Fails with `ConfigError::Section` when the section does not have the shape of `T`.
    pub fn section<T: DeserializeOwned>(&self, name: &str) -> Result<Option<T>, ConfigError> {
        self.table
            .get(name)
            .map(|v| {
                v.clone()
                    .try_into()
                    .map_err(|e: toml::de::Error| ConfigError::Section {
                        section: name.to_owned(),
                        message: e.message().to_owned(),
                    })
            })
            .transpose()
    }
}

/// Merge `over` into `base` key by key: tables merge, any other value replaces.
fn merge(base: &mut toml::Table, over: toml::Table) {
    for (k, v) in over {
        match (base.get_mut(&k), v) {
            (Some(toml::Value::Table(b)), toml::Value::Table(o)) => merge(b, o),
            (_, v) => {
                base.insert(k, v);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diag::{Code, Level};

    fn repo(root: &Path) -> Repo {
        fs::create_dir_all(root.join(".git")).unwrap();
        Repo::discover(root).unwrap()
    }

    #[test]
    fn nearer_files_override_key_by_key() {
        let dir = tempfile::tempdir().unwrap();
        let r = repo(dir.path());
        fs::write(
            r.root.join(CONFIG_FILE),
            "[lints]\nmodel = \"warn\"\nM009 = \"deny\"\n[output]\nlimit = 50\n",
        )
        .unwrap();
        fs::create_dir_all(r.root.join("docs/spec")).unwrap();
        fs::write(
            r.root.join("docs").join(CONFIG_FILE),
            "[lints]\nM009 = \"allow\"\n",
        )
        .unwrap();
        let c = Config::load(&r, &r.root.join("docs/spec")).unwrap();
        assert_eq!(c.lints.level(Code::NeedWithoutGroup), Level::Allow);
        assert_eq!(c.lints.level(Code::ParentCycle), Level::Warn);
        assert_eq!(c.output.limit, 50);
        let root_only = Config::load(&r, &r.root).unwrap();
        assert_eq!(root_only.lints.level(Code::NeedWithoutGroup), Level::Deny);
    }

    #[test]
    fn the_root_file_may_live_in_dot_config_but_not_both() {
        let dir = tempfile::tempdir().unwrap();
        let r = repo(dir.path());
        fs::create_dir_all(r.root.join(".config")).unwrap();
        fs::write(
            r.root.join(".config").join(CONFIG_FILE),
            "[output]\nlimit = 7\n",
        )
        .unwrap();
        assert_eq!(Config::load(&r, &r.root).unwrap().output.limit, 7);
        fs::write(r.root.join(CONFIG_FILE), "").unwrap();
        assert!(matches!(
            Config::load(&r, &r.root),
            Err(ConfigError::TwoRootFiles(_))
        ));
    }

    #[test]
    fn an_unknown_section_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let r = repo(dir.path());
        fs::write(r.root.join(CONFIG_FILE), "[lint]\nM001 = \"warn\"\n").unwrap();
        assert!(matches!(
            Config::load(&r, &r.root),
            Err(ConfigError::UnknownSection { .. })
        ));
    }
}
