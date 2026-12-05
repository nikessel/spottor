//! Typed errors, `String` in non-error positions, trait impls, closures, private or non-error
//! enums, and an exempted function.
use std::fmt;

#[derive(Debug)]
pub enum ParseError {
    Empty,
    TooLong { length: usize, limit: usize },
    Number(std::num::ParseIntError),
    // A `String` next to other data is the case's context, not the whole error.
    Unknown { name: String, line: usize },
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "parse error")
    }
}

impl std::error::Error for ParseError {}

pub fn typed(text: &str) -> Result<u16, ParseError> {
    text.parse::<u16>().map_err(ParseError::Number)
}

// `String` as the success value, or in an `Option`.
pub fn ok_string(text: &str) -> Result<String, ParseError> {
    Ok(text.to_owned())
}

pub fn maybe(text: &str) -> Option<String> {
    Some(text.to_owned())
}

pub fn nested(text: &str) -> Result<Result<u8, ParseError>, ParseError> {
    Ok(text.parse::<u8>().map_err(ParseError::Number))
}

// A trait-impl method: the trait decides the signature.
pub struct Wrapper(String);

impl TryFrom<&str> for Wrapper {
    type Error = ParseError;
    fn try_from(text: &str) -> Result<Self, ParseError> {
        Ok(Self(text.to_owned()))
    }
}

impl std::str::FromStr for Wrapper {
    type Err = ParseError;
    fn from_str(text: &str) -> Result<Self, ParseError> {
        Ok(Self(text.to_owned()))
    }
}

// Closures are not checked.
pub fn closure() -> usize {
    let check = |text: &str| -> Result<usize, String> { Ok(text.len()) };
    check("x").map_or(0, |n| n)
}

// An enum that is not an error, and a private error enum.
pub enum Message {
    Text(String),
    Empty,
}

#[derive(Debug)]
enum Internal {
    Note(String),
}

impl fmt::Display for Internal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "internal")
    }
}

impl std::error::Error for Internal {}

pub fn internal() -> Option<Internal> {
    Some(Internal::Note(String::new()))
}

// Named in `exempt_fns`.
pub fn value_parser(text: &str) -> Result<u16, String> {
    text.parse::<u16>().map_err(|err| err.to_string())
}
