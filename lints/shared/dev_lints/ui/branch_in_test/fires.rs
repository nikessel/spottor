//@ aux: tokio_macros
//@ aux: tokio
//@ aux: test_case
use test_case::test_case;

fn parse(s: &str) -> Result<u32, std::num::ParseIntError> {
    s.parse()
}

#[test]
fn if_let_on_result() {
    if let Ok(n) = parse("1") { // FIRE
        assert_eq!(n, 1);
    }
}

#[test]
fn if_on_value() {
    let n = parse("1").unwrap();
    if n > 0 { // FIRE
        assert_eq!(n, 1);
    } else {
        assert_eq!(n, 0);
    }
}

#[test]
fn else_if_chain_flagged_once() {
    let n = parse("1").unwrap();
    if n == 0 { // FIRE
        assert!(true);
    } else if n == 1 {
        assert!(true);
    } else {
        assert!(false);
    }
}

#[test]
fn match_on_result() {
    match parse("1") { // FIRE
        Ok(n) => assert_eq!(n, 1),
        Err(_) => {}
    }
}

#[test]
fn match_with_two_open_arms() {
    match parse("1") { // FIRE
        Ok(1) => assert!(true),
        Ok(_) => assert!(false),
        Err(e) => panic!("{e}"),
    }
}

#[test]
fn let_else_returning() {
    let Ok(n) = parse("1") else { return }; // FIRE
    assert_eq!(n, 1);
}

#[test]
fn nested_block() {
    {
        if parse("1").is_ok() { // FIRE
            assert!(true);
        }
    }
}

#[test]
fn inside_loop() {
    for s in ["1", "2"] {
        if let Ok(n) = parse(s) { // FIRE
            assert!(n > 0);
        }
    }
}

#[tokio::test]
async fn async_test() {
    if parse("1").is_err() { // FIRE
        return;
    }
    assert!(true);
}

#[test_case("1")]
fn case(input: &str) {
    match parse(input) { // FIRE
        Ok(n) => assert_eq!(n, 1),
        Err(_) => assert!(input.is_empty()),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn in_test_module() {
        let v: Option<u32> = None;
        if v.is_none() { // FIRE
            return;
        }
        assert!(v.is_some());
    }
}
