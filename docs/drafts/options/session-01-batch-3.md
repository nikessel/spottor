# Session 1, batch 3: the agent's options and recommendations, committed before nikessel answers

Unranked in the conversation. The recommendation for each is written here first (F25), to be
revealed after nikessel answers.

## Q1. Terms for the two kinds of file (F26)

- **A.** "spec file" for the spec's own files, "content file" for what items govern.
- **B.** "record" for the spec's own files, "source" for what items govern.
- **C.** "spec file" and "anchored file".
- **D.** "spec file" and "governed file".
- **E.** "item file" (one per item) plus "spec file" for the rest, and "content" for what is governed.

**Recommendation:** A, "spec file" and "content". "Content" is already the word nikessel uses
("we reference content and parts of content"), and it covers code and documents alike. "Anchored
file" (C) names a relation, and a content file can exist with no anchor yet, which is exactly the
case N14 reports.

## Q2. Withdrawn items

- **A.** Withdrawn stays in the main files, marked withdrawn: the one retired kind kept in view.
- **B.** Withdrawn goes to the hidden retired files like the rest; "readable" means `show` and
  rendering still find it.
- **C.** Drop withdraw: an item is either deleted (hidden, tombstone) or kept live with a note.
- **D.** Withdrawn goes to the hidden files, but the render lists it on a "retired" page.

**Recommendation:** C. Once retired items move out of the main files, withdraw and delete differ
only in what is kept, and F10's reason for withdraw (stays readable) is met by the hidden file plus
`show`. Two names for one act invite the agent to pick between them at random.

## Q3. The version pin and the version record

- **A.** Both: the human sets a minimum version in the config, the tool writes the record.
- **B.** Record only: an older binary that sees a newer record refuses.
- **C.** Pin only, set by the human; no record written by the tool.
- **D.** Record only, and `check` never writes it; only write commands update it.

**Recommendation:** A with D's rule. The pin covers a case the record cannot: a newer version
whose checks are stricter, with no write having happened yet. A record updated by `check` would
change the working tree in hooks and CI.

## Q4. Who should not use spottor

- **A.** A non-goal item.
- **B.** README advice ("when not to use spottor").
- **C.** Guide advice the agent reads at `init`, so it can tell the user.
- **D.** B and C.

**Recommendation:** D. By F16's test a non-goal must be something a builder would build unasked;
an audience is not built. But an agent asked to set up spottor on a small project should be able
to say it may not pay off.

## Q5. The configuration file name

- **A.** `.config/spottor.toml` (the shared `.config/` directory; cargo-nextest does this).
- **B.** `spottor.toml`, visible, like `Cargo.toml` and the old `toulmin.toml`.
- **C.** `.spottor.toml`, hidden, like `.rustfmt.toml`.

**Recommendation:** B. The config cascades, so it may sit in many directories, and a visible file
tells a reader of that directory that a spec governs it. A file under `.config/` in each
subdirectory is easy to miss.

## Q6. The token-saver joke in the README

- **A.** Yes, one line.
- **B.** No.

**Recommendation:** A, if it stays one line and is true. Draft: "spottor is also a token saver:
the cheapest code is the code you decided not to write."

## Relocate on mismatch (answered before this file; for F25)

**Recommendation:** not written down before nikessel answered, since the rule (F25) came with the
answer, so this cannot be checked. The agent's view: anchor by structure where the file has one (a
symbol, a markdown heading), and relocate on mismatch for plain line ranges. Relocation is
right for line ranges, with three points: the new start line should be recorded by a write
command, not by `check`; a block found twice must be reported, not guessed; and a range inside a
structured file is better anchored by its structure.
