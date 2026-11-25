# 06. The Rust profile

How spottor reads Rust code: symbols, tests and lints. The plan asked whether Rust is the only
language or sits behind a real profile boundary, and how much of rustc's module and cfg logic to
rebuild (0.6.0 rebuilt much of it, and it strained).

## SG-RUST-01. A narrow profile boundary, one Rust profile, one text profile
- kind: decision
- area: RUST
- triage: review
- risk: medium
- confidence: medium
- lock-in: costly

A profile answers three questions for a file: where a named structure is (a byte range), which
structures are tests, and which lints are enforced. Two profiles ship: Rust, and text (line ranges
and markdown headings, for any file). Other languages are later work behind the same boundary, not
a non-goal.

## SG-RUST-02. Test code and features: from each file, or from the crate's module tree
- kind: decision
- area: RUST
- triage: decide
- risk: medium
- confidence: medium
- lock-in: costly

An anchor names a symbol within its file, `src/store/lock.rs::Lock::acquire`, as 0.6.0 does; that
part is not in question. What is: 0.6.0 also builds each crate's module tree (following `mod`
declarations from the crate root, with `#[path]` and the `cfg` on each declaration) to know which
files are test code and which features a test needs. It uses that to count code lines (for
density budgets) and to run tests. That logic is the part of the Rust profile the plan names as
strained.

**Question:** how does spottor tell test code from product code, and which features a test needs?

- **A. From each file alone.** Test code is a file under `tests/`, `benches/` or `examples/`, a
  file that starts with `#![cfg(test)]`, or an item inside `#[cfg(test)]` in the file. Features come
  from the attributes in the same file. The cost: a `tests.rs` declared elsewhere as
  `#[cfg(test)] mod tests;` counts as product code unless it starts with `#![cfg(test)]`; `check`
  says so, naming the line to add.
- **B. From the crate's module tree, as 0.6.0.** Exact for any layout, at the cost of rebuilding
  part of rustc's logic, and keeping it in step with Rust.
- **C. Ask the compiler.** Compare the files `cargo` reads for a test build with those it reads for
  a normal one. Exact, but each answer needs a build, far slower than a spec check.

**Suggested:** A. It is simple and fast, and the one case it misses is reported with its fix.

**Why you:** it drops a capability 0.6.0 had, and it fixes what an author writes in Rust files for
spottor to read them.

## SG-RUST-03. When a change to a Rust symbol counts as drift
- kind: decision
- area: RUST
- triage: decide
- risk: medium
- confidence: low
- lock-in: costly
- findings: F28

F28 ruled that a part of a file is hashed with git's blob algorithm over its content. Read as the
part's bytes, a `rustfmt` run, a reworded comment or a moved blank line makes every anchor in the
file drift. 0.6.0 hashes a symbol's tokens instead, skipping formatting, `//` comments, doc
comments and lint levels (`allow`, `deny`, …), so none of those drift.

**Question:** what change to an anchored Rust symbol counts as drift?

- **A. Any change to its bytes** (F28 read literally). The simplest, and the hash is the git
  object of the bytes; formatting and comments all drift.
- **B. A change to its tokens, as 0.6.0.** Formatting, comments, doc comments and lint levels do
  not drift. The tokens are written out in a fixed form and that text is hashed with git's blob
  algorithm, so F28 still holds: each anchor is a blob in the item's git tree.
- **C. B, but a doc comment change drifts too.** A doc comment often says what the code promises,
  which is what a requirement is about.

For a whole file, a directory or a plain line range, git's hashes stay as ruled in every option.

**Suggested:** B. It is how 0.6.0 works today without complaint, and it keeps drift to changes in
what the code does.

**Why you:** it amends your ruling F28, and it decides how noisy drift is day to day.

## SG-RUST-04. syn for parsing, one parse per file per run
- kind: decision
- area: RUST
- triage: review
- risk: low
- confidence: medium
- lock-in: cheap

syn (full) parses each Rust file once per run, cached by blob hash between runs. A file that does
not parse is reported, and its anchors are reported as unreadable rather than drifted. The other
option, tree-sitter, tolerates broken files but gives a looser tree and a C dependency.

## SG-RUST-05. What counts as a test and a lint
- kind: decision
- area: RUST
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap

A test enforcer is a function with an attribute whose last segment is `test` (`#[test]`,
`#[tokio::test]`); doctests do not count. A lint enforcer `lint:NAME` must be set to deny or forbid
in the manifest's `[lints]`; a test that runs only under a feature is reported with the feature.
Kept from 0.6.0.
