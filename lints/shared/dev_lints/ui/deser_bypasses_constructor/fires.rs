//@ aux: serde_derive
//@ aux: serde
use serde::Deserialize;

#[derive(Debug)]
pub struct PortError;

#[derive(Deserialize)]
pub struct Port(u16); // FIRE

impl Port {
    pub fn new(n: u16) -> Result<Self, PortError> {
        if n == 0 { Err(PortError) } else { Ok(Self(n)) }
    }
}

#[derive(Deserialize)]
pub struct Name { // FIRE
    text: String,
}

impl Name {
    pub fn parse(text: &str) -> Option<Name> {
        (!text.is_empty()).then(|| Name { text: text.to_owned() })
    }

    pub fn text(&self) -> &str {
        &self.text
    }
}

// Other `#[serde(..)]` keys do not route through a conversion.
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode { // FIRE
    Fast,
    Slow(u8),
}

impl Mode {
    pub fn slow(level: u8) -> Result<Self, PortError> {
        if level > 9 { Err(PortError) } else { Ok(Self::Slow(level)) }
    }
}
