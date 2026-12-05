//! Every form a text of one scope may write: the spec-wide texts read the built-in words and
//! terms, the spec's terms and the vocabulary; an area's texts read its own terms as well, and
//! never another area's.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use super::builtin;
use crate::model::Spec;
use crate::model::dictionary::{Dictionary, Term, TermKind, TermStatus, Vocabulary};
use crate::model::id::AreaCode;
use crate::model::link::TermName;
use crate::model::revision::Revision;

/// Where a term is defined.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Home<'a> {
    /// Built into spottor.
    Builtin,
    /// The spec's dictionary.
    Spec,
    /// An area's dictionary.
    Area(&'a AreaCode),
}

impl Home<'_> {
    /// Whether the term is in a dictionary of the spec (and so recorded by the items using it).
    pub fn in_spec(self) -> bool {
        !matches!(self, Home::Builtin)
    }
}

/// A term as a text of one scope reads it.
#[derive(Debug, Clone, Copy)]
pub struct TermRef<'a> {
    /// Its name.
    pub name: &'a TermName,
    /// The term.
    pub term: &'a Term,
    /// Where it is defined.
    pub home: Home<'a>,
}

impl TermRef<'_> {
    /// The term's revision.
    pub fn revision(&self) -> Revision {
        self.term.revision()
    }

    /// The replacement, for a deprecated term.
    pub fn replacement(&self) -> Option<&TermName> {
        match &self.term.status {
            TermStatus::Deprecated { replacement } => Some(replacement),
            TermStatus::Approved => None,
        }
    }
}

/// What a form is.
#[derive(Debug, Clone, Copy)]
pub enum Entry<'a> {
    /// A plain word: built in, a subject's name, or of the vocabulary.
    Word,
    /// A form of a term.
    Term(TermRef<'a>),
}

/// The scope a text is read in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope<'a> {
    /// A spec-wide text.
    Spec,
    /// A text of an area.
    Area(&'a AreaCode),
}

/// Every form one scope may write.
#[derive(Debug)]
pub struct Lexicon<'a> {
    words: HashMap<String, Entry<'a>>,
    /// Phrases of more than one word, by their first word, longest first.
    phrases: HashMap<String, Vec<(Vec<String>, Entry<'a>)>>,
    /// Each word of another area's terms, with the areas that define it.
    elsewhere: HashMap<String, BTreeSet<&'a AreaCode>>,
    /// The product's name, in words.
    product: Vec<String>,
    /// The systems a statement may name as its subject, in words.
    systems: BTreeSet<Vec<String>>,
    /// The user groups a need may name, in words without a leading article.
    groups: BTreeSet<Vec<String>>,
}

/// Each form a term may be written in: its name, then its inflections.
pub fn forms(name: &TermName, term: &Term) -> Vec<String> {
    let mut out = vec![name.as_str().to_owned()];
    match &term.kind {
        TermKind::Noun { plural } => out.extend(plural.iter().cloned()),
        TermKind::Verb {
            third,
            past,
            past_participle,
            gerund,
        } => out.extend([third, past, past_participle, gerund].into_iter().cloned()),
        TermKind::Adjective {
            comparative,
            superlative,
        } => out.extend(comparative.iter().chain(superlative.iter()).cloned()),
        TermKind::ProperNoun | TermKind::System => {}
    }
    out
}

fn split(form: &str) -> Vec<String> {
    form.split_whitespace().map(str::to_owned).collect()
}

/// The words of a name of a user group as a need compares them: without a leading `a`, `an` or
/// `the`, and with its first word uncapitalised.
pub fn group_words(words: &[String]) -> Vec<String> {
    let plain = |w: &String| uncapitalised(w).unwrap_or_else(|| w.clone());
    let rest = match words.split_first() {
        Some((first, rest)) if matches!(plain(first).as_str(), "a" | "an" | "the") => rest,
        _ => words,
    };
    let mut out = rest.to_vec();
    if let Some(first) = out.first_mut() {
        *first = plain(first);
    }
    out
}

/// The word with its first letter in lower case, when it is capitalised as at the start of a
/// sentence (`The`, `A`); `None` for a word all in capitals (`JSON`) or already lower case.
pub fn uncapitalised(word: &str) -> Option<String> {
    let mut chars = word.chars();
    let first = chars.next()?;
    let rest = chars.as_str();
    let rest_upper = rest.chars().any(|c| c.is_ascii_uppercase());
    if first.is_ascii_uppercase() && !rest_upper {
        Some(format!("{}{rest}", first.to_ascii_lowercase()))
    } else {
        None
    }
}

impl<'a> Lexicon<'a> {
    /// The lexicon of a scope of `spec`, with the repository's vocabulary if there is one.
    pub fn new(spec: &'a Spec, scope: Scope<'a>, vocabulary: Option<&'a Vocabulary>) -> Self {
        let mut lex = Lexicon {
            words: HashMap::new(),
            phrases: HashMap::new(),
            elsewhere: HashMap::new(),
            product: split(&spec.file.subjects.product),
            systems: BTreeSet::new(),
            groups: BTreeSet::new(),
        };
        for w in vocabulary.iter().flat_map(|v| v.words.iter()) {
            lex.add(w, Entry::Word);
        }
        for w in builtin::FUNCTION_WORDS {
            lex.add(w, Entry::Word);
        }
        lex.add(&spec.file.subjects.product, Entry::Word);
        let own = match scope {
            Scope::Area(code) => spec.areas.get(code).map(|e| &e.area.subjects),
            _ => None,
        };
        for s in spec
            .file
            .subjects
            .systems
            .iter()
            .chain(own.into_iter().flatten())
        {
            lex.add(s, Entry::Word);
            lex.systems.insert(split(s));
        }
        for group in spec.groups.values() {
            if group.core.status.is_retired() {
                continue;
            }
            let words = group_words(&split(&group.core.title));
            lex.add(&words.join(" "), Entry::Word);
            lex.groups.insert(words);
        }
        lex.terms(builtin::terms(), Home::Builtin);
        lex.terms(&spec.dictionary, Home::Spec);
        if let Scope::Area(code) = scope
            && let Some((code, entry)) = spec.areas.get_key_value(code)
        {
            lex.terms(&entry.dictionary, Home::Area(code));
        }
        for (code, entry) in &spec.areas {
            if scope == Scope::Area(code) {
                continue;
            }
            for (name, term) in &entry.dictionary {
                for form in forms(name, term) {
                    for word in form.split_whitespace() {
                        lex.elsewhere
                            .entry(word.to_owned())
                            .or_default()
                            .insert(code);
                    }
                }
            }
        }
        for list in lex.phrases.values_mut() {
            list.sort_by_key(|(words, _)| std::cmp::Reverse(words.len()));
        }
        lex
    }

    fn terms(&mut self, dictionary: &'a Dictionary, home: Home<'a>) {
        for (name, term) in dictionary {
            let entry = Entry::Term(TermRef { name, term, home });
            for form in forms(name, term) {
                self.add(&form, entry);
            }
            if term.kind == TermKind::System {
                self.systems.insert(split(name.as_str()));
            }
        }
    }

    /// Add a form; a later entry replaces an earlier one (a term wins over a plain word, a
    /// nearer dictionary over a farther one).
    fn add(&mut self, form: &str, entry: Entry<'a>) {
        let words = split(form);
        match words.as_slice() {
            [] => {}
            [one] => {
                self.words.insert(one.clone(), entry);
            }
            [first, ..] => {
                let list = self.phrases.entry(first.clone()).or_default();
                list.retain(|(w, _)| *w != words);
                list.push((words, entry));
            }
        }
    }

    /// The entry of one word: as written, then uncapitalised, then without a possessive `'s`.
    pub fn word(&self, word: &str) -> Option<Entry<'a>> {
        let base = word
            .strip_suffix("'s")
            .or_else(|| word.strip_suffix('\''))
            .filter(|b| !b.is_empty());
        [Some(word), base]
            .into_iter()
            .flatten()
            .find_map(|w| {
                self.words
                    .get(w)
                    .or_else(|| uncapitalised(w).and_then(|l| self.words.get(&l)))
            })
            .copied()
    }

    /// The longest phrase that starts with `first` and continues with `next`; how many words it
    /// takes, and its entry.
    pub fn phrase(&self, first: &str, next: &[&str]) -> Option<(usize, Entry<'a>)> {
        let list = self
            .phrases
            .get(first)
            .or_else(|| uncapitalised(first).and_then(|l| self.phrases.get(&l)))?;
        list.iter().find_map(|(words, entry)| {
            let (_, tail) = words.split_first()?;
            let matches = tail.len() <= next.len() && tail.iter().zip(next).all(|(a, b)| a == b);
            matches.then_some((words.len(), *entry))
        })
    }

    /// The areas whose terms hold this word, when this scope does not read them.
    pub fn elsewhere(&self, word: &str) -> Option<&BTreeSet<&'a AreaCode>> {
        self.elsewhere
            .get(word)
            .or_else(|| uncapitalised(word).and_then(|l| self.elsewhere.get(&l)))
    }

    /// The product's name, in words.
    pub fn product(&self) -> &[String] {
        &self.product
    }

    /// Whether these words name a system the spec declares.
    pub fn is_system(&self, words: &[String]) -> bool {
        self.systems.contains(words)
    }

    /// Whether these words, compared as [`group_words`] does, name a user group the spec declares.
    pub fn is_group(&self, words: &[String]) -> bool {
        self.groups.contains(&group_words(words))
    }

    /// The user groups a need may name, for messages.
    pub fn groups(&self) -> impl Iterator<Item = String> + '_ {
        self.groups.iter().map(|w| w.join(" "))
    }

    /// The systems a statement may name, for messages.
    pub fn systems(&self) -> impl Iterator<Item = String> + '_ {
        self.systems.iter().map(|w| w.join(" "))
    }
}

/// The term a name resolves to in a scope: the area's own, then the spec's, then the built-in.
pub fn resolve<'a>(spec: &'a Spec, scope: Scope<'_>, name: &TermName) -> Option<TermRef<'a>> {
    let area = match scope {
        Scope::Area(code) => spec
            .areas
            .get_key_value(code)
            .and_then(|(code, e)| e.dictionary.get_key_value(name).map(|t| (code, t))),
        Scope::Spec => None,
    };
    if let Some((code, (name, term))) = area {
        return Some(TermRef {
            name,
            term,
            home: Home::Area(code),
        });
    }
    let found: Option<(&TermName, &Term, Home<'a>)> = spec
        .dictionary
        .get_key_value(name)
        .map(|(n, t)| (n, t, Home::Spec))
        .or_else(|| {
            builtin::terms()
                .get_key_value(name)
                .map(|(n, t)| (n, t, Home::Builtin))
        });
    found.map(|(name, term, home)| TermRef { name, term, home })
}

/// The scope of an item: its area's, or the spec's for a spec-wide item.
pub fn scope_of(area: Option<&AreaCode>) -> Scope<'_> {
    match area {
        Some(code) => Scope::Area(code),
        None => Scope::Spec,
    }
}

/// The lexicons of every scope of a spec, built once per check.
#[derive(Debug)]
pub struct Lexicons<'a> {
    spec: Lexicon<'a>,
    areas: BTreeMap<&'a AreaCode, Lexicon<'a>>,
}

impl<'a> Lexicons<'a> {
    /// Build the lexicon of the spec-wide texts and of each area.
    pub fn new(spec: &'a Spec, vocabulary: Option<&'a Vocabulary>) -> Self {
        Lexicons {
            spec: Lexicon::new(spec, Scope::Spec, vocabulary),
            areas: spec
                .areas
                .keys()
                .map(|code| (code, Lexicon::new(spec, Scope::Area(code), vocabulary)))
                .collect(),
        }
    }

    /// The lexicon of an area, or the spec-wide one (also for an area that does not exist).
    pub fn of(&self, area: Option<&AreaCode>) -> &Lexicon<'a> {
        area.and_then(|a| self.areas.get(a)).unwrap_or(&self.spec)
    }
}
