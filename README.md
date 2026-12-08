<p align="center"><img src="docs/icon.svg" width="96" alt=""></p>

# spottor

Say it like "spotter".

spottor keeps a software spec in a controlled language beside the code, checks it, and anchors
each requirement to the code and tests that carry it out.

**Status: pre-release, in development.** Formats and commands still change, and nothing is
published to crates.io.

## What it does

- **A spec as files.** Needs, user groups, areas, requirements, decisions, questions, assumptions,
  non-goals and reports, one JSON file per item, citing each other by id.
- **A controlled language.** Statements follow a small grammar and a dictionary of terms, so they
  can be checked; `spottor lint-text` lints one text.
- **Anchors.** Each requirement names what implements it and what enforces it (a test, a lint, a
  type, an inspection): a directory, a file, a line range, a markdown heading or a Rust symbol. `spottor which FILE` lists the
  items that govern a file.
- **Reviews that come due.** Items pin the revisions of what they cite. When a cited item or
  anchored code changes, `spottor check` says what is due for another look.
- **A record of who decided.** Every write records its mode: whether the owner chose, picked from
  options, took a recommendation, or left it to the agent. Each area can set how far the agent
  may go alone.
- **Releases and views.** `spottor release` plans and records releases, and a release starts a
  review of what to lock in. `spottor render` writes markdown views of the spec.

spottor checks its own spec, in [`docs/spec/spottor`](docs/spec/spottor).

## Install and build

With a Rust toolchain (1.85 or later):

```sh
cargo install --git https://github.com/nikessel/spottor spottor
```

Or from a clone:

```sh
cargo build
cargo test
./target/debug/spottor check --deny-warnings   # check spottor's own spec
```

## A first look

```sh
cd my-project                       # a git repository
spottor init --title "My project" --ceiling recommend --work recommend:owner_first
spottor guide                       # the method, for the agent and for you
spottor check                       # check the spec and its anchors
spottor which src/main.rs           # the items that govern a file
spottor render                      # markdown views, in the spec's views/ directory
```

`init` starts with the autonomy setup: `--ceiling` is the highest rung any write may take, from
`facts_only` to `autonomous`, and `--work` is how the agent works below it. `spottor guide commands` lists every command.

## Run it through an agent

spottor is meant to be run by a coding agent, which writes the spec with you and records, on each
write, what you saw and how you answered. You are not meant to type its commands yourself: a write
by hand can leave a wrong record. A decision you made with no `--mode` is recorded as
`autonomous`, as if the agent had chosen and no owner had seen it; a command the agent proposed
and you ran is recorded as yours alone. If you do run it by hand, name the mode of every write with
`--mode`, as `--mode facts_only` for an idea that was yours alone. `spottor guide` gives the rest,
in "Who runs spottor".

## Read it your way

A spec is JSON, one file per item, so that any program can read it without spottor. You are not
bound to the views spottor renders: ask your agent for a way to see the spec that suits you, such
as a page per area, a graph of what rests on what, or the open questions first, and it can write
that viewer for you on the spot.

## When spottor pays off

spottor is a bet: that you will need to explain what your code does, why, and why you decided as
you did, and that the software will be used and maintained. On software like that, the bet pays
off. It does not pay off for a demo you need working fast, or for exploring while you don't yet
know what you want. Build those quickly; once you know what you want, write the spec, with the
first code as a reference. On a small project, spottor is mainly a way to understand your own
code.

## The name

A spotter has two jobs, and spottor does both.

**At the bench.** A spotter doesn't lift the weight for you. You do the lift, and the spotter
watches and steps in only when it starts to go wrong. spottor is for developers who have used AI
well but have started to lose oversight of their own code, accepting the recommended option
without thinking it through. It keeps the thinking with the developer: every decision is theirs
to make and to defend, the agent says when something looks wrong, and check-ins test whether they
still know what was built and why. The code stays theirs.

**On the voyage.** A spotter also spots trouble early. A heading a few degrees off stays a few
degrees off, but the distance from where you meant to be grows with every mile, and so does the
work of getting back. Code works the same way: it locks decisions in, and other code comes to
depend on them. spottor helps you correct course early, before decisions lock in. When you do
commit to one, you do it on a solid basis, or you accept, on the record, that no more solid basis
can be had, or that you are taking the risk of going on without one.

The spelling is spottor, with an o, as in navigator. Several tools for coding agents already use
"spotter", so give the spelling when you say the name aloud.

## Repository

- `src/`, `tests/`: the tool.
- `docs/spec/spottor/`: its spec. Paths under `docs/drafts/` that the spec cites are on the
  [`drafts`](https://github.com/nikessel/spottor/tree/drafts) branch, with the design notes.
- `lints/`: the dylint lints that hold the DEV area's requirements; `lints/run.sh` runs them.
- `tools/convert/`: a one-off converter that brought the spec over from an earlier format.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in
spottor by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any
additional terms or conditions.
