# Briefing 1: needs, users, non-goals, systems

Source: `lumi-docs/toulmin-internal` at `a3aba30` (toulmin 0.6.0), its README and its own spec
under `docs/spec/toulmin`. Facts only; nothing here is a decision for the new tool.

## What the old tool says it is

The old README describes the tool as a specification written before the code, in a controlled
language: needs, requirements and their grounds, checked, then anchored to the code once the code
exists. A spec is a directory of JSON files, one per item. Every write goes through the command
line, which checks the whole spec as it would be after the write and refuses a write that adds an
error.

Its method guide names two kinds of reader. One is people who read and review the spec instead of
the code. The other is coding agents, which write every item through the tool. It also says when
not to use the tool: for throwaway code, where running the code shows whether it is right.

## Who uses it, as the old spec implies

- **An author** states what is needed, makes the rulings, and acknowledges reviews.
- **An agent** writes the items through the CLI, reads the guides, and offers options.
- **A reviewer** reads the rendered views (markdown, HTML, a browser server).
- **CI and hooks** run `check --deny-warnings --base` and refuse a push.

## The old needs, grouped (27 in all; 6 still `proposed`)

- **Spec and code in step:** report drift between spec and code; show code that no item anchors;
  list the items for a code file; show the work that still waits.
- **Trust in the text:** one meaning per word; show the rules before an item is written; trust
  what is read from hand-edited files.
- **Grounds:** show what each item rests on; report claims that are due for review; name
  enforcers, measurements and reports before they are built (proposed); measurements that give the
  same result on any host (proposed).
- **Scope:** tie each requirement to one scope item; let an author record non-goals; let an author
  waive a requirement.
- **Ids:** an id keeps its meaning once it is on the base revision.
- **Reach:** read any language through a profile; work in any repository with only a config file;
  any program can read the files; one rule set per repository (a version pin); answer at once.
- **Conditions:** record how each requirement holds under each dimension.
- **Browser:** read a spec in a browser; run the server with only config; add a lens; a password
  on a public domain (all four proposed, yet about 48 requirements under them are built).
- **Agents:** limit how far the agent goes per requirement; write a spec for code that already
  exists.

## The old non-goals (17)

Seven are general: no support for old files, no check of meaning, no proof that a review
happened, no test runs, no decisions read from outside the spec, requirements may share code, and
no count of requirements per need. The other ten are about the server, lenses and diagrams.

## The old systems and core dimensions

- The old spec's statements use "the tool" as their system.
- It answers 8 built-in core dimensions: clock jump, contention, CPU load, disk full, malformed
  input, memory pressure, power loss, and process crash. It includes only malformed input, and
  adds one dimension of its own: requests from a stranger, for the server. The other seven are
  excluded as "out of scope by choice" for a planning tool used in development.

## Strain worth deciding on purpose

- The scope grew a web server and TypeScript lenses that need Node and npm at run time and a
  private git dependency: 51 requirements and 10 of the 17 non-goals.
- Measurements and waivers have machinery and checks, but no item of either exists.
- Several needs stayed `proposed` while their requirements were built and active.
- The non-goal "no support for old files" sits beside schema shims for files written before
  modes and causes existed.
