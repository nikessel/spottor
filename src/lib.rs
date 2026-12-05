//! spottor keeps a software spec in a controlled language, checks it, and anchors it to the code.
//!
//! The library holds all logic, one module per area; the binary only parses arguments and prints.

// The lints of lints/shared (dev-lints) this crate relies on, each held by a requirement of the DEV
// area: spottor's own check reads this line and that each lint is denied.
#![cfg_attr(
    dylint_lib = "dev_lints",
    deny(
        bogus_allow_reason,
        branch_in_test,
        deser_bypasses_constructor,
        emptiness_refused_at_runtime,
        error_message_branch,
        ignored_test_without_reason,
        lossy_as_conversion,
        public_newtype_field,
        real_sleep_in_test,
        restricted_use,
        silent_error_fallback,
        string_error,
        test_without_assertion,
        unordered_in_output
    )
)]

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
