<div align="center">
  <img src="docs/icon.svg" width="112" height="112" alt="spottor logo: an s-shaped course that reaches its mark">
  <h1>spottor</h1>
  <p><b>A spec your coding agent keeps beside the code, checked, and tied to the code that carries it out.</b></p>
  <p>
    <a href="#see-it-work">See it work</a> ·
    <a href="#install">Install</a> ·
    <a href="#get-started">Get started</a> ·
    <a href="#concepts">Concepts</a> ·
    <a href="docs/spec/spottor"><code>spottor</code>'s own spec</a>
  </p>
</div>

`spottor` is a command-line tool for keeping a software spec in your repository, and keeping it
true as the code changes: the needs, the requirements, the decisions and why they were made, and
the questions still open. Each item is a
small JSON file, written in a controlled language that `spottor` can check. Each requirement is
anchored to the code and tests that carry it out, so when that code changes, `spottor` tells you
which requirements to look at again. And each write records who decided: you, or your agent on
its own.

It is meant to be run by a coding agent working with you, such as Claude Code, Codex, Cursor or
any other agent that can run commands. The agent writes the spec; you make the decisions, and the
record shows which were yours.

Reach for it when an agent writes much of your code and you want to keep knowing what it does and
why: spec-driven development that lasts past the first change, requirements traceability from each
requirement to its code and tests, and a warning when spec and code drift apart.

> **Status: early.** `spottor` is in active development. Formats and commands still change between
> versions.

## See it work

`spottor` checks its own spec. Here a function that a requirement is anchored to has been changed,
and `spottor check` catches it:

```console
$ spottor check
warning[C001]: ANCHOR-R004: the content of the anchor src/anchor/hash.rs::<ObjectId>::matches changed since it was reviewed (anchor-drift)
  --> src/anchor/hash.rs
   = help: review it, then record it with `spottor anchor ANCHOR-R004 --review`
--- a/src/anchor/hash.rs::<ObjectId>::matches
+++ b/src/anchor/hash.rs::<ObjectId>::matches
   (the diff of the function since the requirement was last reviewed)

0 errors, 1 warning
250 of 296 active requirements built (84%), 1 partly built, 45 planned
```

Ask from the other side, from a file to the spec, and `spottor` lists what governs it:

```console
$ spottor which src/anchor/hash.rs
src/anchor/hash.rs is governed by:
  ANCHOR-R002  implements  src/anchor/hash.rs::<Format>::blob (lines 69-72)  The blob hash of git
  ANCHOR-R002  enforces (test)  src/anchor/hash.rs::tests::the_empty_blob_and_tree_have_gits_ids (lines 225-239)  The blob hash of git
  ANCHOR-R004  implements  src/anchor/hash.rs::<ObjectId>::matches (lines 139-142)  No change, no drift
  ...
```

And every item carries its record:

```console
$ spottor show ANCHOR-R004
ANCHOR-R004 No change, no drift
  requirement, active since 2026-11-25, revision 5f6d3c77a7cc
  last seen by the owner 2026-11-27; an agent changed it alone since

  IF the content of each anchor matches its reviewed hash, THEN spottor SHALL report no drift.
  ...
Writes:
  2026-11-25 created at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
  ...
```

## What it does

- **Keeps the whole spec as plain files.** Needs, user groups, areas, requirements, decisions,
  questions, assumptions and non-goals, one JSON file each, citing each other by id. They diff,
  merge and review like code.
- **Checks the language.** Statements follow a small grammar and a dictionary of terms, so a
  requirement says one testable thing. `spottor lint-text` checks a single sentence.
- **Anchors requirements to code.** Each requirement names what implements it and what enforces
  it (a test, a lint, a type, an inspection): a directory, a file, a line range, a markdown
  heading, or a Rust, TypeScript or JavaScript symbol. In that code, reformatting and comments
  don't count as change; code does.
- **Brings reviews back when they are due.** Items pin the revisions of what they cite. When a
  cited item or anchored code changes, `spottor check` says what to look at again.
- **Records who decided.** Every write records its mode: whether you chose, picked from options,
  took the agent's recommendation, or left it to the agent. You set, per area, how far the agent
  may go alone, and check-ins test whether you still know what was built and why.
- **Plans releases and lock-in.** `spottor release` records releases, and each release starts a
  review of what users now depend on.

## Is it for you?

`spottor` is a bet that you will need to explain what your code does, why, and who decided. It pays
off on software that will be used and maintained, especially when much of it is written by an
agent and you want to stay the one who understands it.

It does not pay off for a demo you need working fast, or while you are still exploring what you
want. Build those quickly; once you know what you want, write the spec, using the first code as a
reference.

## How it compares

- **spec-kit, OpenSpec and Kiro** help an agent plan a change from a spec, and then mostly leave
  the spec behind. `spottor` keeps one spec for the whole product, and keeps it in step with the code
  after every change.
- **Doorstop and StrictDoc** keep requirements as files with traceability, written by people.
  `spottor` adds the controlled language, anchors into code that detect drift, and a record of what
  the agent decided and what you did.

## Install

Each [release](https://github.com/nikessel/spottor/releases) carries binaries for Linux, macOS
and Windows. With [cargo binstall](https://github.com/cargo-bins/cargo-binstall):

```sh
cargo binstall spottor
```

The release page also has an installer for a shell and one for PowerShell. To build from source
instead, you need Rust 1.98 or later:

```sh
cargo install spottor
```

Or install the latest unreleased version with
`cargo install --git https://github.com/nikessel/spottor spottor`.

## Get started

### With a coding agent

Paste this into your coding agent, in the repository where you want a spec:

```text
Set up spottor (https://github.com/nikessel/spottor) in this repository and teach me to use it.

1. Install it with `cargo install spottor`. If Rust is missing or older than 1.98, tell me and
   ask before installing or updating it.
2. Read `spottor guide` in full, and `spottor guide commands`. Then explain to me, briefly and
   end to end, how spottor works: the kinds of item, the controlled language, anchors and drift,
   reviews that come due, modes and autonomy, check-ins and releases. Use this repository as the
   example where you can.
3. Before you create the spec, ask me how much you may decide alone: show me the ceilings from
   `facts_only` to `autonomous` and the working modes, with what each costs me, and let me choose.
   Then run `spottor init` with my answer.
4. Add a short section to your instructions file saying this repository keeps its spec with spottor: read the
   guides before writing an item, set SPOTTOR_AGENT to your NAME/MODEL, pass `--for <my name>`
   and the `--mode` that says what I saw and how I answered on every write, and run
   `spottor check` before each commit.
5. Suggest where to start: the first needs if the project is new, or, for existing code, the
   first areas and the requirements the code already meets. Then wait for me.
```

### By hand

In a git repository, start a spec. `init` asks for the autonomy setup first: `--ceiling` is the
furthest the agent may go on any write, from `facts_only` (every idea is yours) to `autonomous`;
`--work` is how you want it to work below that.

```sh
spottor init --title "My project" --ceiling recommend --work recommend:owner_first
```

Then hand `spottor` to your agent. Tell it who it is, and add a few lines to its instructions file:

```sh
export SPOTTOR_AGENT=NAME/MODEL   # the agent that writes, and the model it runs on
```

```markdown
This repository keeps its spec with spottor. Before writing to the spec, read `spottor guide`
and `spottor guide <kind>` for the kind of item. Pass `--for <your name>` and the `--mode` that
says what I saw and how I answered on every write. Run `spottor check` before each commit.
```

From there you talk with the agent as usual. It writes needs, requirements and decisions with
you, anchors them as it builds, and runs `spottor check`. A few commands you will want yourself:

```sh
spottor check                 # check the spec and its anchors
spottor which src/main.rs     # what governs a file
spottor show NEED-001         # one item, its links both ways and its record
spottor render                # markdown views of the spec
spottor guide commands        # every command
```

Please don't write to the spec by hand. A write without a `--mode` is recorded as if the agent
decided alone. If you do, name the mode, for example `--mode facts_only` for an idea that was
yours alone; `spottor guide` explains the rest under "Who runs spottor".

## Concepts

| Term | Meaning |
| --- | --- |
| **need** | What a group of users must be able to do, and why it matters. |
| **requirement** | What the product does, in one testable sentence, refining a need. |
| **decision** | A choice that was made, its options, and why this one. |
| **question** | Something still open, with the options on the table. |
| **area** | A part of the spec, with its own purpose, risk and autonomy ceiling. |
| **anchor** | Where a requirement is implemented or enforced in the code, with the hash it was reviewed at. |
| **mode** | How a write was decided: `facts_only`, `options`, `recommend`, `delegated` or `autonomous`. |
| **check-in** | A question to you, answered from memory, that tests whether you still know what was built. |

`spottor guide` is the full method, and [`docs/format.md`](docs/format.md) describes the files.
Since spec items are plain JSON, your agent can also build you a viewer of your own: a page per
area, a graph of what rests on what, or the open questions first.

## The name

A spotter has two jobs. At the bench, a spotter doesn't lift the weight for you: you lift, and
they step in only when it starts to go wrong. On a voyage, a spotter sees trouble early, while a
course a few degrees off is still cheap to correct. `spottor` does both for code written with an
agent. It is spelled with an o, as in navigator, and said like "spotter".

## Hooks for your agent

`spottor` installs no hooks of its own. Your agent's hooks can run the check, so that the agent
sees the problems before it hands the work back. Most coding agents can run a command when they end
a turn; in Claude Code, for example, a `Stop` hook in `.claude/settings.json` does it:

```json
{ "hooks": { "Stop": [ { "hooks": [
  { "type": "command", "command": "spottor check >&2 || exit 2" }
] } ] } }
```

Exit code 2 hands the problems back to the agent and keeps it working. Leave out `|| exit 2` to
only show them. How strict to be is your project's choice, and it can change as the project does.

## Contributing

`spottor` is pre-release and its design still moves, so please open an issue before a large pull
request. Its own spec is in [`docs/spec/spottor`](docs/spec/spottor), and `spottor check
--deny-warnings` must pass on it; `cargo test` and the lints in [`lints/`](lints) hold the rest.
The design notes that the spec cites under `docs/drafts/` are on the
[`drafts`](https://github.com/nikessel/spottor/tree/drafts) branch.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in
spottor by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any
additional terms or conditions.
