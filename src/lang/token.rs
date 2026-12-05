//! Splitting a text into tokens: words, numbers, code spans, quoted literals, ids, keywords and
//! punctuation. Only words are looked up; the rest are not words of the language.

use crate::model::id::ItemId;

/// An upper-case keyword with a fixed meaning.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Keyword {
    /// A clause on a feature that is present.
    Where,
    /// A clause on a state.
    While,
    /// A clause on an event.
    When,
    /// A clause on an unwanted condition.
    If,
    /// What follows an unwanted condition.
    Then,
    /// The one modal of a statement.
    Shall,
    /// The negation after SHALL.
    Not,
    /// A normative keyword no statement uses.
    Must,
    /// A normative keyword no statement uses.
    Should,
    /// A normative keyword no statement uses.
    May,
    /// A normative keyword no statement uses.
    Required,
    /// A normative keyword no statement uses.
    Recommended,
    /// A normative keyword no statement uses.
    Optional,
}

impl Keyword {
    const ALL: [Keyword; 13] = [
        Keyword::Where,
        Keyword::While,
        Keyword::When,
        Keyword::If,
        Keyword::Then,
        Keyword::Shall,
        Keyword::Not,
        Keyword::Must,
        Keyword::Should,
        Keyword::May,
        Keyword::Required,
        Keyword::Recommended,
        Keyword::Optional,
    ];

    /// The keyword as written: upper case only.
    pub fn text(self) -> &'static str {
        match self {
            Keyword::Where => "WHERE",
            Keyword::While => "WHILE",
            Keyword::When => "WHEN",
            Keyword::If => "IF",
            Keyword::Then => "THEN",
            Keyword::Shall => "SHALL",
            Keyword::Not => "NOT",
            Keyword::Must => "MUST",
            Keyword::Should => "SHOULD",
            Keyword::May => "MAY",
            Keyword::Required => "REQUIRED",
            Keyword::Recommended => "RECOMMENDED",
            Keyword::Optional => "OPTIONAL",
        }
    }

    /// The keyword a word is, if it is one (exact upper case).
    pub fn parse(word: &str) -> Option<Keyword> {
        Keyword::ALL.into_iter().find(|k| k.text() == word)
    }

    /// Whether it says what is obliged: SHALL and the keywords of RFC 2119.
    pub fn is_normative(self) -> bool {
        !matches!(
            self,
            Keyword::Where
                | Keyword::While
                | Keyword::When
                | Keyword::If
                | Keyword::Then
                | Keyword::Not
        )
    }
}

/// What a token is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    /// Letters, digits, `_`, an inner `-`, and an inner apostrophe; starts with a letter.
    Word,
    /// Starts with a digit: `25`, `1.5`, `10,000`, `4w`, `2026-11-25`.
    Number,
    /// A span in backticks.
    Code,
    /// A span in double quotes.
    Quoted,
    /// An item id, such as a need's or a requirement's.
    Id,
    /// An upper-case keyword.
    Keyword(Keyword),
    /// One ASCII punctuation character.
    Punct(char),
    /// One character outside ASCII that is no letter of a word.
    Other(char),
}

/// One token with its text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Token<'a> {
    /// What it is.
    pub kind: TokenKind,
    /// The text, as written (a span keeps its quotes or backticks).
    pub text: &'a str,
}

impl Token<'_> {
    /// Whether it counts towards the length of a statement: all but punctuation.
    pub fn counts(&self) -> bool {
        !matches!(self.kind, TokenKind::Punct(_) | TokenKind::Other(_))
    }

    /// Whether it is this punctuation character.
    pub fn is_punct(&self, c: char) -> bool {
        self.kind == TokenKind::Punct(c)
    }

    /// Whether it is this keyword.
    pub fn is_keyword(&self, k: Keyword) -> bool {
        self.kind == TokenKind::Keyword(k)
    }
}

/// The tokens of a text, in order.
pub fn tokenize(text: &str) -> Vec<Token<'_>> {
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(c) = text[at..].chars().next() {
        let rest = &text[at..];
        let (kind, len) = if c.is_whitespace() {
            (None, c.len_utf8())
        } else if c == '`' {
            match rest[1..].find('`') {
                Some(end) => (Some(TokenKind::Code), end + 2),
                None => (Some(TokenKind::Punct('`')), 1),
            }
        } else if c == '"' {
            match rest[1..].find('"') {
                Some(end) => (Some(TokenKind::Quoted), end + 2),
                None => (Some(TokenKind::Punct('"')), 1),
            }
        } else if c == '\u{201c}' {
            match rest.find('\u{201d}') {
                Some(end) => (Some(TokenKind::Quoted), end + '\u{201d}'.len_utf8()),
                None => (Some(TokenKind::Other(c)), c.len_utf8()),
            }
        } else if c.is_ascii_digit() {
            (Some(TokenKind::Number), number_len(rest))
        } else if c.is_ascii_alphabetic() {
            let len = word_len(rest);
            (Some(word_kind(&rest[..len])), len)
        } else if c.is_ascii() {
            (Some(TokenKind::Punct(c)), 1)
        } else {
            (Some(TokenKind::Other(c)), c.len_utf8())
        };
        if let Some(kind) = kind {
            out.push(Token {
                kind,
                text: &rest[..len],
            });
        }
        at += len;
    }
    out
}

fn word_kind(word: &str) -> TokenKind {
    if let Some(k) = Keyword::parse(word) {
        TokenKind::Keyword(k)
    } else if ItemId::parse(word).is_ok() {
        TokenKind::Id
    } else {
        TokenKind::Word
    }
}

/// Whether the byte at `i` is followed by an ASCII byte that satisfies `f`.
fn next_is(bytes: &[u8], i: usize, f: fn(&u8) -> bool) -> bool {
    bytes.get(i + 1).is_some_and(f)
}

/// Letters, digits and `_`; a `-` or an apostrophe only between two of those.
fn word_len(rest: &str) -> usize {
    let bytes = rest.as_bytes();
    let mut i = 0;
    while let Some(&b) = bytes.get(i) {
        let inner = (b == b'-' && next_is(bytes, i, u8::is_ascii_alphanumeric))
            || (b == b'\'' && next_is(bytes, i, u8::is_ascii_alphabetic));
        if b.is_ascii_alphanumeric() || b == b'_' || inner {
            i += 1;
        } else {
            break;
        }
    }
    i
}

/// Digits and letters; `.`, `,`, `:`, `/` and `-` only when a digit follows.
fn number_len(rest: &str) -> usize {
    let bytes = rest.as_bytes();
    let mut i = 0;
    while let Some(&b) = bytes.get(i) {
        let inner =
            matches!(b, b'.' | b',' | b':' | b'/' | b'-') && next_is(bytes, i, u8::is_ascii_digit);
        if b.is_ascii_alphanumeric() || inner {
            i += 1;
        } else {
            break;
        }
    }
    i
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shape(text: &str) -> Vec<String> {
        tokenize(text)
            .iter()
            .map(|t| match t.kind {
                TokenKind::Word => format!("w:{}", t.text),
                TokenKind::Number => format!("n:{}", t.text),
                TokenKind::Code => format!("c:{}", t.text),
                TokenKind::Quoted => format!("q:{}", t.text),
                TokenKind::Id => format!("id:{}", t.text),
                TokenKind::Keyword(k) => format!("k:{}", k.text()),
                TokenKind::Punct(c) => format!("p:{c}"),
                TokenKind::Other(c) => format!("o:{c}"),
            })
            .collect()
    }

    #[test]
    fn ids_numbers_spans_and_keywords_are_not_words() {
        assert_eq!(
            shape("IF a `x y` and \"a b\" in NEED-901, THEN 10,000 or 1.5 SHALL NOT."),
            [
                "k:IF",
                "w:a",
                "c:`x y`",
                "w:and",
                "q:\"a b\"",
                "w:in",
                "id:NEED-901",
                "p:,",
                "k:THEN",
                "n:10,000",
                "w:or",
                "n:1.5",
                "k:SHALL",
                "k:NOT",
                "p:."
            ]
        );
    }

    #[test]
    fn inner_hyphens_and_apostrophes_stay_in_the_word() {
        assert_eq!(
            shape("the store's non-goal - 'x'"),
            [
                "w:the",
                "w:store's",
                "w:non-goal",
                "p:-",
                "p:'",
                "w:x",
                "p:'"
            ]
        );
    }
}
