//@ aux: tokio_macros
//@ aux: tokio
//@ aux: rstest
use rstest::rstest;

fn parse(s: &str) -> Result<u32, std::num::ParseIntError> {
    s.parse()
}

// A helper outside the test may branch.
fn expect_number(s: &str) -> u32 {
    match parse(s) {
        Ok(n) => n,
        Err(_) => 0,
    }
}

#[rstest]
#[case("1", 1)]
#[case("2", 2)]
fn rstest_cases(#[case] input: &str, #[case] expected: u32) {
    assert_eq!(parse(input), Ok(expected));
}

#[test]
fn let_else_panics() {
    let Ok(n) = parse("1") else {
        panic!("not a number");
    };
    assert_eq!(n, 1);
}

#[test]
fn let_else_unreachable() {
    let Some(n) = parse("1").ok() else { unreachable!() };
    assert_eq!(n, 1);
}

#[test]
fn if_panics() {
    let n = parse("1").unwrap();
    if n == 0 {
        panic!("zero");
    }
    assert_eq!(n, 1);
}

#[test]
fn if_let_else_panics() {
    if let Ok(n) = parse("1") {
        assert_eq!(n, 1);
    } else {
        panic!("not a number");
    }
}

#[test]
fn match_destructures() {
    let n = match parse("1") {
        Ok(n) => n,
        Err(e) => panic!("{e}"),
    };
    assert_eq!(n, 1);
}

#[test]
fn closures_may_branch() {
    let evens: Vec<u32> = [1, 2, 3, 4]
        .into_iter()
        .filter(|n| if n % 2 == 0 { true } else { false })
        .map(|n| match n {
            2 => 20,
            _ => n,
        })
        .collect();
    assert_eq!(evens, vec![20, 4]);
}

#[test]
fn assertion_macros() {
    assert!(parse("1").is_ok());
    assert_eq!(parse("1"), Ok(1));
    assert!(matches!(parse("x"), Err(_)));
    assert!(if true { 1 } else { 2 } == 1);
}

#[test]
fn helper_branches() {
    assert_eq!(expect_number("x"), 0);
}

#[test]
fn nested_helper_fn() {
    fn pick(b: bool) -> u32 {
        if b { 1 } else { 2 }
    }
    assert_eq!(pick(true), 1);
}

#[tokio::test]
async fn async_straight_line() {
    assert_eq!(parse("1"), Ok(1));
}

// Not a test.
pub fn not_a_test(s: &str) -> u32 {
    if let Ok(n) = parse(s) { n } else { 0 }
}
