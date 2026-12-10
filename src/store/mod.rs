//! Storage: the layout of a spec on disk, canonical JSON, atomic writes, the write lock,
//! scratch directories, configuration and discovery. Files are written only through here.

pub mod atomic;
pub mod canonical;
pub mod config;
pub mod layout;
pub mod load;
pub mod lock;
pub mod repo;
pub mod save;
pub mod scratch;

pub use config::{Config, ConfigError};
pub use load::{Loaded, load};
pub use lock::{LockError, LockGuard};
pub use repo::{Repo, RepoError};
pub use save::render;
pub use scratch::{Scratch, ScratchError};
