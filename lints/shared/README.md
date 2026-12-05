# dev-lints

[dylint](https://github.com/trailofbits/dylint) lints shared by nikessel's open-source Rust repos:
spottor, morphstate and siglum. Each lint holds one precise requirement in a repo's DEV spec area.

- `dev_lints/`: the lint library (`cdylib`). Every lint is declared `Deny`; each file's doc says
  what it flags and when an `#[expect(.., reason = "..")]` is acceptable.
- `dev_lints/ui/<lint>/*.rs`: its fixtures. A line ending in `// FIRE` must get a diagnostic; every
  other line must get none. Each lint has a fixture that fires and a clean twin holding the
  legitimate shapes it must leave alone.
- `fixture-harness/`: runs the fixtures through the dylint driver. `lint-utils/`: shared helpers.
- `vendor/clippy_utils/`: clippy_utils at the pinned nightly's commit (see `vendor/README.md`).
- `templates/run.sh`: the `lints/run.sh` each repo copies.

## Using it from a repo

Until this repo is on GitHub, a repo holds a read-only copy at `lints/shared/` and records the
commit it copied in `lints/shared/VERSION`. Never edit the copy: change dev-lints, then copy again.

1. Root `Cargo.toml`:
   ```toml
   [workspace.metadata.dylint]
   libraries = [{ path = "lints/shared/dev_lints" }]
   ```
2. In each crate root a lint must cover, name every lint the repo relies on (spottor anchors this
   line and checks that it denies):
   ```rust
   #![cfg_attr(dylint_lib = "dev_lints", deny(silent_error_fallback, string_error))]
   ```
   Every lint is declared `Deny`, so a lint the line leaves out still runs, as deny: the line
   records what the repo relies on, it does not choose what runs. Plain cargo knows no
   `dylint_lib` cfg; declare it in the root manifest:
   ```toml
   [workspace.lints.rust]  # or [lints.rust] in a single package
   unexpected_cfgs = { level = "deny", check-cfg = ["cfg(dylint_lib, values(any()))"] }
   ```
3. Lints that read configuration take it from the repo's `dylint.toml`, one table per lint.
4. Copy `templates/run.sh` to `lints/run.sh` and run it before every push.

## Working on it

`scripts/test.sh` builds the library and the dylint driver and runs every test, fixtures included.
The nightly is pinned in `rust-toolchain.toml`; the repos linted stay on stable.

## Licence

MIT OR Apache-2.0. See NOTICE for the code this repo copies.
