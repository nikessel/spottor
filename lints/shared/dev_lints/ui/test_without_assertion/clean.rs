//@ aux: tokio_macros
//@ aux: tokio
//@ aux: rstest
//@ aux: insta
//@ aux: trybuild
use rstest::rstest;

fn parse(s: &str) -> Result<u32, std::num::ParseIntError> {
    s.parse()
}

fn assert_valid(n: u32) {
    assert!(n > 0);
}

fn check_round_trip(n: u32) {
    assert_eq!(parse(&n.to_string()), Ok(n));
}

struct Output;

impl Output {
    fn assert(&self) -> &Self {
        self
    }

    fn assert_success(&self) {}
}

#[test]
fn asserts() {
    assert!(parse("1").is_ok());
}

#[test]
fn asserts_eq() {
    assert_eq!(parse("1"), Ok(1));
}

#[test]
fn asserts_ne() {
    assert_ne!(parse("1"), Ok(2));
}

#[test]
fn debug_asserts() {
    debug_assert!(parse("1").is_ok());
    debug_assert_eq!(parse("1"), Ok(1));
}

#[test]
fn asserts_matches() {
    assert!(matches!(parse("x"), Err(_)));
}

#[test]
fn std_path_assert() {
    std::assert_eq!(parse("1"), Ok(1));
}

#[test]
fn helper_assertion() {
    assert_valid(parse("1").unwrap());
}

#[test]
fn helper_check() {
    check_round_trip(7);
}

#[test]
fn helper_method_assertion() {
    Output.assert_success();
}

#[test]
fn assert_cmd_style() {
    Output.assert();
}

#[test]
fn insta_snapshot() {
    insta::assert_snapshot!(parse("1").unwrap().to_string());
}

#[test]
fn insta_debug_snapshot() {
    insta::assert_debug_snapshot!(parse("1"));
}

#[test]
fn trybuild_compile_fail() {
    let t = trybuild::TestCases::new();
    t.compile_fail("tests/ui/*.rs");
}

#[test]
fn trybuild_pass() {
    trybuild::TestCases::new().pass("tests/pass/*.rs");
}

#[test]
#[should_panic(expected = "invalid digit")]
fn should_panic() {
    parse("x").unwrap();
}

#[test]
fn assertion_in_closure() {
    ["1", "2"].iter().for_each(|s| assert!(parse(s).is_ok()));
}

#[test]
fn assertion_inside_another_macro() {
    let v = vec![{ assert!(parse("1").is_ok()); 1 }];
    let _ = v;
}

#[test]
fn question_mark_with_assertion() -> Result<(), std::num::ParseIntError> {
    assert_eq!(parse("1")?, 1);
    Ok(())
}

#[tokio::test]
async fn async_asserts() {
    assert_eq!(parse("1"), Ok(1));
}

#[rstest]
#[case("1", 1)]
#[case("2", 2)]
fn rstest_asserts(#[case] input: &str, #[case] expected: u32) {
    assert_eq!(parse(input), Ok(expected));
}

// Not a test: helpers need not assert.
pub fn helper() {
    let _ = parse("1");
}

#[cfg(test)]
mod tests {
    #[test]
    fn in_test_module() {
        assert_eq!(1 + 1, 2);
    }
}
