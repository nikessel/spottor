# Sourced by the scripts: put rustup's `cargo` first on PATH.
#
# Where `cargo` on PATH is a wrapper (a shim that sends builds to a remote service, say),
# cargo-dylint's nested plain `cargo build` / `cargo check` would go through it too, away from
# dylint-link and the nightly with rustc-dev. Elsewhere this changes nothing.
rustup_bin="${CARGO_HOME:-$HOME/.cargo}/bin"
if [ -x "$rustup_bin/cargo" ] && [ "$(command -v cargo)" != "$rustup_bin/cargo" ]; then
    PATH="$rustup_bin:$PATH"
    export PATH
fi
