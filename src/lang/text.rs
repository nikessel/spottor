//! Checking one text against the language of its scope.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use super::builtin::{MODAL_WORDS, VAGUE_WORDS};
use super::ears::{self, NeedShape};
use super::lexicon::{Entry, Lexicon, TermRef, uncapitalised};
use super::token::{Keyword, Token, TokenKind, tokenize};
use crate::diag::Code;
use crate::model::link::TermName;

/// How strictly a text is checked, by what it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum TextKind {
    /// A requirement's statement: every word, the length, the pattern and its subject.
    Requirement,
    /// A need's statement: every word, the length, the pattern of a need, its user group and its
    /// subject.
    Need,
    /// A ruling: every word and the length of each sentence.
    Ruling,
    /// Another statement (a non-goal's, an assumption's): as a ruling, and no modal or vague word.
    Statement,
    /// A term's definition: every word.
    Definition,
    /// Prose (titles, context, options): only deprecated terms and normative keywords.
    Prose,
}

impl TextKind {
    fn is_statement(self) -> bool {
        matches!(self, TextKind::Requirement | TextKind::Need)
    }

    /// Whether the text makes a claim, so a modal or vague word in it is reported.
    fn claims(self) -> bool {
        matches!(
            self,
            TextKind::Requirement | TextKind::Need | TextKind::Statement
        )
    }

    fn controls_words(self) -> bool {
        self != TextKind::Prose
    }
}

/// One finding about one text.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Finding {
    /// Its code.
    pub code: Code,
    /// What was found, one sentence.
    pub message: String,
    /// What to do.
    pub help: Option<String>,
}

/// What checking a text found, and the terms it uses.
#[derive(Debug, Default)]
pub struct Analysis<'a> {
    /// The findings, each once.
    pub findings: BTreeSet<Finding>,
    /// The terms the text uses, by name.
    pub terms: BTreeMap<TermName, TermRef<'a>>,
}

/// The limits a text is held to.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    /// The most words in a statement, or in a sentence of a ruling.
    pub(crate) word_limit: usize,
}

struct Scan<'l, 'a, 't> {
    lexicon: &'l Lexicon<'a>,
    tokens: &'t [Token<'t>],
    kind: TextKind,
    /// Tokens that belong to a phrase of a term, after its first word.
    in_phrase: BTreeSet<usize>,
    /// The verb `need` or `needs` of a need, which is grammar and not a use of a term.
    pivot: Option<usize>,
    out: Analysis<'a>,
}

/// Check `text` read in `lexicon`.
pub fn analyse<'a>(
    lexicon: &Lexicon<'a>,
    limits: Limits,
    text: &str,
    kind: TextKind,
) -> Analysis<'a> {
    let tokens = tokenize(text);
    let mut scan = Scan {
        lexicon,
        tokens: &tokens,
        kind,
        in_phrase: BTreeSet::new(),
        pivot: None,
        out: Analysis::default(),
    };
    let need = (kind == TextKind::Need).then(|| ears::parse_need(&tokens));
    scan.pivot = need.as_ref().and_then(|n| n.as_ref().ok()).map(|n| n.pivot);
    scan.keywords();
    scan.words();
    if kind.is_statement() {
        scan.length(limits);
        match need {
            Some(need) => scan.need(need),
            None => scan.statement(),
        }
    } else if matches!(kind, TextKind::Ruling | TextKind::Statement) {
        scan.sentences(limits);
    }
    scan.out
}

impl<'a> Scan<'_, 'a, '_> {
    fn add(&mut self, code: Code, message: String, help: impl Into<String>) {
        self.out.findings.insert(Finding {
            code,
            message,
            help: Some(help.into()),
        });
    }

    fn keywords(&mut self) {
        for t in self.tokens {
            let TokenKind::Keyword(k) = t.kind else {
                continue;
            };
            if !k.is_normative() {
                continue;
            }
            if self.kind.is_statement() {
                if k != Keyword::Shall {
                    self.add(
                        Code::ModalWord,
                        format!("`{}` is a modal word; a statement says what is obliged with SHALL alone", k.text()),
                        "write SHALL or SHALL NOT, and put a preference in the context",
                    );
                }
            } else {
                self.add(
                    Code::NormativeInProse,
                    format!(
                        "`{}` is a normative keyword, and only a statement says what SHALL be",
                        k.text()
                    ),
                    "write it in lower case, or move the obligation into a requirement",
                );
            }
        }
    }

    fn words(&mut self) {
        let mut i = 0;
        while let Some(t) = self.tokens.get(i) {
            i += match t.kind {
                TokenKind::Word if self.pivot == Some(i) => 1,
                TokenKind::Word => self.word(i, t.text),
                _ => 1,
            };
        }
    }

    /// Check the word `text` at `i`, or the longest phrase of a term that starts there; returns
    /// how many tokens it took.
    fn word(&mut self, i: usize, text: &str) -> usize {
        let next: Vec<&str> = self
            .tokens
            .iter()
            .skip(i + 1)
            .take_while(|t| t.kind == TokenKind::Word)
            .map(|t| t.text)
            .collect();
        if let Some((len, entry)) = self.lexicon.phrase(text, &next) {
            self.in_phrase.extend(i + 1..i + len);
            self.entry(entry);
            return len;
        }
        let lower = uncapitalised(text);
        let plain = lower.as_deref().unwrap_or(text);
        if self.kind.claims() {
            if MODAL_WORDS.contains(&plain) {
                self.add(
                    Code::ModalWord,
                    format!("`{text}` is a modal word; a statement says what is obliged with SHALL alone"),
                    "say what the subject SHALL do, or what is true, without the modal",
                );
            }
            if VAGUE_WORDS.contains(&plain) {
                self.add(
                    Code::VagueWord,
                    format!("`{text}` is vague: it says less than it seems to"),
                    "say what it means, with a measure where there is one",
                );
            }
        }
        match self.lexicon.word(text) {
            Some(entry) => self.entry(entry),
            None if text.contains('-') => {
                // A compound is known when each of its parts is: `read-only`, `per-item`.
                for part in text.split('-') {
                    match self.lexicon.word(part) {
                        Some(entry) => self.entry(entry),
                        None => self.unknown(part),
                    }
                }
            }
            None => self.unknown(text),
        }
        1
    }

    fn entry(&mut self, entry: Entry<'a>) {
        let Entry::Term(term) = entry else {
            return;
        };
        if let Some(r) = term.replacement() {
            self.add(
                Code::DeprecatedTerm,
                format!("`{}` is deprecated; use `{r}` instead", term.name),
                format!("write `{r}`"),
            );
        }
        self.out.terms.insert(term.name.clone(), term);
    }

    fn unknown(&mut self, word: &str) {
        if !self.kind.controls_words() {
            return;
        }
        match self.lexicon.elsewhere(word) {
            Some(areas) => {
                let areas: Vec<String> = areas.iter().map(|a| a.to_string()).collect();
                let areas = areas.join(", ");
                self.add(
                    Code::TermOfAnotherArea,
                    format!("`{word}` is a term only area {areas} defines, and this text does not read it"),
                    "define it in this area or in the spec's dictionary, or say it in words this text reads",
                );
            }
            None => self.add(
                Code::UnknownWord,
                format!("`{word}` is in no dictionary and no vocabulary"),
                format!("use a known word, define it with `spottor term add {word}`, or add a plain word with `spottor word add {word}`"),
            ),
        }
    }

    fn count(tokens: &[Token<'_>]) -> usize {
        tokens.iter().filter(|t| t.counts()).count()
    }

    fn length(&mut self, limits: Limits) {
        let n = Self::count(self.tokens);
        if n > limits.word_limit {
            self.add(
                Code::TooManyWords,
                format!(
                    "the statement has {n} words; the spec allows {}",
                    limits.word_limit
                ),
                "split it into two, or say it in fewer words",
            );
        }
    }

    fn statement(&mut self) {
        match ears::parse(self.tokens) {
            Ok(shape) => {
                self.subject(shape.subject.clone());
                self.acts(shape.response.clone());
            }
            Err(e) => self.add(
                Code::NotRequirementPattern,
                format!("{e}"),
                "write [WHERE <feature>,] [WHILE <state>,] [WHEN <event>, | IF <condition>, THEN] <subject> SHALL [NOT] <response>.",
            ),
        }
    }

    fn need(&mut self, need: Result<NeedShape, ears::ShapeError>) {
        match need {
            Ok(shape) => {
                self.stakeholder(shape.stakeholder.clone());
                self.subject(shape.subject.clone());
                self.acts(shape.response.clone());
            }
            Err(e) => self.add(
                Code::NotNeedPattern,
                format!("{e}"),
                "write [WHERE <feature>,] [WHILE <state>,] [WHEN <event>, | IF <condition>, THEN] <user group> needs <subject> [never | not] to <response>.",
            ),
        }
    }

    fn stakeholder(&mut self, range: Range<usize>) {
        let Some(tokens) = self.tokens.get(range) else {
            return;
        };
        let words: Option<Vec<String>> = tokens
            .iter()
            .map(|t| {
                matches!(t.kind, TokenKind::Word | TokenKind::Number).then(|| t.text.to_owned())
            })
            .collect();
        if words.is_some_and(|w| self.lexicon.is_group(&w)) {
            return;
        }
        let shown = tokens.iter().map(|t| t.text).collect::<Vec<_>>().join(" ");
        let groups: Vec<String> = self.lexicon.groups().collect();
        let help = if groups.is_empty() {
            "declare the group with `spottor new group`".to_owned()
        } else {
            format!(
                "name one of: {}, with `a`, `an` or `the` before it as reads best; or declare the group with `spottor new group`",
                groups.join(", ")
            )
        };
        self.add(
            Code::UndeclaredStakeholder,
            format!("`{shown}` is not a user group the spec declares"),
            help,
        );
    }

    fn subject(&mut self, range: Range<usize>) {
        let Some(tokens) = self.tokens.get(range) else {
            return;
        };
        let shown = tokens.iter().map(|t| t.text).collect::<Vec<_>>().join(" ");
        let mut words: Vec<String> = Vec::new();
        for t in tokens {
            if t.kind != TokenKind::Word {
                words.clear();
                break;
            }
            words.push(t.text.to_owned());
        }
        if let Some(first) = words.first_mut()
            && let Some(lower) = uncapitalised(first)
            && lower == "the"
        {
            *first = lower;
        }
        let product = self.lexicon.product();
        let is_product = |w: &[String]| {
            w.len() == product.len()
                && w.iter()
                    .zip(product)
                    .all(|(a, b)| a == b || uncapitalised(a).as_deref() == Some(b.as_str()))
        };
        let (the, rest) = match words.split_first() {
            Some((first, rest)) if first == "the" => (true, rest),
            _ => (false, words.as_slice()),
        };
        let declared = if !the && is_product(rest) {
            Some(true)
        } else if the && self.lexicon.is_system(rest) {
            Some(false)
        } else {
            None
        };
        let product_name = product.join(" ");
        match declared {
            Some(_) => {}
            None if the && is_product(rest) => self.add(
                Code::UndeclaredSubject,
                format!("`{shown}`: the product is named by its name alone"),
                match self.kind {
                    TextKind::Need => format!("write `{product_name}`"),
                    _ => format!("write `{product_name} SHALL`"),
                },
            ),
            None => {
                let systems: Vec<String> =
                    self.lexicon.systems().map(|s| format!("the {s}")).collect();
                let mut known = vec![product_name];
                known.extend(systems);
                self.add(
                    Code::UndeclaredSubject,
                    format!("`{shown}` is not a subject the spec declares"),
                    format!(
                        "name one of: {}; or declare a system in `spec.json` (`subjects.systems`), in the `area.json` of the requirement's area (`subjects`), or as a term of kind system",
                        known.join(", ")
                    ),
                );
            }
        }
    }

    fn acts(&mut self, mut response: Range<usize>) {
        let joined = response.find_map(|i| {
            let t = self.tokens.get(i)?;
            let joins = t.kind == TokenKind::Word
                && !self.in_phrase.contains(&i)
                && matches!(t.text, "and" | "or");
            joins.then_some(t.text)
        });
        if let Some(word) = joined {
            self.add(
                Code::JoinedActs,
                format!("the response joins acts with `{word}`"),
                "split it into one requirement for each act, or allow this code on the item with the reason",
            );
        }
    }

    fn sentences(&mut self, limits: Limits) {
        for (n, sentence) in self
            .tokens
            .split(|t| matches!(t.kind, TokenKind::Punct('.' | '?' | '!')))
            .enumerate()
        {
            let words = Self::count(sentence);
            if words > limits.word_limit {
                self.add(
                    Code::TooManyWords,
                    format!(
                        "sentence {} has {words} words; the spec allows {}",
                        n + 1,
                        limits.word_limit
                    ),
                    "split the sentence, or say it in fewer words",
                );
            }
        }
    }
}
