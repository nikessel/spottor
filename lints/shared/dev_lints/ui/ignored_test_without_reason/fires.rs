//@ aux: tokio_macros
//@ aux: tokio
//@ aux: rstest
//@ aux: test_case
use rstest::rstest;
use test_case::test_case;

#[test]
#[ignore] // FIRE
fn bare() {}

#[ignore] // FIRE
#[test]
fn bare_before_test() {}

#[test]
#[ignore = ""] // FIRE
fn empty_reason() {}

#[test]
#[ignore = "   "] // FIRE
fn blank_reason() {}

#[tokio::test]
#[ignore] // FIRE
async fn async_test() {}

#[rstest]
#[ignore] // FIRE
fn rstest_case() {}

#[test_case(1)]
#[ignore] // FIRE
fn case(_x: u32) {}

#[cfg(test)]
mod tests {
    #[test]
    #[ignore] // FIRE
    fn in_test_module() {}
}
