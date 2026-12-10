//@ aux: serde_derive
//@ aux: serde
//! Deserializing through a conversion, hand-written impls, constructors that refuse nothing,
//! methods taking `self`, and checking constructors on types that do not deserialize.
use serde::{Deserialize, Serialize};

#[derive(Debug)]
pub struct PortError;

#[derive(Deserialize)]
#[serde(try_from = "u16")]
pub struct Port(u16);

impl Port {
    pub fn new(n: u16) -> Result<Self, PortError> {
        if n == 0 { Err(PortError) } else { Ok(Self(n)) }
    }
}

impl TryFrom<u16> for Port {
    type Error = PortError;
    fn try_from(n: u16) -> Result<Self, PortError> {
        Self::new(n)
    }
}

#[derive(Deserialize)]
#[serde(from = "String")]
pub struct Label(String);

impl Label {
    pub fn checked(text: String) -> Option<Self> {
        (!text.is_empty()).then_some(Self(text))
    }
}

impl From<String> for Label {
    fn from(text: String) -> Self {
        Self(text)
    }
}

// A hand-written impl decides itself how to build the value.
pub struct Checked(u8);

impl Checked {
    pub fn new(n: u8) -> Option<Self> {
        (n < 10).then_some(Self(n))
    }
}

impl<'de> serde::Deserialize<'de> for Checked {}

// Constructors that refuse nothing, and methods taking `self`.
#[derive(Deserialize, Serialize)]
pub struct Point {
    x: i32,
    y: i32,
}

impl Point {
    pub fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    pub fn moved(self, dx: i32) -> Option<Self> {
        Some(Self { x: self.x.checked_add(dx)?, y: self.y })
    }

    pub fn origin() -> Result<Point, std::convert::Infallible> {
        Ok(Self::new(0, 0))
    }

    pub fn other() -> Option<u8> {
        None
    }
}

// Checking constructor, but only serialized.
#[derive(Serialize)]
pub struct Out(u8);

impl Out {
    pub fn new(n: u8) -> Option<Self> {
        (n > 0).then_some(Self(n))
    }
}
