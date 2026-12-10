#!/bin/sh
# lints/run.sh: run the dylint lints over this repo. Run it by hand before every push; a hit fails it.
#
# The lints: `lints/shared/` (a read-only copy of one dev-lints commit, see lints/shared/VERSION)
# and this repo's own library, if any, listed in `[workspace.metadata.dylint]` of the root manifest.
# Needs, once per machine: the toolchain of lints/shared/rust-toolchain.toml with rustc-dev, and
# `cargo install cargo-dylint dylint-link --version 6.4.0 --locked` (on a toolchain >= 1.98).
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
. "$root/lints/shared/scripts/real-cargo.sh"

# Separate from the repo's own target dir: the lint libraries build on a nightly.
export CARGO_TARGET_DIR="$root/target/dylint"
cargo dylint --all -- --workspace --all-targets --all-features "$@"
