//! Uses outside the allowed modules: functions, methods, types in fields, signatures and
//! expressions, a module wildcard (a re-exported type and an inherent method included), and an
//! exception that waives nothing.
use std::net::TcpStream;
use std::time::{Instant, SystemTime};

pub mod watchdog {
    pub fn now() -> std::time::Instant {
        std::time::Instant::now()
    }

    pub mod inner {
        pub fn since(t: std::time::Instant) -> std::time::Duration {
            t.elapsed()
        }
    }
}

pub mod runtime { // FIRE
    pub fn start() {}
}

pub mod handler {
    use super::{Instant, SystemTime, TcpStream};

    pub struct Timed {
        pub at: Instant, // FIRE
    }

    pub fn stamp() -> SystemTime {
        SystemTime::now() // FIRE
    }

    pub fn elapsed(t: Instant) -> u128 { // FIRE
        t.elapsed().as_nanos() // FIRE
    }

    pub fn now_fn() {
        let f = Instant::now; // FIRE
        let _ = f();
    }

    pub fn connect(stream: &TcpStream) -> bool { // FIRE
        stream.peer_addr().is_ok() // FIRE
    }

    pub fn localhost() -> std::net::Ipv4Addr { // FIRE
        std::net::Ipv4Addr::new(127, 0, 0, 1) // FIRE
    }

    pub fn worker() {
        let _ = std::thread::spawn(|| ()); // FIRE
    }
}
