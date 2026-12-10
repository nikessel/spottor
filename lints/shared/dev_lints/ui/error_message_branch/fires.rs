//@ rustc-flags: --test
use std::error::Error;
use std::fmt;

#[derive(Debug)]
pub struct MyError {
    text: String,
}

impl fmt::Display for MyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

impl Error for MyError {}

impl MyError {
    pub fn message(&self) -> &str {
        &self.text
    }
}

pub fn eq_to_string(e: &MyError) -> bool {
    e.to_string() == "not found" // FIRE
}

pub fn ne_reversed(e: MyError) -> bool {
    "not found" != e.to_string() // FIRE
}

pub fn contains(e: &std::io::Error) -> bool {
    e.to_string().contains("denied") // FIRE
}

pub fn starts_with_lowercased(e: &MyError) -> bool {
    e.to_string().to_lowercase().starts_with("timeout") // FIRE
}

pub fn ends_with_message(e: &MyError) -> bool {
    e.message().ends_with("retry") // FIRE
}

pub fn via_local(e: &MyError) -> u32 {
    let msg = e.to_string();
    if msg.contains("busy") { // FIRE
        1
    } else {
        0
    }
}

pub fn via_format(e: &MyError) -> bool {
    format!("{e}") == "gone" // FIRE
}

pub fn via_format_positional(e: &MyError) -> bool {
    format!("{}", e).eq("gone") // FIRE
}

#[allow(deprecated)]
pub fn via_description(e: &MyError) -> bool {
    e.description() == "x" // FIRE
}

pub fn boxed(e: Box<dyn Error>) -> bool {
    e.to_string() == "boxed" // FIRE
}

pub fn dyn_ref(e: &(dyn Error + 'static)) -> bool {
    e.to_string().as_str() == "dyn" // FIRE
}

pub fn match_on_message(e: &MyError) -> u32 {
    match e.to_string().as_str() { // FIRE
        "not found" => 1,
        _ => 0,
    }
}

pub fn result_branch(r: Result<u32, MyError>) -> u32 {
    match r {
        Ok(n) => n,
        Err(e) if e.to_string() == "retry" => 0, // FIRE
        Err(_) => 1,
    }
}
