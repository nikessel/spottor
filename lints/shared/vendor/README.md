# Vendored crates

`clippy_utils/` is rust-lang/rust `src/tools/clippy/clippy_utils` at commit
`77cf889bc178ddb44d6a1c78e5a820b5abb31d8d`, the commit of `nightly-2026-07-13` (`rustc -vV`), unchanged.
MIT OR Apache-2.0, its licence files beside it. A clippy_utils release is built for one nightly
only, and none matches the pin.

When the pin in `rust-toolchain.toml` moves, re-vendor from the new nightly's commit:

```sh
git init rust && cd rust
git remote add origin https://github.com/rust-lang/rust.git
git sparse-checkout set --no-cone src/tools/clippy/clippy_utils/ src/tools/clippy/LICENSE-MIT src/tools/clippy/LICENSE-APACHE
git fetch --depth 1 --filter=blob:none origin "$(rustc -vV | sed -n 's/^commit-hash: //p')"
git checkout FETCH_HEAD
```
