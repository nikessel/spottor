//! What a fixture run loads: the dylint driver for the pinned toolchain and the library under test.
use std::path::{Path, PathBuf};

/// The built library under test, `lib<name>@<toolchain>.so`, exported by `scripts/test.sh`.
pub const LIBRARY_VAR: &str = "DEV_LINTS_LIBRARY";

/// The rustup toolchain the library was built with (`nightly-YYYY-MM-DD-<host>`), exported by
/// `scripts/test.sh`.
pub const TOOLCHAIN_VAR: &str = "DEV_LINTS_TOOLCHAIN";

/// dylint's own override of the drivers' directory (`~/.dylint_drivers` by default).
const DRIVER_PATH_VAR: &str = "DYLINT_DRIVER_PATH";

/// The driver, library and toolchain one fixture run uses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stack {
    driver: PathBuf,
    library: PathBuf,
    toolchain: String,
    rustup_home: PathBuf,
}

impl Stack {
    /// The stack the environment names.
    ///
    /// # Panics
    /// If [`LIBRARY_VAR`] or [`TOOLCHAIN_VAR`] is unset, or the library or the driver does not
    /// exist. Each message says how to get it.
    #[must_use]
    pub fn from_env() -> Self {
        let library = PathBuf::from(required_var(LIBRARY_VAR));
        let toolchain = required_var(TOOLCHAIN_VAR);
        assert!(
            library.is_file(),
            "{LIBRARY_VAR}={} is not a file: run the fixtures through `scripts/test.sh`, which \
             builds it",
            library.display()
        );
        let driver = drivers_dir().join(&toolchain).join("dylint-driver");
        assert!(
            driver.is_file(),
            "no dylint driver at {}: `scripts/test.sh` builds it with a first `cargo dylint` run",
            driver.display()
        );
        Self {
            driver,
            library,
            toolchain,
            rustup_home: rustup_home(),
        }
    }

    /// The dylint driver.
    #[must_use]
    pub fn driver(&self) -> &Path {
        &self.driver
    }

    /// The library under test.
    #[must_use]
    pub fn library(&self) -> &Path {
        &self.library
    }

    /// The rustup toolchain name.
    #[must_use]
    pub fn toolchain(&self) -> &str {
        &self.toolchain
    }

    /// `<rustup home>/toolchains/<toolchain>/lib`, where the driver finds `librustc_driver`.
    #[must_use]
    pub fn toolchain_lib(&self) -> PathBuf {
        self.rustup_home
            .join("toolchains")
            .join(&self.toolchain)
            .join("lib")
    }

    /// `$RUSTUP_HOME`, passed on so the driver and `rustc` resolve the same toolchain.
    #[must_use]
    pub fn rustup_home(&self) -> &Path {
        &self.rustup_home
    }
}

fn required_var(name: &str) -> String {
    std::env::var(name)
        .ok()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| {
            panic!("{name} is not set: run the fixtures through `scripts/test.sh`, which sets it")
        })
}

fn drivers_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os(DRIVER_PATH_VAR).filter(|dir| !dir.is_empty()) {
        return PathBuf::from(dir);
    }
    home().join(".dylint_drivers")
}

/// `$RUSTUP_HOME`, else `$HOME/.rustup` (rustup's own default).
fn rustup_home() -> PathBuf {
    match std::env::var_os("RUSTUP_HOME").filter(|home| !home.is_empty()) {
        Some(home) => PathBuf::from(home),
        None => home().join(".rustup"),
    }
}

fn home() -> PathBuf {
    std::env::var_os("HOME")
        .filter(|home| !home.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| panic!("HOME is not set"))
}
