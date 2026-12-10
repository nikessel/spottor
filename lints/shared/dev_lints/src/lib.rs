//! `dev_lints`: the lints shared by nikessel's open-source Rust repos, one file per lint.
//!
//! Every lint is declared `Deny`. A repo that relies on one restates the level in each crate root
//! it must cover, `#![cfg_attr(dylint_lib = "dev_lints", deny(<lint>, ..))]`, which spottor
//! anchors and checks. Each lint's doc says what it flags and when an `#[expect(.., reason)]` is
//! acceptable; its fixtures are `ui/<lint>/*.rs`.
//!
//! Every module declares its lint with a `dylint_linting` declaration macro; the `constituent`
//! feature makes each macro emit a plain `register_lints`, which the exported one below calls.
#![feature(rustc_private)]

extern crate rustc_abi;
extern crate rustc_ast;
extern crate rustc_data_structures;
extern crate rustc_errors;
extern crate rustc_hir;
extern crate rustc_lint;
extern crate rustc_middle;
extern crate rustc_session;
extern crate rustc_span;

mod bogus_allow_reason;
mod branch_in_test;
mod call_site_error;
mod call_site_ident;
mod def_paths;
mod deser_bypasses_constructor;
mod emptiness_refused_at_runtime;
mod error_message_branch;
mod ignored_test_without_reason;
mod lossy_as_conversion;
mod non_absolute_path_in_quote;
mod public_newtype_field;
mod quote_tokens;
mod real_sleep_in_test;
mod restricted_use;
mod silent_error_fallback;
mod string_error;
mod test_without_assertion;
mod unordered_in_output;
mod unsafe_in_quote;

dylint_linting::dylint_library!();

/// Registers every lint of the library. The driver calls it once per compilation.
#[unsafe(no_mangle)]
pub fn register_lints(sess: &rustc_session::Session, lint_store: &mut rustc_lint::LintStore) {
    dylint_linting::init_config(sess);
    bogus_allow_reason::register_lints(sess, lint_store);
    branch_in_test::register_lints(sess, lint_store);
    call_site_error::register_lints(sess, lint_store);
    call_site_ident::register_lints(sess, lint_store);
    deser_bypasses_constructor::register_lints(sess, lint_store);
    emptiness_refused_at_runtime::register_lints(sess, lint_store);
    error_message_branch::register_lints(sess, lint_store);
    ignored_test_without_reason::register_lints(sess, lint_store);
    lossy_as_conversion::register_lints(sess, lint_store);
    non_absolute_path_in_quote::register_lints(sess, lint_store);
    public_newtype_field::register_lints(sess, lint_store);
    real_sleep_in_test::register_lints(sess, lint_store);
    restricted_use::register_lints(sess, lint_store);
    silent_error_fallback::register_lints(sess, lint_store);
    string_error::register_lints(sess, lint_store);
    test_without_assertion::register_lints(sess, lint_store);
    unordered_in_output::register_lints(sess, lint_store);
    unsafe_in_quote::register_lints(sess, lint_store);
}
