//! Errors that are propagated, looked at, or `.ok()` feeding `Option` combinators; and `Option`s.
use std::num::ParseIntError;

pub fn propagated(text: &str) -> Result<u16, ParseIntError> {
    let port = text.parse::<u16>()?;
    Ok(port)
}

pub fn looked_at(text: &str, log: &mut Vec<String>) -> u16 {
    text.parse::<u16>().unwrap_or_else(|err| {
        log.push(err.to_string());
        0
    })
}

pub fn ok_into_combinators(text: &str, extra: &str) -> Option<u16> {
    let first = text.parse::<u16>().ok().filter(|n| *n > 0);
    let second = extra.parse::<u16>().ok().and_then(|n| n.checked_add(1));
    let third = text.parse::<u16>().ok().map(|n| n * 2);
    Some(first? + second? + third?)
}

pub fn ok_with_question_mark(text: &str) -> Option<u16> {
    let n = text.parse::<u16>().ok()?;
    Some(n)
}

/// `.ok().unwrap()` and `.ok().expect(..)` panic on the error, they do not fall back (for an
/// error type without `Debug`, in tests say).
pub fn ok_then_panic(text: &str) -> (u16, u16) {
    let a = text.parse::<u16>().ok().unwrap();
    let b = text.parse::<u16>().ok().expect("a port");
    (a, b)
}

pub fn options(o: Option<u16>, words: &[&str]) -> (u16, u16, u16) {
    let a = o.unwrap_or(1);
    let b = words.first().map(|w| w.len()).unwrap_or_default() as u16;
    let c = o.unwrap_or_else(|| 3);
    (a, b, c)
}

pub fn matched(r: Result<u16, ParseIntError>) -> u16 {
    match r {
        Ok(n) => n,
        Err(err) => panic!("{err}"),
    }
}
