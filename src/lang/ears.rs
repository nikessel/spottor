//! The pattern of a requirement:
//!
//! ```text
//! [WHERE <feature>,] [WHILE <state>,] [WHEN <event>, | IF <condition>, THEN] <subject> SHALL [NOT] <response>.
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

/// Parse the skeleton of a statement.
pub fn parse(tokens: &[Token<'_>]) -> Result<Shape, ShapeError> {
    let last = match tokens.last() {
        Some(t) if t.is_punct('.') => tokens.len() - 1,
        _ => return Err(ShapeError::NoFullStop),
    };
    if let Some(c) = tokens[..last].iter().find_map(|t| match t.kind {
        TokenKind::Punct(c @ ('.' | '?' | '!' | ';')) => Some(c),
        _ => None,
    }) {
        return Err(ShapeError::NotOneSentence(c));
    }
    let shalls: Vec<usize> = (0..last)
        .filter(|&i| tokens[i].is_keyword(Keyword::Shall))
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
    if let Some(k) = tokens[response.clone()].iter().find_map(|t| match t.kind {
        TokenKind::Keyword(k) if rank(k).is_some() => Some(k),
        _ => None,
    }) {
        return Err(ShapeError::ClauseInResponse(k.text()));
    }
    let keys: Vec<(usize, Keyword)> = (0..shall)
        .filter_map(|i| match tokens[i].kind {
            TokenKind::Keyword(k) if rank(k).is_some() => Some((i, k)),
            _ => None,
        })
        .collect();
    let mut clauses = Vec::new();
    let subject = match keys.first() {
        None => 0..shall,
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
                let end = keys.get(n + 1).map_or(shall, |(next, _)| *next);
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
                        .find(|&i| tokens[i].is_punct(','))
                        .ok_or(ShapeError::Unclosed(k.text()))?;
                    if comma == body.start {
                        return Err(ShapeError::EmptyClause(k.text()));
                    }
                    clauses.push((k, body.start..comma));
                    subject = Some((comma + 1)..body.end);
                } else {
                    let close = body.end.checked_sub(1).filter(|&c| c >= body.start);
                    match close {
                        Some(c) if tokens[c].is_punct(',') && c > body.start => {
                            clauses.push((k, body.start..c));
                        }
                        Some(c) if tokens[c].is_punct(',') => {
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
