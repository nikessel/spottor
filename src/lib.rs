//! spottor keeps a software spec in a controlled language, checks it, and anchors it to the code.
//!
//! The CLI is the product; the library API is unstable and may change in any release. The
//! library holds all logic, one module per area; the binary only parses arguments and prints.
//!
//! ```sh
//! spottor init --title "My project" --ceiling recommend --work recommend:owner_first
//! spottor guide              # the method, for the agent and for you
//! spottor check              # check the spec and its anchors
//! spottor which src/main.rs  # the items that govern a file
//! ```
//!
//! # Modules
//!
//! - The spec: [`model`] (items, ids, links, grades), [`lang`] (the controlled language) and
//!   [`rel`] (releases).
//! - Reading and writing: [`store`] (the layout on disk), [`parse`] (content files) and
//!   [`write`](mod@write) (the write transaction).
//! - Ties to the code: [`anchor`] (anchors, hashing and drift).
//! - Upkeep: [`review`] (what brings an item back) and [`auto`] (modes, ceilings and the
//!   activity log).
//! - Output: [`diag`] (diagnostics and the check registry), [`view`] (rendered pages),
//!   [`guide`] (the built-in guides) and [`cli`] (the commands).
//!
//! # Feature flags
//!
//! None.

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
