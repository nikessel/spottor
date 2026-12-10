//! Helpers shared by the lints in `dev_lints`. Built against stock clippy_utils.
#![feature(rustc_private)]

extern crate rustc_ast;
extern crate rustc_hir;
extern crate rustc_middle;
extern crate rustc_span;

pub mod test_attr;
pub mod test_code;
