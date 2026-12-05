//@ aux: serde_derive
//@ aux: serde
use std::collections::{HashMap, HashSet};
use std::fmt;

use serde::Serialize;

#[derive(Serialize)]
pub struct Report {
    pub counts: HashMap<String, u32>, // FIRE
    pub title: String,
    tags: Vec<HashSet<String>>, // FIRE
}

#[derive(Serialize)]
pub enum Event {
    Seen { ids: Option<HashSet<u64>> }, // FIRE
    Gone(u64),
}

pub struct Summary {
    names: HashSet<String>, // FIRE
}

impl fmt::Display for Summary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for name in &self.names {
            write!(f, "{name} ")?;
        }
        Ok(())
    }
}

pub struct Written {
    values: HashMap<u8, u8>, // FIRE
}

impl serde::ser::Serialize for Written {}

// `#[serde(skip)]` takes it out of `Serialize`, but `Display` still prints the type.
#[derive(Serialize)]
pub struct Both {
    #[serde(skip)]
    cache: HashMap<u8, u8>, // FIRE
}

impl fmt::Display for Both {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.cache.len())
    }
}
