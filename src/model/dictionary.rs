//! The dictionary of a spec or area, and the repository's plain vocabulary.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::json;

use super::link::TermName;
use super::revision::Revision;

/// What part of speech a term is, with its inflections.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum TermKind {
    /// A noun.
    Noun {
        /// Its plural, if it has one.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        plural: Option<String>,
    },
    /// A verb.
    Verb {
        /// Third person singular.
        third: String,
        /// Past tense.
        past: String,
        /// Past participle.
        past_participle: String,
        /// Gerund.
        gerund: String,
    },
    /// An adjective.
    Adjective {
        /// Comparative.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        comparative: Option<String>,
        /// Superlative.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        superlative: Option<String>,
    },
    /// A proper noun.
    ProperNoun,
    /// A system statements may name.
    System,
}

/// Whether a term may be used.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum TermStatus {
    /// In use.
    Approved,
    /// Not to be used; use the replacement.
    Deprecated {
        /// The term to use instead.
        replacement: TermName,
    },
}

/// A term.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Term {
    /// Part of speech.
    pub kind: TermKind,
    /// The definition.
    pub definition: String,
    /// Approved or deprecated.
    pub status: TermStatus,
}

impl Term {
    /// The revision: definition and kind.
    pub fn revision(&self) -> Revision {
        Revision::of(&json!({ "kind": self.kind, "definition": self.definition }))
    }
}

/// `dictionary.json`: terms by name.
pub type Dictionary = BTreeMap<TermName, Term>;

/// The repository's plain vocabulary: words any statement may use.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Vocabulary {
    /// The words.
    pub words: BTreeSet<String>,
}
