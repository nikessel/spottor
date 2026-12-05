//! spottor keeps a software spec in a controlled language, checks it, and anchors it to the code.
//!
//! The library holds all logic, one module per area; the binary only parses arguments and prints.

pub mod anchor;
pub mod auto;
pub mod cli;
pub mod diag;
pub mod guide;
pub mod lang;
pub mod model;
pub mod parse;
pub mod rel;
pub mod review;
pub mod store;
pub mod view;
pub mod write;
