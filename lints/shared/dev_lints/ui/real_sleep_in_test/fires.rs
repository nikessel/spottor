//@ rustc-flags: --test
//@ aux: tokio_macros
//@ aux: tokio
use std::time::{Duration, Instant, SystemTime};

#[test]
fn sleeps() {
    std::thread::sleep(Duration::from_millis(10)); // FIRE
}

#[test]
fn sleeps_imported() {
    use std::thread::sleep;
    sleep(Duration::from_millis(10)); // FIRE
}

#[test]
fn tokio_sleeps() {
    let _pending = tokio::time::sleep(Duration::from_millis(10)); // FIRE
}

#[test]
fn reads_instant() {
    let start = Instant::now(); // FIRE
    let _ = start;
}

#[test]
fn reads_system_time() {
    let _ = SystemTime::now(); // FIRE
}

#[test]
fn now_as_a_value() {
    let clock: fn() -> Instant = Instant::now; // FIRE
    let _ = clock;
}

#[test]
fn in_closure() {
    let _times: Vec<Instant> = (0..2).map(|_| Instant::now()).collect(); // FIRE
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    fn helper_in_test_module() -> Instant {
        Instant::now() // FIRE
    }

    #[test]
    fn uses_helper() {
        let _ = helper_in_test_module();
    }
}
