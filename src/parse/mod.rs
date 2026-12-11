//! Parsers: how each content file is read (area PARSE).
//!
//! The configuration's `[parsers]` maps a file extension to a parser: `"bytes"` (the default for
//! every extension but those below), `{ builtin = "rust" }` (the default for `rs`),
//! `{ builtin = "typescript" }` (the default for the extensions of TypeScript and JavaScript), or
//! `{ custom = "program" }` (a program spoken to over JSON lines, see [`custom`]). A parser finds
//! the named parts of a file; a file read as bytes has none, only lines and headings.

pub mod cache;
pub mod cargo;
pub mod custom;
pub mod ecma;
pub mod rust;
pub mod tokens;
pub mod trust;

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::rc::Rc;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::anchor::content::object_format;
use crate::anchor::hash::{Format, ObjectId};
use crate::store::{Config, ConfigError, Repo};

/// What kind of thing a named part is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PartKind {
    /// A function or method.
    Function,
    /// A struct, enum, union or type alias.
    Type,
    /// A field of a struct.
    Field,
    /// A variant of an enum.
    Variant,
    /// A trait.
    Trait,
    /// An impl block.
    Impl,
    /// A module.
    Module,
    /// A constant or static.
    Value,
    /// A macro.
    Macro,
    /// Anything a custom parser names.
    Other,
}

/// A named part of a file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Part {
    /// Its path within the file, outermost first.
    pub path: Vec<String>,
    /// What it is.
    pub kind: PartKind,
    /// Its first line (1-based).
    pub first_line: usize,
    /// Its last line.
    pub last_line: usize,
    /// Whether it is a test.
    pub test: bool,
    /// The text its hash covers (for Rust, its tokens in the fixed form).
    pub text: String,
}

impl Part {
    /// The hash of the part: the blob id of its text, in an object format.
    pub fn id(&self, format: Format) -> ObjectId {
        format.blob(self.text.as_bytes())
    }

    /// The path written with `::`.
    pub fn display_path(&self) -> String {
        self.path.join("::")
    }
}

/// A built-in parser.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Builtin {
    /// Rust, read with syn.
    Rust,
    /// TypeScript or JavaScript, read with oxc in the dialect of the file's extension.
    Ecma(ecma::Dialect),
}

/// The extensions read by the built-in TypeScript parser by default.
pub const ECMA_EXTENSIONS: [&str; 8] = ["ts", "tsx", "mts", "cts", "js", "jsx", "mjs", "cjs"];

/// A custom parser as the configuration names it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CustomSpec {
    /// The extension it reads.
    pub ext: String,
    /// The program and its arguments; a relative program path is relative to the repository root.
    pub command: Vec<String>,
    /// How long one answer may take.
    pub timeout: Duration,
}

/// How a file is read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Parser {
    /// As bytes: no named parts.
    Bytes,
    /// A built-in parser.
    Builtin(Builtin),
    /// A program.
    Custom(CustomSpec),
}

/// The parser for each extension.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParserMap {
    by_ext: BTreeMap<String, Parser>,
}

/// The default time a custom parser may take for one file.
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(10);

impl Default for ParserMap {
    fn default() -> Self {
        let mut by_ext = BTreeMap::from([("rs".to_owned(), Parser::Builtin(Builtin::Rust))]);
        for ext in ECMA_EXTENSIONS {
            by_ext.insert(
                ext.to_owned(),
                Parser::Builtin(Builtin::Ecma(ecma::Dialect::of_ext(ext))),
            );
        }
        ParserMap { by_ext }
    }
}

fn config_err(message: String) -> ConfigError {
    ConfigError::Section {
        section: "parsers".into(),
        message,
    }
}

impl ParserMap {
    /// Read `[parsers]` over the defaults.
    ///
    /// # Errors
    ///
    /// Fails with `ConfigError::Section` when `[parsers]` or one of its entries is malformed.
    pub fn from_config(config: &Config) -> Result<ParserMap, ConfigError> {
        let mut map = ParserMap::default();
        let table: BTreeMap<String, toml::Value> =
            config.section("parsers")?.unwrap_or_else(BTreeMap::new);
        for (ext, v) in table {
            let parser = parse_entry(&ext, &v)?;
            map.by_ext.insert(ext, parser);
        }
        Ok(map)
    }

    /// The parser for a path, by its extension.
    pub fn for_path(&self, path: &str) -> &Parser {
        let ext = Path::new(path)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("");
        self.by_ext.get(ext).unwrap_or(&Parser::Bytes)
    }

    /// Every custom parser named.
    pub fn customs(&self) -> impl Iterator<Item = &CustomSpec> {
        self.by_ext.values().filter_map(|p| match p {
            Parser::Custom(c) => Some(c),
            _ => None,
        })
    }

    /// The parser for an extension.
    pub fn for_ext(&self, ext: &str) -> &Parser {
        self.by_ext.get(ext).unwrap_or(&Parser::Bytes)
    }
}

fn parse_entry(ext: &str, v: &toml::Value) -> Result<Parser, ConfigError> {
    let bad = || {
        config_err(format!(
            "`{ext}` must be \"bytes\", {{ builtin = \"rust\" }}, {{ builtin = \"typescript\" }} or {{ custom = \"program\" }}"
        ))
    };
    match v {
        toml::Value::String(s) if s == "bytes" => Ok(Parser::Bytes),
        toml::Value::Table(t) => {
            if let Some(b) = t.get("builtin") {
                if t.len() != 1 {
                    return Err(bad());
                }
                return match b.as_str() {
                    Some("rust") => Ok(Parser::Builtin(Builtin::Rust)),
                    Some("typescript") => {
                        Ok(Parser::Builtin(Builtin::Ecma(ecma::Dialect::of_ext(ext))))
                    }
                    _ => Err(config_err(format!(
                        "`{ext}`: the built-in parsers are \"rust\" and \"typescript\""
                    ))),
                };
            }
            let command = match t.get("custom") {
                Some(toml::Value::String(s)) => vec![s.clone()],
                Some(toml::Value::Array(a)) => a
                    .iter()
                    .map(|x| x.as_str().map(str::to_owned).ok_or_else(bad))
                    .collect::<Result<Vec<_>, _>>()?,
                _ => return Err(bad()),
            };
            if command.first().is_none_or(String::is_empty) {
                return Err(bad());
            }
            let timeout = match t.get("timeout_ms") {
                None => DEFAULT_TIMEOUT,
                Some(toml::Value::Integer(ms)) if *ms > 0 => {
                    Duration::from_millis(ms.unsigned_abs())
                }
                Some(_) => {
                    return Err(config_err(format!(
                        "`{ext}`: timeout_ms is a positive number of milliseconds"
                    )));
                }
            };
            if t.keys().any(|k| k != "custom" && k != "timeout_ms") {
                return Err(bad());
            }
            Ok(Parser::Custom(CustomSpec {
                ext: ext.to_owned(),
                command,
                timeout,
            }))
        }
        _ => Err(bad()),
    }
}

/// Why a file gives no named parts.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ParseFailure {
    /// The file is read as bytes.
    #[error(
        "files of this type are read as bytes and have no named parts; map a parser to the extension in `[parsers]`"
    )]
    NoParser,
    /// Not UTF-8 text.
    #[error("the file is not UTF-8 text")]
    NotUtf8,
    /// syn could not parse it.
    #[error("the file does not parse as Rust: {0}")]
    Rust(#[from] rust::RustError),
    /// oxc could not parse it.
    #[error("the file does not parse as TypeScript or JavaScript: {0}")]
    Ecma(#[from] ecma::EcmaError),
    /// The custom parser is not allowed by this user.
    #[error(
        "the parser `{command}` for .{ext} files has not been allowed; read it, then run `spottor allow-parser {ext}`"
    )]
    NotAllowed {
        /// The extension.
        ext: String,
        /// The command, as written.
        command: String,
    },
    /// The custom parser failed on this file.
    #[error("the parser for .{ext} files failed: {message}")]
    Custom {
        /// The extension.
        ext: String,
        /// What went wrong.
        message: String,
    },
    /// The custom parser was stopped for this run.
    #[error("the parser for .{ext} files was stopped {stop}")]
    Stopped {
        /// The extension.
        ext: String,
        /// Why.
        stop: custom::Stop,
    },
}

/// What each file gave, by parser and content hash.
type Memo = HashMap<(String, ObjectId), Result<Rc<[Part]>, ParseFailure>>;

/// One run's parsing: the parser map, the cache, and what each file gave.
#[derive(Debug)]
pub struct Session<'a> {
    repo: &'a Repo,
    format: Format,
    map: ParserMap,
    memo: RefCell<Memo>,
    problems: RefCell<Vec<String>>,
}

impl<'a> Session<'a> {
    /// A session for a repository with this parser map.
    pub fn new(repo: &'a Repo, map: ParserMap) -> Session<'a> {
        Session {
            repo,
            format: object_format(repo),
            map,
            memo: RefCell::new(HashMap::new()),
            problems: RefCell::new(Vec::new()),
        }
    }

    /// The parser map.
    pub fn map(&self) -> &ParserMap {
        &self.map
    }

    /// Problems with the cache, met on the way (each reported once by the caller).
    pub fn problems(&self) -> Vec<String> {
        self.problems.borrow().clone()
    }

    /// The named parts of a file (path relative to the root), parsed once per content hash.
    ///
    /// # Errors
    ///
    /// Fails with `ParseFailure::NoParser` when the path has no parser, `ParseFailure::NotUtf8`
    /// when the bytes are not UTF-8 text, and with the parser's own failure when it refuses or
    /// cannot parse the file. A failure is memoised like the parts.
    pub fn parts(&self, rel: &str, bytes: &[u8]) -> Result<Rc<[Part]>, ParseFailure> {
        let id = self.format.blob(bytes);
        let parser = self.map.for_path(rel).clone();
        let key = (cache::parser_key(&parser), id);
        if let Some(r) = self.memo.borrow().get(&key) {
            return r.clone();
        }
        let result = self.parse_uncached(&parser, rel, bytes, id).map(Rc::from);
        self.memo.borrow_mut().insert(key, result.clone());
        result
    }

    /// The parts of a file with blob id `id`, if this run or the parse cache already has them;
    /// `None` when the file has to be read and parsed.
    pub fn cached(&self, rel: &str, id: ObjectId) -> Option<Result<Rc<[Part]>, ParseFailure>> {
        let parser = self.map.for_path(rel).clone();
        let key = (cache::parser_key(&parser), id);
        if let Some(r) = self.memo.borrow().get(&key) {
            return Some(r.clone());
        }
        // Reading the file would not help where there is no parser, or it is refused.
        let refused = match &parser {
            Parser::Bytes => Some(ParseFailure::NoParser),
            Parser::Custom(spec) => custom::ensure_allowed(self.repo, spec).err(),
            Parser::Builtin(_) => None,
        };
        let result: Result<Rc<[Part]>, ParseFailure> = match refused {
            Some(failure) => Err(failure),
            None => match cache::Cache::new(self.repo, &parser).get(id) {
                Ok(Some(parts)) => Ok(Rc::from(parts)),
                // Not cached, or an entry that does not read: the file is parsed.
                Ok(None) | Err(_) => return None,
            },
        };
        self.memo.borrow_mut().insert(key, result.clone());
        Some(result)
    }

    fn parse_uncached(
        &self,
        parser: &Parser,
        rel: &str,
        bytes: &[u8],
        id: ObjectId,
    ) -> Result<Vec<Part>, ParseFailure> {
        if let Parser::Bytes = parser {
            return Err(ParseFailure::NoParser);
        }
        if let Parser::Custom(spec) = parser {
            custom::ensure_allowed(self.repo, spec)?;
        }
        let cache = cache::Cache::new(self.repo, parser);
        match cache.get(id) {
            Ok(Some(parts)) => return Ok(parts),
            Ok(None) => {}
            // An unreadable entry is parsed again and rewritten.
            Err(e) => self.problems.borrow_mut().push(e.to_string()),
        }
        let text = std::str::from_utf8(bytes).map_err(|_| ParseFailure::NotUtf8)?;
        let parts = match parser {
            Parser::Bytes => return Err(ParseFailure::NoParser),
            Parser::Builtin(Builtin::Rust) => rust::parts(text)?,
            Parser::Builtin(Builtin::Ecma(dialect)) => ecma::parts(text, *dialect)?,
            Parser::Custom(spec) => custom::parts(self.repo, spec, rel, text)?,
        };
        if let Err(e) = cache.put(id, &parts) {
            self.problems.borrow_mut().push(e.to_string());
        }
        Ok(parts)
    }
}
