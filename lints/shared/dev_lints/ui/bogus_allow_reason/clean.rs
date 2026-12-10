#![allow(unused, reason = "the fixture exercises shapes, not uses")]

#[allow(dead_code, reason = "called from the build script only")]
fn real_reason() {}

#[expect(dead_code, reason = "the todo list is user data, not a placeholder")]
fn contains_todo() {}

#[allow(dead_code, reason = "needed by the FFI layer, which links it by name")]
fn starts_with_placeholder() {}

#[allow(dead_code, reason = "dead code kept for the next migration")]
fn contains_lint_name() {}

// No reason: another lint's job.
#[allow(dead_code)]
fn no_reason() {}

// `warn`/`deny` reasons are not this lint's business.
#[warn(dead_code, reason = "todo")]
fn warn_reason() {}

#[cfg_attr(test, allow(dead_code, reason = "only the tests call it"))]
fn cfg_attr_real_reason() {}

// Not an allow: a `reason` key elsewhere.
#[doc = "todo"]
fn doc_attr() {}
