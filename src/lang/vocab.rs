//! The repository's plain vocabulary: a file `{"words": [...]}` that `[spec] vocabulary` names.

use std::io;
use std::path::{Path, PathBuf};

use crate::model::dictionary::Vocabulary;
use crate::store::Config;
use crate::store::canonical::{CanonicalError, to_canonical};

/// Why the vocabulary cannot be read.
#[derive(Debug, thiserror::Error)]
pub enum VocabularyError {
    /// The file cannot be read.
    #[error("cannot read the vocabulary {}: {source}", path.display())]
    Read {
        /// The file.
        path: PathBuf,
        /// The cause.
        #[source]
        source: io::Error,
    },
    /// The file is not a vocabulary.
    #[error("the vocabulary {} is not `{{\"words\": [...]}}`: {source}", path.display())]
    Parse {
        /// The file.
        path: PathBuf,
        /// The cause.
        #[source]
        source: serde_json::Error,
    },
}

/// Read the vocabulary file at `path`.
pub fn read(path: &Path) -> Result<Vocabulary, VocabularyError> {
    let text = std::fs::read_to_string(path).map_err(|source| VocabularyError::Read {
        path: path.to_owned(),
        source,
    })?;
    serde_json::from_str(&text).map_err(|source| VocabularyError::Parse {
        path: path.to_owned(),
        source,
    })
}

/// The vocabulary the configuration names: `None` when it names none.
pub fn load(config: &Config) -> Result<Option<Vocabulary>, VocabularyError> {
    config.vocabulary_file().map(|p| read(&p)).transpose()
}

/// The canonical text of a vocabulary.
pub fn render(vocabulary: &Vocabulary) -> Result<String, CanonicalError> {
    to_canonical(vocabulary)
}
