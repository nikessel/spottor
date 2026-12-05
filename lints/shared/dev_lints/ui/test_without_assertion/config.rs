//! With `extra_assertion_prefixes = ["verify_"]`, only `verify_*` helpers assert; the default
//! `assert_`/`check_` prefixes no longer count, but `assert*!` macros still do.
fn verify_positive(n: i32) {
    assert!(n > 0);
}

fn check_positive(n: i32) {
    assert!(n > 0);
}

#[test]
fn configured_helper() {
    verify_positive(1);
}

#[test]
fn default_helper_no_longer_counts() { // FIRE
    check_positive(1);
}

#[test]
fn macro_still_counts() {
    assert!(true);
}
