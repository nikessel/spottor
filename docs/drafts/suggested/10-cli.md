# 10. The command line

The command surface, output and diagnostics. Rulings so far: `check --fix` instead of a `fix`
command, with no `--allow-dirty` (F31); typed writes, so plain `check` never changes the working
tree (F28); long output goes to a file (F22); one scheme for how strict each check is (F42);
defaults lean strict (F43).

## SG-CLI-01. The commands
- kind: decision
- area: CLI
- triage: review
- risk: medium
- confidence: medium
- lock-in: costly

About twenty commands, down from 0.6.0's forty:

| command | does |
|---|---|
| `init` | a new spec; leads with the autonomy setup (AUTO) |
| `new <kind>` | an item, one subcommand per kind with that kind's flags |
| `amend` | reword or add to an item (SG-IDEN-03) |
| `link` / `unlink` | add or remove a citation, a parent, an anchor (merges `dep`, `refine`, `anchor`) |
| `status` | move an item in its lifecycle: accept, supersede, delete, retire with a cause |
| `review` | record that an item was checked again (SG-GRND-04) |
| `defer` / `fire` | defer an act; fire a named event (SG-GRND-09) |
| `move` | to another area or a new number |
| `term` / `word` | the dictionary and the plain vocabulary |
| `check` | everything; `--fix`, `--base`, `--due`, `--area` |
| `show` | items with filters, one item with its links both ways (merges `list`, `trace`, `which`) |
| `render` | the markdown views; `--check` |
| `fmt` | canonical form; `--check` |
| `lint-text` | one text against the language |
| `guide` | the guide texts |
| `active` | the activity toggle (batch 11) |
| `stats` | modes, causes, time (merges `modes`, `causes`; AUTO) |

Dropped: `html`, `serve`, `lens` (SG-VIEW-01), `confirm`, `reject`, `inferred`, `adopt` (see
SG-CLI-09), `edit` (split by kind and into `amend`), `root` (configuration, SG-CONT-06),
`dimension` (in `spec`), `mode` in bulk (AUTO).

## SG-CLI-02. A write that adds an error is refused
- kind: decision
- area: CLI
- triage: auto
- risk: medium
- confidence: very high
- lock-in: cheap
- findings: F20

Every write is checked before it is written: if it would add an error, nothing is written and the
errors are listed. An error that only moves with the write (a rename) is not new. `--dry-run` shows
the diff of every file it would write. Kept from 0.6.0.

## SG-CLI-03. Each kind has its own subcommand and its own flags
- kind: decision
- area: CLI
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap

Follows MODEL-D002 (one type per kind): `new requirement`, `new decision`… and `amend` take only
the flags that kind has, checked by clap, so no command rejects a flag at run time (a strain of
0.6.0's `edit`).

## SG-CLI-04. Lint levels in the configuration
- kind: decision
- area: CLI
- triage: review
- risk: medium
- confidence: medium
- lock-in: costly
- findings: F42, F43

Every diagnostic has a code and a name (`L04 statement-too-long`), belongs to groups (by area, and
`strict`, `pedantic`), and has a default level: allow, warn or deny. `[lints]` in `spottor.toml`
sets a level per code, name or group, nearer files winning, as Cargo's `[lints]`. A preset
(`strict`, `default`, `relaxed`) sets a base. Some errors cannot be lowered: those that mean the
spec cannot be read right (a malformed file, a broken link). `--deny-warnings` stays for CI.

## SG-CLI-05. Output for people and for agents
- kind: decision
- area: CLI
- triage: review
- risk: low
- confidence: medium
- lock-in: cheap
- findings: F22

Diagnostics as rustc prints them (code, message, the file, a help line), colour only on a terminal.
`--format json` gives one JSON object per line for programs. Output longer than a limit (200 lines
by default, set in the configuration) goes to a file under `target/spottor/` or the git directory,
and spottor prints a summary and the path.

## SG-CLI-06. Exit codes
- kind: decision
- area: CLI
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap

0: nothing at deny level. 1: something at deny level (or due, with `--due`). 2: the command could
not run (bad arguments, an unreadable repository, a held lock).

## SG-CLI-07. Guides are built in and need no repository
- kind: decision
- area: GUIDE
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap
- findings: F2

`guide <topic>` prints text compiled into the binary and runs anywhere (F2). Every command's
`--help` ends with the rules for what it writes, as 0.6.0 does.

## SG-CLI-08. Hooks: the collision hook at init, the rest documented
- kind: decision
- area: CLI
- triage: later
- risk: low
- confidence: medium
- lock-in: cheap

`init` offers one hook now, the one that refuses a merge with colliding ids (SG-IDEN-02, ruled):
it installs it only if the user says yes. Other hooks are not installed: the guide shows a
pre-push hook and a CI step (`spottor check --deny-warnings --base <main branch>`,
`render --check`, `fmt --check`). A command that installs them can come later.

## SG-CLI-09. Adopting existing code comes later
- kind: decision
- area: CLI
- triage: later
- risk: medium
- confidence: medium
- lock-in: cheap

NEED-028 (a spec for content that already exists) stays a need, but its flow (0.6.0's inferred
items, `confirm`, `reject`, `inferred`) is not in the first release. Items read from existing code
are written like any other, with their mode saying so (AUTO). Comes back when a user brings an
existing code base, or at the first release review.
