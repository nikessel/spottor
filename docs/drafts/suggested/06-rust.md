# 06. The Rust profile

How spottor reads Rust code: symbols, tests and lints. The plan asked whether Rust is the only
language or sits behind a real profile boundary, and how much of rustc's module and cfg logic to
rebuild (0.6.0 rebuilt much of it, and it strained).

## SG-RUST-01. A profile per language: Rust ships, a user adds others
- kind: decision
- area: RUST
- triage: review
- status: ruled 2026-11-25
- risk: medium
- confidence: medium
- lock-in: costly

**Ruled:** spottor supports any language (nikessel, 2026-11-25, with SG-RUST-03). It ships the
Rust profile, and the configuration chooses the profile for each set of files, with defaults by
extension (`.rs` reads with the Rust profile). A user whose language spottor does not support can
add a profile for it (how: SG-RUST-06). spottor may ship profiles for some common languages too.

**The proposal was:** a profile answers three questions for a file: where a named structure is (a byte range), which
structures are tests, and which lints are enforced. Two profiles ship: Rust, and text (line ranges
and markdown headings, for any file). Other languages are later work behind the same boundary, not
a non-goal.

## SG-RUST-02. Test code and features: from each file, or from the crate's module tree
- kind: decision
- area: RUST
- triage: decide
- status: ruled 2026-11-25
- risk: medium
- confidence: medium
- lock-in: costly

**Ruled:** dropped (nikessel, 2026-11-25). spottor is not specific to Rust, so it has
no logic of its own for which files are test code or which features a test needs. A parser says
which structures are tests (the built-in Rust parser: a function with a test attribute,
SG-RUST-05), and nothing more. This holds because nothing else in the spec needs more: spottor
counts no code lines for density budgets and runs no tests.

An anchor names a symbol within its file, `src/store/lock.rs::Lock::acquire`, as 0.6.0 does; that
part is not in question. What is: 0.6.0 also builds each crate's module tree (following `mod`
declarations from the crate root, with `#[path]` and the `cfg` on each declaration) to know which
files are test code and which features a test needs. It uses that to count code lines (for
density budgets) and to run tests. That logic is the part of the Rust profile the plan names as
strained.

**The question was:** how does spottor tell test code from product code, and which features a test needs?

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
- status: ruled 2026-11-25
- risk: medium
- confidence: low
- lock-in: costly
- findings: F28

**Ruled:** B, tokens, as 0.6.0 (nikessel, 2026-11-25). Formatting, comments, doc comments and
lint levels do not drift; the tokens in a fixed form are hashed with git's blob algorithm, so F28
holds. For other languages, each profile says what its tokens are and what it skips (SG-RUST-01);
a file read only as text drifts on its bytes.

**Found since** (spike of SG-RUST-06): 0.6.0's token walk drifts on a plain `cargo fmt` run,
since rustfmt adds tokens when it breaks a line (trailing commas, `;`, braces round a match arm).
Ruled with SG-RUST-06 (nikessel, 2026-11-25): the built-in Rust parser ignores whatever rustfmt
would change, so a formatter run never drifts.

F28 ruled that a part of a file is hashed with git's blob algorithm over its content. Read as the
part's bytes, a `rustfmt` run, a reworded comment or a moved blank line makes every anchor in the
file drift. 0.6.0 hashes a symbol's tokens instead, skipping formatting, `//` comments, doc
comments and lint levels (`allow`, `deny`, …), so none of those drift.

**The question was:** what change to an anchored Rust symbol counts as drift?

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
in the manifest's `[lints]`; features are not read (SG-RUST-02 dropped).
Kept from 0.6.0.

## SG-RUST-06. How a user adds a language
- kind: decision
- area: RUST
- triage: decide
- status: ruled 2026-11-25
- risk: medium
- confidence: low
- lock-in: costly

**Ruled:** B, configurable per file type (nikessel, 2026-11-25). The configuration maps file
types to parsers, and a parser is one of three:

- **Bytes:** the file or a range of it is hashed as it is, so formatting and comments drift. That
  does no harm where a deterministic formatter runs before spottor; the guide says so.
- **Built in:** one variant for now, Rust, parsed inside spottor. It ignores whatever rustfmt would
  change, so a `cargo fmt` run never drifts.
- **Custom:** a path to any executable, spoken to over stdin and stdout with the protocol.

Defaults: `.rs` files use the built-in Rust parser; every other file uses bytes unless a custom
parser is given for its type. Built-in parsers for other languages (Python, …) are out of scope
for now.

```toml
[parsers]
rs = { builtin = "rust" }                 # the default
py = { custom = "tools/spottor-python" }  # any executable
# every other file type: "bytes"
```

**Proposals for you to review** (from the ruling and the spike):

- **File types are file extensions,** as the example; globs only if a case needs them.
- **No daemon.** spottor starts a custom parser once per run and keeps it open for the whole run,
  over stdin and stdout, and caches answers by the file's blob hash, so an unchanged file is never
  sent again. A parser that is slow to start keeps its own cache on disk. A daemon or a Unix socket
  waits until a real parser shows the need.
- **A trust step:** spottor runs a custom parser named in a repository's configuration only once
  the user has allowed that command, so checking a cloned repository never runs its code unasked.
- **A cut-off:** a parser that fails or times out on several files in a row is stopped for the
  run, and the rest of its files are reported unreadable.

You ruled that spottor supports any language: Rust ships, `.rs` files read with it by default, and
a user can add a profile for a language spottor does not support (SG-RUST-01). A profile says where
each named structure is, which structures are tests, which lints are enforced, and which tokens
count for drift (SG-RUST-03). The Rust profile parses with syn (SG-RUST-04).

**The question was:** how does a user add a profile for a language?

- **A. A tree-sitter grammar and a query file,** named in the configuration. The queries say which
  nodes are named structures, which are tests and which are comments. Editors (Neovim, Helix) and
  GitHub's code navigation work this way, and grammars exist for most languages. Common languages
  could ship this way at little cost. The cost: a C dependency, and a grammar a user adds is a
  compiled library spottor loads at run time (or WebAssembly, a heavier runtime).
- **B. A program spottor runs,** in any language, answering a small JSON protocol: a file in;
  structures, tests and token text out. It needs no compiled plugin and can reuse the language's
  own parser. The cost: a protocol to version and keep stable, and a process to start (one per run,
  results cached by blob hash).
- **C. Only inside spottor:** languages are added to spottor itself, by contribution. Nothing to
  promise, but a user waits for a release, and until then reads their files as text (line ranges
  and headings).
- **D. A for common languages that ship, B for the rest.** Two mechanisms.

**Suggested:** B. It adds no compiled plugins, and a language's own parser knows its tests and
lints better than a generic grammar. Which common languages ship, and whether they are built on
tree-sitter inside spottor, can be settled once one is wanted.

**Why you:** the protocol or the query format becomes a public promise to every user who writes a
profile.

**Spike of B** (2026-11-25, branch `worktree-agent-a5d734442932bde12`, `spikes/language-profile-protocol/`):
one process per run, JSON lines over stdin and stdout, three requests (`hello`, `read`, `lints`);
the profile returns names, byte ranges, tests and token lists, and spottor hashes the tokens as a
git blob. A Python profile in Python took 219 lines of code. The protocol adds about 0.3 ms per
file; starting a process per file would cost about 5 times as much, so one per run. The hard part
is which tokens count, which is code in each profile and fixed once hashes exist. Open points it
found: a trust step before running a command named in a cloned repository, a circuit breaker for
a profile that hangs, lint groups (`select = ["E"]`), and files not in UTF-8.

## SG-RUST-07. A formatter spottor runs before it hashes
- kind: decision
- area: RUST
- triage: decide
- status: ruled 2026-11-25
- risk: medium
- confidence: low
- lock-in: costly

**Ruled:** D, spottor runs no formatter (nikessel, 2026-11-25). Where a file type is hashed as
bytes, the guide recommends running a deterministic formatter before spottor, or else using a
custom parser, or requesting a new built-in language.

You ruled that a file type without a parser is hashed as bytes, which does no harm where a
deterministic formatter runs first (SG-RUST-06). You raised (2026-11-25) that spottor could run
that formatter itself, on the files it checks or on the whole repository.

**The question was:** does spottor run a formatter before it hashes, and how?

- **A. As a filter, per file type.** The configuration names a formatter that reads a file on
  stdin and writes it formatted to stdout (`rustfmt --emit stdout`, `black -`, `prettier
  --stdin-filepath`). spottor pipes each anchored file through it and hashes the output. The
  working tree is never touched, and only anchored files are formatted, cached by blob hash. The
  cost: a process per file that changed (black starts in about 0.1 s), and a new formatter version
  that formats differently moves hashes.
- **B. Formats the files in place, before a check.** spottor runs the formatter on the anchored
  files and writes them, as a pre-commit hook does. The cost: `check` writes the user's files, under
  an open editor, which a check should never do.
- **C. One command over the whole repository** before each check (`cargo fmt`). The simplest to
  configure, the slowest, and it writes files the user may not want touched.
- **D. None.** The guide says to run the formatter first, in a hook or in CI.

**Suggested:** A. It gives the result of a formatter run without writing anything, and works for
any language with a formatter that reads stdin. It sits beside the parsers as a fourth kind:
`py = { format = ["black", "-q", "-"] }`.

**Why you:** it decides whether a check ever runs a user's tools, and what `check` may write.

