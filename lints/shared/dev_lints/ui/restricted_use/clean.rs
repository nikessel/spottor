//! Uses inside the allowed modules and their descendants, every exception waiving a use, an
//! exception naming a module this crate lacks (`crate::absent`), look-alike names, and inferred
//! types (no written mention).
use std::time::Instant;

pub mod watchdog {
    use super::Instant;

    pub fn now() -> Instant {
        Instant::now()
    }

    pub fn wall() -> std::time::SystemTime {
        std::time::SystemTime::now()
    }

    pub mod inner {
        pub fn since(t: super::Instant) -> std::time::Duration {
            t.elapsed()
        }
    }
}

pub mod timing {
    pub struct Mark(pub super::Instant);
}

pub mod transport {
    pub fn connect(addr: std::net::SocketAddr) -> std::io::Result<std::net::TcpStream> {
        std::net::TcpStream::connect(addr)
    }

    pub mod udp {
        pub fn bind() -> std::io::Result<std::net::UdpSocket> {
            std::net::UdpSocket::bind("127.0.0.1:0")
        }
    }
}

pub mod runtime {
    pub fn start() {
        let _ = std::thread::spawn(|| ());
    }
}

pub mod handler {
    pub struct Now;

    impl Now {
        pub fn now() -> Self {
            Now
        }

        pub fn elapsed(&self) -> u8 {
            0
        }
    }

    pub fn look_alikes() -> u8 {
        let t = crate::watchdog::now();
        let _ = t;
        let _ = std::time::Duration::from_secs(1);
        let _ = std::thread::current();
        Now::now().elapsed()
    }
}
