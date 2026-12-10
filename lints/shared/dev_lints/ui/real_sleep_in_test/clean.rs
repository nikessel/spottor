//@ rustc-flags: --test
//@ aux: tokio_macros
//@ aux: tokio
use std::time::{Duration, Instant, SystemTime};

// Non-test code may read the clock and sleep.
pub fn elapsed_since(start: Instant) -> Duration {
    Instant::now() - start
}

pub fn wall_clock() -> SystemTime {
    SystemTime::now()
}

pub fn back_off(attempt: u32) {
    std::thread::sleep(Duration::from_millis(10) * attempt);
}

pub async fn back_off_async() {
    tokio::time::sleep(Duration::from_millis(10)).await;
}

/// A fake clock: tests advance it instead of sleeping.
pub struct FakeClock {
    now: Duration,
}

impl FakeClock {
    pub fn now(&self) -> Duration {
        self.now
    }

    pub fn advance(&mut self, by: Duration) {
        self.now += by;
    }
}

#[test]
fn duration_arithmetic() {
    let timeout = Duration::from_secs(5) * 2 + Duration::from_millis(500);
    assert_eq!(timeout.as_millis(), 10_500);
}

#[test]
fn fake_clock() {
    let mut clock = FakeClock { now: Duration::ZERO };
    clock.advance(Duration::from_secs(1));
    assert_eq!(clock.now(), Duration::from_secs(1));
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, UNIX_EPOCH};

    #[test]
    fn fixed_time() {
        let t = UNIX_EPOCH + Duration::from_secs(1_700_000_000);
        assert!(t > UNIX_EPOCH);
    }
}
