#!/bin/sh
# Build dev_lints and the dylint driver for the pinned toolchain, then run every test of the
# workspace, the fixtures included. Run it before every push.
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
. "$root/scripts/real-cargo.sh"

toolchain=$(rustup show active-toolchain | cut -d' ' -f1)
export CARGO_TARGET_DIR="$root/target"
cargo build -p dev_lints
library="$CARGO_TARGET_DIR/debug/libdev_lints@$toolchain.so"
[ -f "$library" ] || { echo "dylint-link made no $library" >&2; exit 1; }

# A first `cargo dylint` run builds the driver into ~/.dylint_drivers/<toolchain>/.
probe="$CARGO_TARGET_DIR/driver-probe"
if [ ! -f "$probe/Cargo.toml" ]; then
    mkdir -p "$probe/src"
    printf '[package]\nname = "driver-probe"\nversion = "0.0.0"\nedition = "2024"\n\n[workspace]\n' > "$probe/Cargo.toml"
    : > "$probe/src/lib.rs"
fi
(cd "$probe" && unset RUSTUP_TOOLCHAIN && CARGO_TARGET_DIR="$probe/target" cargo dylint --lib-path "$library" -- --quiet)

DEV_LINTS_LIBRARY="$library" DEV_LINTS_TOOLCHAIN="$toolchain" cargo test --workspace "$@"
