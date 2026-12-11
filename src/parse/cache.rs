//! The parse cache: each file's parts, kept under spottor's directory in the git directory and
//! keyed by the parser and the file's blob id, so a file is parsed again only when it changed.
//! An entry that cannot be read is parsed again and rewritten.

use std::fs;
use std::io;
use std::path::PathBuf;

use super::{Builtin, Parser, Part};
use crate::anchor::hash::{Format, ObjectId};
use crate::store::Repo;
use crate::store::atomic::{WriteError, write_atomic};

/// The version of the Rust parser's fixed form; a change to it must change this.
const RUST_FORM: &str = "rust-1";
/// The form of the TypeScript parser's text; a change to it (or to its ESTree input) is a new form.
const ECMA_FORM: &str = "ecma-1";

/// Why the cache could not be used.
#[derive(Debug, thiserror::Error)]
pub enum CacheError {
    /// An entry could not be read; it is parsed again.
    #[error("the parse cache entry {} is unreadable ({why}); it was built again", path.display())]
    Unreadable {
        /// The entry.
        path: PathBuf,
        /// Why.
        why: String,
    },
    /// An entry could not be written.
    #[error("the parse cache could not be written: {0}")]
    Write(#[from] WriteError),
    /// An entry could not be encoded.
    #[error("the parse cache entry could not be encoded: {0}")]
    Encode(#[from] serde_json::Error),
}

/// A short key naming a parser, for the memo and the cache directory.
pub fn parser_key(parser: &Parser) -> String {
    match parser {
        Parser::Bytes => "bytes".into(),
        Parser::Builtin(Builtin::Rust) => RUST_FORM.into(),
        Parser::Builtin(Builtin::Ecma(d)) => format!("{ECMA_FORM}-{}", d.name()),
        Parser::Custom(c) => {
            let id = Format::Sha1.blob(c.command.join("\0").as_bytes()).hex();
            format!("custom-{}-{}", c.ext, &id[..12])
        }
    }
}

/// The cache of one parser.
#[derive(Debug)]
pub struct Cache {
    dir: PathBuf,
}

impl Cache {
    /// The cache of `parser` in `repo`. A custom parser's cache is keyed by its program files
    /// too, so a changed program parses every file again.
    pub fn new(repo: &Repo, parser: &Parser) -> Cache {
        let key = match parser {
            Parser::Custom(c) => match super::trust::programs(repo, c) {
                Ok(hash) => format!("custom-{}-{}", c.ext, &hash[..12]),
                Err(_) => parser_key(parser),
            },
            _ => parser_key(parser),
        };
        Cache {
            dir: repo.state_dir().join("cache").join("parse").join(key),
        }
    }

    fn path(&self, id: ObjectId) -> PathBuf {
        self.dir.join(format!("{}.json", id.hex()))
    }

    /// The parts cached for a file, if any.
    ///
    /// # Errors
    ///
    /// Fails with `CacheError::Unreadable` when the entry exists but cannot be read or decoded; an
    /// absent entry is `Ok(None)`.
    pub fn get(&self, id: ObjectId) -> Result<Option<Vec<Part>>, CacheError> {
        let path = self.path(id);
        let bytes = match fs::read(&path) {
            Ok(b) => b,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => {
                return Err(CacheError::Unreadable {
                    path,
                    why: e.to_string(),
                });
            }
        };
        serde_json::from_slice(&bytes)
            .map(Some)
            .map_err(|e| CacheError::Unreadable {
                path,
                why: e.to_string(),
            })
    }

    /// Keep the parts of a file.
    ///
    /// # Errors
    ///
    /// Fails with `CacheError::Encode` when the parts cannot be encoded, and `CacheError::Write`
    /// when the entry cannot be written.
    pub fn put(&self, id: ObjectId, parts: &[Part]) -> Result<(), CacheError> {
        let bytes = serde_json::to_vec(parts)?;
        write_atomic(&self.path(id), &bytes)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::{ParserMap, Session};

    fn repo() -> (tempfile::TempDir, Repo) {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join(".git")).unwrap();
        let repo = Repo::discover(dir.path()).unwrap();
        (dir, repo)
    }

    #[test]
    fn a_file_is_parsed_again_only_when_its_content_changed() {
        let (_d, repo) = repo();
        let src = b"fn a() {}\n";
        let s = Session::new(&repo, ParserMap::default());
        s.parts("src/a.rs", src).unwrap();
        let cache = Cache::new(&repo, &Parser::Builtin(Builtin::Rust));
        let entry = cache.path(Format::Sha1.blob(src));
        assert!(entry.is_file());
        // A planted entry is what a later run reads: it does not parse the file again.
        let planted = vec![Part {
            path: vec!["planted".into()],
            kind: crate::parse::PartKind::Function,
            first_line: 1,
            last_line: 1,
            test: false,
            text: "x\n".into(),
        }];
        cache.put(Format::Sha1.blob(src), &planted).unwrap();
        let later = Session::new(&repo, ParserMap::default());
        assert_eq!(&*later.parts("src/a.rs", src).unwrap(), planted.as_slice());
        // Changed content is parsed.
        let changed = later.parts("src/a.rs", b"fn b() {}\n").unwrap();
        assert_eq!(changed[0].path, vec!["b".to_owned()]);
    }

    #[test]
    fn an_unreadable_cache_entry_is_built_again() {
        let (_d, repo) = repo();
        let src = b"fn a() {}\n";
        let cache = Cache::new(&repo, &Parser::Builtin(Builtin::Rust));
        fs::create_dir_all(&cache.dir).unwrap();
        fs::write(cache.path(Format::Sha1.blob(src)), b"{not json").unwrap();
        let s = Session::new(&repo, ParserMap::default());
        let parts = s.parts("src/a.rs", src).unwrap();
        assert_eq!(parts[0].path, vec!["a".to_owned()]);
        assert_eq!(s.problems().len(), 1);
        assert_eq!(
            cache.get(Format::Sha1.blob(src)).unwrap().unwrap()[0].path,
            vec!["a".to_owned()]
        );
    }
}
