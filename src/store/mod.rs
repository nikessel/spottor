//! Storage: the layout of a spec on disk, canonical JSON, atomic writes, the write lock,
//! configuration and discovery.

pub mod atomic;
pub mod canonical;
pub mod config;
pub mod layout;
pub mod load;
pub mod lock;
pub mod repo;
pub mod save;

pub use config::{Config, ConfigError};
pub use load::{Loaded, load};
pub use lock::{LockError, LockGuard};
pub use repo::{Repo, RepoError};
pub use save::render;
