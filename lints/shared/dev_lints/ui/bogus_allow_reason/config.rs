//! With `extra_placeholders = ["WIP", "see above"]`, those are placeholders too.
#[allow(dead_code, reason = "wip")] // FIRE
fn wip() {}

#[allow(dead_code, reason = "See above.")] // FIRE
fn see_above() {}

#[allow(dead_code, reason = "todo")] // FIRE
fn builtin_still_applies() {}

#[allow(dead_code, reason = "wip branch of the parser, kept for the bench")]
fn longer() {}
