//@ aux: tokio_macros
//@ aux: tokio
//@ aux: rstest
//@ aux: test_case
//@ aux: trybuild
use rstest::rstest;
use test_case::test_case;

fn parse(s: &str) -> Result<u32, std::num::ParseIntError> {
    s.parse()
}

#[test]
fn empty() {} // FIRE

#[test]
fn only_calls() { // FIRE
    let _ = parse("1");
}

#[test]
fn only_unwraps() { // FIRE
    parse("1").unwrap();
}

#[test]
fn question_mark_ok() -> Result<(), std::num::ParseIntError> { // FIRE
    parse("1")?;
    Ok(())
}

#[test]
fn only_prints() { // FIRE
    println!("{:?}", parse("1"));
}

#[test]
fn trybuild_without_check() { // FIRE
    let _t = trybuild::TestCases::new();
}

#[test]
fn assertion_only_in_nested_fn() { // FIRE
    fn never_called() {
        assert!(true);
    }
}

#[tokio::test]
async fn async_test() { // FIRE
    let _ = parse("1");
}

#[rstest]
#[case("1")]
fn rstest_case(#[case] input: &str) { // FIRE
    let _ = parse(input);
}

#[test_case("1")]
fn case(input: &str) { // FIRE
    let _ = parse(input);
}

#[test]
fn similar_names_are_not_assertions() { // FIRE
    let asserted = 1;
    let _ = asserted;
    let _ = validate_len(3);
}

fn validate_len(n: usize) -> bool {
    n > 2
}

#[cfg(test)]
mod tests {
    #[test]
    fn in_test_module() { // FIRE
        let _ = 1 + 1;
    }
}
