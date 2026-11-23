# Session 1, batch 1: the agent's options, committed before nikessel answers

Unranked prompts; the real answer may differ. Written 2026-11-23, before the questions were asked
(see F11 in `../old-tool-findings.md`).

## Q1. Who the tool is for, and what it gives them that a markdown spec does not

Who:

- **A. A team of humans.** People review the spec instead of the code. An agent is a helper that
  fills it in.
- **B. A harness for coding agents.** The spec is the contract an agent reads and writes through
  the CLI, and the human approves. Humans are the audience for the views.
- **C. A human and an agent pair, with shared understanding as the aim.** Each side's
  understanding is an output in its own right (F4's candidate need).
- **D. Traceability for audit.** Regulated work, where the chain from need to code to test must be
  shown to someone outside.
- **E. A single developer's thinking tool.** A way to think through a design before building it.
  Others reading it is a side effect.

What a plain markdown spec cannot give (any mix):

- **Words:** a checked language, with one meaning per word and a fixed sentence form.
- **Ids:** stable ids that keep their meaning across renames and branches.
- **Writes:** a write is refused if it leaves the spec broken.
- **Drift:** reported when the code under a requirement changes, or when a requirement changes
  under its code.
- **Staleness:** reported when a claim's grounds go stale or come due.
- **Enforcers:** each rule names what holds it true, and the tally says how far the code has come.
- **Provenance:** the record of how each item was written (modes, risk) and of what was decided
  against.

## Q2. Which of the old groups of needs are needs of the new tool

For each group: keep it as it is, reshape it, move it out of the core, or drop it.

- **Spec and code in step (drift, coverage, `which`):**
  - keep;
  - keep drift but drop the fences and density budgets;
  - make the code side optional, so a spec can be used with no code at all.
- **Trust in the text (one meaning per word, the rules shown first, hand-edited files):**
  - keep;
  - keep a lighter language check with no part-of-speech dictionary;
  - drop the dictionary and check only the structure.
- **Grounds (evidence, assumptions, due claims, planned reports):**
  - keep;
  - keep with fewer kinds;
  - keep only decisions with their rejected options.
- **Scope (one parent per requirement, non-goals, waivers):**
  - keep;
  - keep, but drop waivers until one is needed.
- **Stable ids across renames:**
  - keep, with tombstones (F10);
  - keep but simpler: never rename, only supersede.
- **Reach (any language through a profile, any repo, readable files, version pin, speed):**
  - Rust only;
  - a real profile boundary from day one;
  - text anchors only (file plus a marker), whatever the language.
- **Conditions (dimensions and how each requirement holds under them):**
  - keep;
  - simplify to answers per area;
  - drop, and let non-goals and requirements say it in words.
- **Browser (server, lenses, HTML):**
  - keep in the tool;
  - move to a separate crate or tool that reads the files;
  - drop, keeping only markdown views.
- **Agents and humans (modes, ceilings, risk, adoption, check-ins, disagreement style):**
  - keep as the old tool has it;
  - extend to every kind and a spec-wide default (F1, F6, F8);
  - make it a first-class part of the tool, with check-ins and options committed first (F5, F11).

## Q3. Non-goals: what a builder would add that the tool has no use for

Candidates, each one a prompt:

- running the tests itself (the tool reads code, CI runs tests);
- checking the meaning of a sentence (with or without an LLM);
- a server, accounts or passwords;
- two writers at once (locking or merging);
- reading files written by an older version (migrations);
- an editor or GUI for writing items;
- syncing with issue trackers (GitHub issues, Jira);
- generating code or tests from the spec;
- several specs sharing items across repositories;
- natural languages other than English.

## Q4. The systems: what a requirement's subject names

- **A. One system, "the tool".** Every requirement says what the tool does.
- **B. Several systems by role.** For example: the checker, the CLI, the library API, the
  renderer.
- **C. Systems by deliverable.** One per binary or crate that ships.
- **D. Systems plus human roles as terms.** Author, agent and reviewer are terms, so needs can say
  "let an author …" and "let an agent …" precisely.
