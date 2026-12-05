//! Levels from `[lints]`: by code, by name, or by group; a specific key beats a group.

use std::collections::BTreeMap;

use super::code::did_you_mean;
use super::{Code, Diagnostic, Floor, Group, Level, Leveled, Subject};

/// Why a `[lints]` table is wrong.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LevelError {
    /// A key that is no code, name or group.
    #[error(
        "`[lints]` names `{key}`, which is no diagnostic code, name or group{hint}",
        hint = did_you_mean(*.nearest)
    )]
    UnknownKey {
        /// The key.
        key: String,
        /// The code, name or group nearest it, if one is near.
        nearest: Option<&'static str>,
    },
    /// A value that is no level.
    #[error("`[lints]` sets `{key}` to `{value}`; a level is allow, warn or deny")]
    BadLevel {
        /// The key.
        key: String,
        /// The value written.
        value: String,
    },
}

/// The levels in force for a run.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Levels {
    by_code: BTreeMap<Code, Level>,
    by_group: BTreeMap<Group, Level>,
}

impl Levels {
    /// Read a `[lints]` table: keys are codes (`M004`), names (`parent-cycle`) or groups (`model`).
    ///
    /// # Errors
    ///
    /// Fails with `LevelError::BadLevel` when a value is not a level, and with
    /// `LevelError::UnknownKey` when a key names no code, lint name or group.
    pub fn from_table(table: &BTreeMap<String, String>) -> Result<Levels, LevelError> {
        let mut levels = Levels::default();
        for (key, value) in table {
            let level = Level::parse(value).ok_or_else(|| LevelError::BadLevel {
                key: key.clone(),
                value: value.clone(),
            })?;
            if let Some(code) = Code::find(key) {
                levels.by_code.insert(code, level);
            } else if let Some(group) = Group::ALL.iter().find(|g| g.name() == key) {
                levels.by_group.insert(*group, level);
            } else {
                return Err(LevelError::UnknownKey {
                    key: key.clone(),
                    nearest: Code::nearest(key, true),
                });
            }
        }
        Ok(levels)
    }

    /// The level of a code: its own entry, else its strongest group entry, else its default.
    /// A code that cannot be lowered never goes below deny.
    pub fn level(&self, code: Code) -> Level {
        let set = self
            .by_code
            .get(&code)
            .copied()
            .or_else(|| {
                code.groups()
                    .iter()
                    .filter_map(|g| self.by_group.get(g))
                    .copied()
                    .max()
            })
            .unwrap_or(code.default_level());
        match code.floor() {
            Floor::Fixed => Level::Deny,
            Floor::Free => set,
        }
    }

    /// The level of a code where something else may raise it (a risk policy): the higher of the
    /// configured level and the raise. Nothing lowers a level this way.
    pub fn level_with(&self, code: Code, raise: Option<Level>) -> Level {
        let level = self.level(code);
        raise.map_or(level, |r| level.max(r))
    }

    /// Warnings for entries that tried to lower a code that cannot be lowered.
    pub fn floor_warnings(&self) -> Vec<Diagnostic> {
        let lowered_code = self
            .by_code
            .iter()
            .filter(|(c, l)| c.floor() == Floor::Fixed && **l < Level::Deny)
            .map(|(c, _)| *c);
        lowered_code
            .map(|c| {
                Diagnostic::new(
                    Code::LevelFloor,
                    Subject::Spec,
                    format!(
                        "`[lints]` lowers {} {}, which always stays an error",
                        c.id(),
                        c.name()
                    ),
                )
                .help("remove the entry: this error means the spec cannot be read right")
            })
            .collect()
    }

    /// Give each diagnostic its level, dropping those at allow.
    pub fn apply(&self, diagnostics: Vec<Diagnostic>) -> Vec<Leveled> {
        self.apply_with(diagnostics, |_| None)
    }

    /// Give each diagnostic its level, raised where `raise` says (a risk policy of its subject),
    /// dropping those at allow.
    pub fn apply_with(
        &self,
        diagnostics: Vec<Diagnostic>,
        raise: impl Fn(&Diagnostic) -> Option<Level>,
    ) -> Vec<Leveled> {
        diagnostics
            .into_iter()
            .map(|d| Leveled {
                level: self.level_with(d.code, raise(&d)),
                diagnostic: d,
            })
            .filter(|l| l.level != Level::Allow)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect()
    }

    #[test]
    fn a_level_is_set_by_code_name_or_group() {
        let l = Levels::from_table(&table(&[
            ("model", "warn"),
            ("parent-cycle", "deny"),
            ("M009", "allow"),
        ]))
        .unwrap();
        assert_eq!(l.level(Code::ParentCycle), Level::Deny);
        assert_eq!(l.level(Code::CitationAcrossAreas), Level::Warn);
        assert_eq!(l.level(Code::NeedWithoutGroup), Level::Allow);
    }

    #[test]
    fn a_fixed_code_is_not_lowered_and_says_so() {
        let l = Levels::from_table(&table(&[("malformed-file", "allow")])).unwrap();
        assert_eq!(l.level(Code::MalformedFile), Level::Deny);
        assert_eq!(l.floor_warnings().len(), 1);
    }

    #[test]
    fn unknown_keys_and_levels_are_refused() {
        assert!(matches!(
            Levels::from_table(&table(&[("nope", "warn")])),
            Err(LevelError::UnknownKey { nearest: None, .. })
        ));
        assert!(matches!(
            Levels::from_table(&table(&[("M001", "loud")])),
            Err(LevelError::BadLevel { .. })
        ));
    }
}
