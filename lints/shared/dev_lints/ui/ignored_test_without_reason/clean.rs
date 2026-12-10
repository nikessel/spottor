//@ aux: tokio_macros
//@ aux: tokio
//@ aux: rstest
use rstest::rstest;

#[test]
#[ignore = "needs network"]
fn with_reason() {}

#[tokio::test]
#[ignore = "slow: runs the full migration"]
async fn async_with_reason() {}

#[rstest]
#[ignore = "flaky on CI until the port race is fixed"]
fn rstest_with_reason() {}

#[test]
fn not_ignored() {}

// Not a test: `#[ignore]` means nothing here, and another lint's business.
#[ignore]
pub fn helper() {}

#[cfg(test)]
mod tests {
    #[test]
    #[ignore = "needs a database"]
    fn in_test_module() {}
}
