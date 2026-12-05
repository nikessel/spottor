//@ rustc-flags: --test
//! `tests = "skip"` leaves test functions and `#[cfg(test)]` code alone, and still holds the
//! product's code; a rule without it (`tests = "check"`, the default) holds test code too.
pub mod store {
    pub fn save() {
        let _ = std::fs::write("a", "b");
    }
}

pub mod watchdog {
    pub fn now() -> std::time::Instant {
        std::time::Instant::now()
    }
}

pub fn product() {
    let _ = std::fs::write("a", "b"); // FIRE
}

#[cfg(test)]
mod tests {
    fn fixture_file() {
        let _ = std::fs::write("fixture", "x");
    }

    #[test]
    fn writes_fixture() {
        fixture_file();
        let _ = std::fs::write("a", "b");
        let _ = std::time::Instant::now(); // FIRE
    }
}

#[test]
fn top_level_test() {
    let _ = std::fs::write("a", "b");
}
