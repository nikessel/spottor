//@ aux: serde_derive
//@ aux: serde
//! Ordered containers, hash containers in types that are not written out, and fields serde
//! skips or writes with its own function.
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt;

use serde::{Deserialize, Serialize};

#[derive(Serialize)]
pub struct Report {
    pub counts: BTreeMap<String, u32>,
    tags: Vec<BTreeSet<String>>,
}

// Read in, never written out; `Debug` is not output.
#[derive(Deserialize, Debug)]
pub struct Input {
    pub counts: HashMap<String, u32>,
}

pub struct Index {
    by_name: HashMap<String, usize>,
}

impl Index {
    pub fn get(&self, name: &str) -> Option<usize> {
        self.by_name.get(name).copied()
    }
}

#[derive(Serialize)]
pub struct Cached {
    pub name: String,
    #[serde(skip)]
    seen: HashSet<u64>,
    #[serde(skip_serializing)]
    lookups: HashMap<String, u8>,
    #[serde(serialize_with = "sorted")]
    counts: HashMap<String, u32>,
    #[serde(with = "sorted_module")]
    others: HashMap<String, u32>,
}

pub struct Line {
    pub text: String,
}

impl fmt::Display for Line {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

// A hash container in a function or a local, not a field.
pub fn count(words: &[&str]) -> BTreeMap<String, usize> {
    let mut seen: HashMap<String, usize> = HashMap::new();
    for word in words {
        *seen.entry((*word).to_owned()).or_default() += 1;
    }
    seen.into_iter().collect()
}
