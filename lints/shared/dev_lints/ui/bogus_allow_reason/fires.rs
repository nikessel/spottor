#![allow(unused, reason = "TODO")] // FIRE

#[allow(dead_code, reason = "")] // FIRE
fn empty() {}

#[allow(dead_code, reason = "   ")] // FIRE
fn blank() {}

#[expect(dead_code, reason = "todo")] // FIRE
fn todo() {}

#[expect(dead_code, reason = "FIXME.")] // FIRE
fn fixme() {}

#[allow(dead_code, reason = "  Needed ")] // FIRE
fn needed() {}

#[allow(dead_code, reason = "false positive")] // FIRE
fn false_positive() {}

#[allow(dead_code, reason = "On purpose!")] // FIRE
fn on_purpose() {}

#[allow(dead_code, reason = "intentional")] // FIRE
fn intentional() {}

#[allow(dead_code, reason = "n/a")] // FIRE
fn not_applicable() {}

#[allow(dead_code, reason = "dead code")] // FIRE
fn own_name_spaced() {}

#[allow(clippy::needless_return, reason = "needless-return")] // FIRE
fn own_name_dashed() {}

#[allow(clippy::needless_return, reason = "clippy::needless_return")] // FIRE
fn own_name_prefixed() {}

#[allow(dead_code, unused_variables, reason = "Unused Variables")] // FIRE
fn second_lint_name() {}

#[cfg_attr(test, allow(dead_code, reason = "temp"))] // FIRE
fn cfg_attr_form() {}

#[cfg_attr(any(), expect(dead_code, reason = "hack"))] // FIRE
fn cfg_attr_false_predicate() {}

#[cfg_attr(all(), cfg_attr(all(), allow(dead_code, reason = "ok")))] // FIRE
fn nested_cfg_attr() {}

pub fn on_statement() {
    #[allow(unused_variables, reason = "fine")] // FIRE
    let x = 1;
}

mod inner {
    #![expect(dead_code, reason = "because")] // FIRE
    fn f() {}
}
