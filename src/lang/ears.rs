//! The pattern of a requirement:
//!
//! ```text
//! [WHERE <feature>,] [WHILE <state>,] [WHEN <event>, | IF <condition>, THEN] <subject> SHALL [NOT] <response>.
//! ```
//!
//! and the pattern of a need, with the same clauses:
//!
//! ```text
//! [WHERE <feature>,] [WHILE <state>,] [WHEN <event>, | IF <condition>, THEN] <user group> need[s] <subject> [never | not] to <response>.
//! ```
//!
//! Only the skeleton is parsed here; the words inside each part are the lexicon's business.

use std::ops::Range;

use super::token::{Keyword, Token, TokenKind};

/// The parts of a statement, as ranges of its tokens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shape {
    /// Each clause: its keyword and its words (without the closing comma).
    pub clauses: Vec<(Keyword, Range<usize>)>,
    /// The subject.
    pub subject: Range<usize>,
    /// `SHALL NOT`.
    pub negated: bool,
    /// What follows the modal, up to the full stop.
    pub response: Range<usize>,
}

/// The parts of a need, as ranges of its tokens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NeedShape {
    /// Each clause: its keyword and its words (without the closing comma).
    pub clauses: Vec<(Keyword, Range<usize>)>,
    /// The user group that needs.
    pub stakeholder: Range<usize>,
    /// The word `need` or `needs`.
    pub pivot: usize,
    /// What the group needs to act: the product or a system.
    pub subject: Range<usize>,
    /// `never to` or `not to`.
    pub negated: bool,
    /// What follows `to`, up to the full stop.
    pub response: Range<usize>,
}

/// Why a statement does not follow the pattern.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ShapeError {
    /// No full stop at the end.
    #[error("a statement ends with a full stop")]
    NoFullStop,
    /// More than one sentence.
    #[error("a statement is one sentence; this one has a `{0}` before its end")]
    NotOneSentence(char),
    /// No SHALL.
    #[error("a statement says what is obliged with SHALL, and this one has none")]
    NoShall,
    /// More than one SHALL.
    #[error("a statement has one SHALL, and this one has {0}")]
    ManyShall(usize),
    /// Nothing after the modal.
    #[error("nothing follows SHALL: the response is missing")]
    NoResponse,
    /// Nothing before the modal.
    #[error("nothing names who SHALL act: the subject is missing")]
    NoSubject,
    /// Words before the first clause.
    #[error("a statement starts with WHERE, WHILE, WHEN, IF or its subject")]
    Preamble,
    /// A clause out of order or repeated.
    #[error(
        "{0} is out of order: clauses go WHERE, WHILE, then WHEN or IF ... THEN, each at most once"
    )]
    Order(&'static str),
    /// A clause with no words.
    #[error("the {0} clause is empty")]
    EmptyClause(&'static str),
    /// A clause not closed by a comma.
    #[error("the {0} clause does not end with a comma")]
    Unclosed(&'static str),
    /// A clause keyword after SHALL: the condition belongs before the subject.
    #[error(
        "{0} follows SHALL: a clause goes before the subject, as `{0} ..., <subject> SHALL ...`"
    )]
    ClauseInResponse(&'static str),
    /// IF without THEN, or THEN without IF.
    #[error("IF goes with THEN: IF <condition>, THEN <subject> SHALL <response>.")]
    IfThen,
    /// A need with SHALL: a need is not an obligation.
    #[error("a need says what a user group needs, not what SHALL be: it has no SHALL")]
    ShallInNeed,
    /// A need without `need` or `needs`.
    #[error("a need says who needs what with `need` or `needs`, and this one has neither")]
    NoNeed,
    /// Nothing before `need`.
    #[error("nothing names who needs: the user group is missing")]
    NoStakeholder,
    /// No `to` after `need`.
    #[error("a need says what its subject is to do with `to`, and this one has none")]
    NoTo,
    /// Nothing between `need` and `to`.
    #[error("nothing names what is needed to act: the subject is missing")]
    NoNeedSubject,
    /// Nothing after `to`.
    #[error("nothing follows `to`: the response is missing")]
    NoNeedResponse,
    /// A clause keyword after `need`: the condition belongs before the user group.
    #[error(
        "{0} follows the need: a clause goes before the user group, as `{0} ..., <user group> needs ...`"
    )]
    ClauseInNeed(&'static str),
}

fn rank(k: Keyword) -> Option<u8> {
    match k {
        Keyword::Where => Some(0),
        Keyword::While => Some(1),
        Keyword::When | Keyword::If => Some(2),
        Keyword::Then => Some(3),
        _ => None,
    }
}

/// The full stop that ends a one-sentence statement.
fn sentence(tokens: &[Token<'_>]) -> Result<usize, ShapeError> {
    let body = match tokens.split_last() {
        Some((t, body)) if t.is_punct('.') => body,
        _ => return Err(ShapeError::NoFullStop),
    };
    if let Some(c) = body.iter().find_map(|t| match t.kind {
        TokenKind::Punct(c @ ('.' | '?' | '!' | ';')) => Some(c),
        _ => None,
    }) {
        return Err(ShapeError::NotOneSentence(c));
    }
    Ok(body.len())
}

/// The first clause keyword among `range`, if any.
fn clause_in(tokens: &[Token<'_>], range: Range<usize>) -> Option<Keyword> {
    tokens.get(range)?.iter().find_map(|t| match t.kind {
        TokenKind::Keyword(k) if rank(k).is_some() => Some(k),
        _ => None,
    })
}

/// The clauses before `pivot`, and the words between the last clause and `pivot`.
type Lead = (Vec<(Keyword, Range<usize>)>, Range<usize>);

fn lead(tokens: &[Token<'_>], pivot: usize) -> Result<Lead, ShapeError> {
    let keys: Vec<(usize, Keyword)> = tokens
        .iter()
        .take(pivot)
        .enumerate()
        .filter_map(|(i, t)| match t.kind {
            TokenKind::Keyword(k) if rank(k).is_some() => Some((i, k)),
            _ => None,
        })
        .collect();
    let mut clauses = Vec::new();
    let subject = match keys.first() {
        None => 0..pivot,
        Some((first, _)) if *first != 0 => return Err(ShapeError::Preamble),
        Some(_) => {
            let mut prev: Option<Keyword> = None;
            let mut subject = None;
            for (n, &(at, k)) in keys.iter().enumerate() {
                if prev.and_then(rank) >= rank(k) {
                    return Err(ShapeError::Order(k.text()));
                }
                if (k == Keyword::Then) != (prev == Some(Keyword::If)) {
                    return Err(ShapeError::IfThen);
                }
                let end = keys.get(n + 1).map_or(pivot, |(next, _)| *next);
                let body = (at + 1)..end;
                let is_last = n + 1 == keys.len();
                if k == Keyword::Then {
                    subject = Some(body);
                } else if is_last {
                    if k == Keyword::If {
                        return Err(ShapeError::IfThen);
                    }
                    let comma = body
                        .clone()
                        .rev()
                        .find(|&i| tokens.get(i).is_some_and(|t| t.is_punct(',')))
                        .ok_or(ShapeError::Unclosed(k.text()))?;
                    if comma == body.start {
                        return Err(ShapeError::EmptyClause(k.text()));
                    }
                    clauses.push((k, body.start..comma));
                    subject = Some((comma + 1)..body.end);
                } else {
                    let close = body.end.checked_sub(1).filter(|&c| c >= body.start);
                    let comma = |c: usize| tokens.get(c).is_some_and(|t| t.is_punct(','));
                    match close {
                        Some(c) if comma(c) && c > body.start => {
                            clauses.push((k, body.start..c));
                        }
                        Some(c) if comma(c) => {
                            return Err(ShapeError::EmptyClause(k.text()));
                        }
                        Some(_) => return Err(ShapeError::Unclosed(k.text())),
                        None => return Err(ShapeError::EmptyClause(k.text())),
                    }
                }
                prev = Some(k);
            }
            // The loop sets the subject at its last keyword, which exists: `keys` is not empty.
            subject.ok_or(ShapeError::NoSubject)?
        }
    };
    Ok((clauses, subject))
}

/// Parse the skeleton of a statement.
///
/// # Errors
///
/// Fails with the `ShapeError` naming the first way the statement breaks the pattern: not one
/// sentence ending in a full stop, no SHALL or more than one, nothing before or after it, a clause
/// keyword after it, or clauses that are out of order, empty, unclosed or an IF without THEN.
pub fn parse(tokens: &[Token<'_>]) -> Result<Shape, ShapeError> {
    let last = sentence(tokens)?;
    let shalls: Vec<usize> = tokens
        .iter()
        .take(last)
        .enumerate()
        .filter(|(_, t)| t.is_keyword(Keyword::Shall))
        .map(|(i, _)| i)
        .collect();
    let shall = match shalls.as_slice() {
        [] => return Err(ShapeError::NoShall),
        [one] => *one,
        many => return Err(ShapeError::ManyShall(many.len())),
    };
    let negated = tokens
        .get(shall + 1)
        .is_some_and(|t| t.is_keyword(Keyword::Not));
    let response = (shall + 1 + usize::from(negated))..last;
    if response.is_empty() {
        return Err(ShapeError::NoResponse);
    }
    if let Some(k) = clause_in(tokens, response.clone()) {
        return Err(ShapeError::ClauseInResponse(k.text()));
    }
    let (clauses, subject) = lead(tokens, shall)?;
    if subject.is_empty() {
        return Err(ShapeError::NoSubject);
    }
    Ok(Shape {
        clauses,
        subject,
        negated,
        response,
    })
}

/// Parse the skeleton of a need. The verb is the first `need` or `needs` that the clauses
/// before it allow, so a clause may name a need: `WHEN a need changes, an author needs ...`.
///
/// # Errors
///
/// Fails with `ShapeError::ShallInNeed` when the need holds SHALL, `ShapeError::NoNeed` when it has
/// no `need` or `needs`, and otherwise with the `ShapeError` of the last verb tried: no user group,
/// no `to`, nothing between or after them, a clause keyword after the verb, or clauses that break
/// their order.
pub fn parse_need(tokens: &[Token<'_>]) -> Result<NeedShape, ShapeError> {
    let last = sentence(tokens)?;
    if tokens
        .iter()
        .take(last)
        .any(|t| t.is_keyword(Keyword::Shall))
    {
        return Err(ShapeError::ShallInNeed);
    }
    let pivots = tokens
        .iter()
        .take(last)
        .enumerate()
        .filter(|(_, t)| t.kind == TokenKind::Word && matches!(t.text, "need" | "needs"))
        .map(|(i, _)| i);
    let mut error = ShapeError::NoNeed;
    for pivot in pivots {
        match need_at(tokens, pivot, last) {
            Ok(shape) => return Ok(shape),
            Err(e) => error = e,
        }
    }
    Err(error)
}

fn need_at(tokens: &[Token<'_>], pivot: usize, last: usize) -> Result<NeedShape, ShapeError> {
    let (clauses, stakeholder) = lead(tokens, pivot)?;
    if stakeholder.is_empty() {
        return Err(ShapeError::NoStakeholder);
    }
    if let Some(k) = clause_in(tokens, (pivot + 1)..last) {
        return Err(ShapeError::ClauseInNeed(k.text()));
    }
    let to = tokens
        .iter()
        .enumerate()
        .take(last)
        .skip(pivot + 1)
        .find(|(_, t)| t.kind == TokenKind::Word && t.text == "to")
        .map(|(i, _)| i)
        .ok_or(ShapeError::NoTo)?;
    let negated = to > pivot + 1
        && tokens
            .get(to - 1)
            .is_some_and(|t| t.kind == TokenKind::Word && matches!(t.text, "never" | "not"));
    let subject = (pivot + 1)..(to - usize::from(negated));
    if subject.is_empty() {
        return Err(ShapeError::NoNeedSubject);
    }
    let response = (to + 1)..last;
    if response.is_empty() {
        return Err(ShapeError::NoNeedResponse);
    }
    Ok(NeedShape {
        clauses,
        stakeholder,
        pivot,
        subject,
        negated,
        response,
    })
}

#[cfg(test)]
mod tests {
    use super::super::token::tokenize;
    use super::*;

    fn parsed(text: &str) -> Result<(Vec<&'static str>, String), ShapeError> {
        let tokens = tokenize(text);
        let shape = parse(&tokens)?;
        let words = |r: Range<usize>| {
            tokens[r]
                .iter()
                .map(|t| t.text)
                .collect::<Vec<_>>()
                .join(" ")
        };
        Ok((
            shape.clauses.iter().map(|(k, _)| k.text()).collect(),
            words(shape.subject),
        ))
    }

    #[test]
    fn each_legal_pattern_parses_with_its_subject() {
        let ok = [
            ("the tool SHALL act.", vec![], "the tool"),
            ("WHEN a b, the tool SHALL act.", vec!["WHEN"], "the tool"),
            (
                "WHILE a, b, spottor SHALL NOT act.",
                vec!["WHILE"],
                "spottor",
            ),
            ("IF a, THEN the tool SHALL act.", vec!["IF"], "the tool"),
            (
                "WHERE a, WHILE b, IF c, THEN x SHALL act.",
                vec!["WHERE", "WHILE", "IF"],
                "x",
            ),
            ("WHERE a, WHEN c, x SHALL act.", vec!["WHERE", "WHEN"], "x"),
        ];
        for (text, clauses, subject) in ok {
            assert_eq!(parsed(text), Ok((clauses, subject.to_owned())), "{text}");
        }
    }

    fn need(text: &str) -> Result<(Vec<&'static str>, String, String, bool), ShapeError> {
        let tokens = tokenize(text);
        let shape = parse_need(&tokens)?;
        let words = |r: Range<usize>| {
            tokens[r]
                .iter()
                .map(|t| t.text)
                .collect::<Vec<_>>()
                .join(" ")
        };
        Ok((
            shape.clauses.iter().map(|(k, _)| k.text()).collect(),
            words(shape.stakeholder),
            words(shape.subject),
            shape.negated,
        ))
    }

    #[test]
    fn each_legal_need_parses_with_its_group_and_subject() {
        let ok = [
            ("An author needs x to act.", vec![], "An author", "x", false),
            (
                "Users need the tool to act.",
                vec![],
                "Users",
                "the tool",
                false,
            ),
            (
                "An author needs x never to act.",
                vec![],
                "An author",
                "x",
                true,
            ),
            (
                "An author needs x not to act.",
                vec![],
                "An author",
                "x",
                true,
            ),
            (
                "WHEN a need changes, an author needs x to act.",
                vec!["WHEN"],
                "an author",
                "x",
                false,
            ),
            (
                "WHERE a, IF b, THEN users need x to act on each need.",
                vec!["WHERE", "IF"],
                "users",
                "x",
                false,
            ),
        ];
        for (text, clauses, group, subject, negated) in ok {
            assert_eq!(
                need(text),
                Ok((clauses, group.to_owned(), subject.to_owned(), negated)),
                "{text}"
            );
        }
    }

    #[test]
    fn a_need_off_the_pattern_is_refused_with_why() {
        let bad = [
            ("An author needs x to act", ShapeError::NoFullStop),
            ("x SHALL act.", ShapeError::ShallInNeed),
            ("An author needs x SHALL act.", ShapeError::ShallInNeed),
            ("An author wants x to act.", ShapeError::NoNeed),
            ("needs x to act.", ShapeError::NoStakeholder),
            ("An author needs x acting.", ShapeError::NoTo),
            ("An author needs to act.", ShapeError::NoNeedSubject),
            ("An author needs x not to.", ShapeError::NoNeedResponse),
            (
                "An author needs x to act WHEN a b.",
                ShapeError::ClauseInNeed("WHEN"),
            ),
            ("IF a, an author needs x to act.", ShapeError::IfThen),
            ("so WHEN a, users need x to act.", ShapeError::Preamble),
        ];
        for (text, err) in bad {
            assert_eq!(need(text), Err(err), "{text}");
        }
    }

    #[test]
    fn a_statement_off_the_pattern_is_refused_with_why() {
        let bad = [
            ("the tool SHALL act", ShapeError::NoFullStop),
            ("the tool acts.", ShapeError::NoShall),
            (
                "the tool SHALL act. It SHALL go.",
                ShapeError::NotOneSentence('.'),
            ),
            ("x SHALL a and SHALL b.", ShapeError::ManyShall(2)),
            ("the tool SHALL.", ShapeError::NoResponse),
            ("WHEN a, SHALL act.", ShapeError::NoSubject),
            ("so WHEN a, x SHALL act.", ShapeError::Preamble),
            ("WHEN a, WHILE b, x SHALL act.", ShapeError::Order("WHILE")),
            ("WHEN a x SHALL act.", ShapeError::Unclosed("WHEN")),
            ("IF a, x SHALL act.", ShapeError::IfThen),
            (
                "x SHALL report an error WHEN a link is broken.",
                ShapeError::ClauseInResponse("WHEN"),
            ),
            (
                "WHILE a, x SHALL NOT act IF b.",
                ShapeError::ClauseInResponse("IF"),
            ),
            ("WHEN a, THEN x SHALL act.", ShapeError::IfThen),
            (
                "WHERE , WHEN a, x SHALL act.",
                ShapeError::EmptyClause("WHERE"),
            ),
        ];
        for (text, err) in bad {
            assert_eq!(parsed(text), Err(err), "{text}");
        }
    }
}
