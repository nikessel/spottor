# Session 1: the agent's recommendations on the 27 old needs

nikessel asked for recommendations with rationale on this question (2026-11-23), so it runs at
`recommend`, not the project's default `options`. These are the agent's suggestions, to be gone
through together; nothing here is decided.

Counts from the old spec at `a3aba30`: 0 waivers, 0 measurements, and 37 of 239 live requirements
answer a condition.

| # | Old need | Suggestion | Rationale |
|---|---|---|---|
| 001 | report drift | Keep, reshape | The core of the tool. State what drift is: code tied to an item changed since it was last reviewed, or an item changed since its code was. |
| 002 | an id keeps its meaning | Keep, reshape | An id is never given to anything else (tombstones, F10), and a change in meaning gets a new id (F18). |
| 003 | one scope item per requirement | Drop as a need | A design rule about the shape of the tree, not something a user needs. Session 2 decides it. |
| 004 | show the grounds of each item | Keep | Knowing why an item exists and how sure it is serves understanding directly. |
| 005 | record non-goals | Keep, reshape | Add the test from F16: something a builder is likely to do unasked. |
| 006 | report a claim due for review | Keep | Distinct from 001: the world changes while no file does. Could merge into 004. |
| 007 | show the rules before writing | Keep, widen | The guides are how the tool reaches the agent: item rules, the method, and the autonomy setup first (F1). |
| 008 | one meaning per word | Keep, reshape | The need is that a reader reads each statement one way. How far the language is checked is session 3. |
| 009 | waivers | Drop | Never used in the old spec. A known gap can be a requirement that is in force but not built. |
| 010 | any language through a profile | Keep, reshape | Keep "any language"; widen to any file (F14). "Profile" is a mechanism, for session 6. |
| 011 | holds under each dimension | Drop as a need | Heavy machinery (C01 on every new spec) that 37 of 239 requirements answered. The guide can ask for conditions in the statement where they matter. |
| 012 | trust what is read from an edited file | Keep | Hand edits and git merges are certain. |
| 013 | plan before building | Keep, merge with 017 | This is the thesis: decide before the code. A plan must not read as a product. |
| 014 | a measurement is the same on any host | Drop | No measurement was ever written. Revisit if session 7 wants measurements. |
| 015 | any repository, given only a config | Keep | Needed for a public tool. |
| 016 | show code no item anchors | Keep | Answers the oversight problem directly: code nobody specified. |
| 017 | show items that still wait | Keep, merge with 013 | |
| 018 | list the items for a file | Keep | An agent changing code finds the spec about it. |
| 019 | any program reads the files | Keep, reshape | The need is that other tools, and people reading diffs, can read the files. JSON is a decision for session 10. |
| 020 | rules from the config (version pin) | Keep, reshape | Becomes F17: semver, the version record, migrate, guided upgrades. |
| 021 | answer at once | Keep | F12. Give a number, set in session 12. |
| 022 | read a spec in a browser | Reshape | Keep only "a person reads the whole spec as documents". Rendered markdown meets it; a browser is a later choice. |
| 023 | anyone serves a spec | Drop | Server: never in force, 51 requirements, Node at run time, a private dependency. |
| 024 | add a lens | Drop | As 023. |
| 025 | password on a domain | Drop | As 023. |
| 026 | limit the mode of each requirement | Keep, reshape | Record the autonomy setup (default, area, kind) and each item's mode; tracked, not enforced (F1, F6, F8). |
| 027 | spec for code that exists | Keep | In scope by F1. |

## Not in the old list, raised so far

- Understanding for both the human and the agent (F4).
- Check-ins (F5).
- Risk that nests (F6).
- Deleting with tombstones and reasons (F10).
- The agent's options committed before the human answers (F11).
