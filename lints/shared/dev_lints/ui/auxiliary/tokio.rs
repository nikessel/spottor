//! Mock of `tokio`: `#[tokio::test]` (from the `tokio_macros` mock) and `tokio::time::sleep`.
pub use tokio_macros::test;

pub mod time {
    use std::time::Duration;

    pub async fn sleep(_duration: Duration) {}
}
