use std::fmt;

pub fn parse_port(text: &str) -> Result<u16, String> { // FIRE
    text.parse::<u16>().map_err(|err| err.to_string())
}

type Text = String;

fn private_alias(text: &str) -> Result<(), Text> { // FIRE
    if text.is_empty() { Err("empty".into()) } else { Ok(()) }
}

pub struct Reader;

impl Reader {
    pub fn read(&self) -> Result<Vec<u8>, String> { // FIRE
        Ok(Vec::new())
    }
}

pub trait Load {
    fn load(&self) -> Result<(), String>; // FIRE
}

#[derive(Debug)]
pub enum ConfigError {
    Parse(String), // FIRE
    Missing { message: String }, // FIRE
    Port(u16),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "config error")
    }
}

impl std::error::Error for ConfigError {}

pub fn uses() -> Result<(), Text> { // FIRE
    private_alias("x")
}
