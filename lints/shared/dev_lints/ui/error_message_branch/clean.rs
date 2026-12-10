//@ rustc-flags: --test
use std::error::Error;
use std::fmt;
use std::io::ErrorKind;

#[derive(Debug)]
pub enum MyError {
    NotFound,
    Other(String),
}

impl fmt::Display for MyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MyError::NotFound => f.write_str("not found"),
            MyError::Other(text) => f.write_str(text),
        }
    }
}

impl Error for MyError {}

pub struct Name(pub String);

impl fmt::Display for Name {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

// Matching on error kinds and variants.
pub fn kind(e: &std::io::Error) -> bool {
    e.kind() == ErrorKind::NotFound
}

pub fn variant(e: &MyError) -> bool {
    matches!(e, MyError::NotFound)
}

// `to_string()` and `format!` on non-error types.
pub fn name_eq(n: &Name, id: u32) -> bool {
    n.to_string() == "root" || id.to_string().starts_with('1') || format!("{n}") == "x"
}

// Showing a message without branching on it.
pub fn log_line(e: &MyError) -> String {
    let msg = e.to_string();
    format!("error: {msg}")
}

pub fn message_len(e: &MyError) -> usize {
    e.to_string().len()
}

// A mutable local is not followed.
pub fn reassigned(e: &MyError) -> bool {
    let mut text = e.to_string();
    text = text.replace("x", "y");
    text == "y"
}

// Debug output is not the message.
pub fn debug_eq(e: &MyError) -> bool {
    format!("{e:?}") == "NotFound"
}

#[test]
fn message_in_test() {
    let e = MyError::Other("boom".into());
    assert_eq!(e.to_string(), "boom");
    assert!(e.to_string().contains("boo"));
    if e.to_string() == "boom" {
        assert!(true);
    }
}

#[cfg(test)]
mod tests {
    use super::MyError;

    fn helper(e: &MyError) -> bool {
        e.to_string().starts_with("not")
    }

    #[test]
    fn uses_helper() {
        assert!(helper(&MyError::NotFound));
    }
}
