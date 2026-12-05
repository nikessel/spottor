# Findings about toulmin 0.6.0, gathered during the rewrite

A working list, not part of the spec. Each finding is a problem met while using the old tool
(`a3aba30`) to spec the new one. A later spec session turns it into needs, requirements or
decisions, or drops it. The status of each one is noted here as it moves on.

## F1. The autonomy setup is not asked first

**Raised by:** nikessel, 2026-11-23, at the start of session 1.

**What happened:** the agent started the spec at `options:human_first` because the coordinator's
brief said so. nikessel was never asked. The level of autonomy changes everything that follows:

- at full autonomy, the agent could write the whole spec in one go;
- at `options:human_first`, it has to run question sessions.

**Wanted:** the first thing the agent settles on any new spec is the autonomy configuration: the
global default, and the areas or kinds of item that differ from it. This holds both for a spec
written before any code and for a spec added to an existing code base. The tool (its guides, and
what `init` says next) should tell the agent this is the first step.

**What the old tool has today:**

- `init` prints `next: add each system noun with toulmin term add` and says nothing about modes.
- `guide method` points to `guide modes` only under "How far the agent goes", not as a first step.
  `guide modes` says "If it is not clear which rung the human wants, ask", but only as a rule
  about ambiguity.
- There is no spec-wide default ceiling. Ceilings are set per area (`area edit --spec-ceiling`),
  and areas exist only after the first sessions. So the agreed level cannot be recorded before
  the first items are written. The only spec-wide setting is `spec edit --risk-binding`, which
  caps by risk, not by default.
- Modes are declared only on requirements. Needs, non-goals, decisions and assumptions carry no
  mode, though the same question (who wrote this, and how) applies to them.

**Status:** open; to be specced later.

## F2. `guide` needs a repository

**What happened:** `toulmin guide method` run outside a repository fails with "no `toulmin.toml`
or `.git` in /tmp or above it". The guide text is static and needs no repository.

**Status:** open.

## F3. What `facts_only` means

**Raised by:** nikessel, 2026-11-23 (session 0).

**What the old tool says:** the agent writes only what the human dictated, word for word, apart
from spelling and speech-to-text errors.

**Wanted:** the point of the rung is that every idea with an effect comes from the human, not
every word.

- The agent gives facts.
- Anything that goes into the spec or the code at this rung is the human's idea, built as close to
  the literal meaning of what they said as it can be.
- The agent may clean up the wording for clarity, and fixes transcription errors.
- It proposes no ideas of its own. It still raises a suspected error, as F4 asks of every mode
  (settled 2026-11-23: F4 wins over "no opinion on correctness").

**Status:** open.

## F4. Disagreement, in every mode

**Raised by:** nikessel, 2026-11-23 (session 0).

**Wanted:**

- In any mode, if the agent believes something is wrong, it raises it at once. Nothing known to
  be wrong is written into the spec.
- No mode defers the concern silently. A concern not yet settled is written down (for example, as
  a question item) so that it survives a cleared context.
- What the mode changes is how the right answer is reached, by the agent or by the human. The
  setting has two values:
  - **direct:** the agent says what is wrong and why;
  - **guided:** the agent says that something is wrong, gives the facts, and lets the human find
    the error, asking and researching as they need. It is slower, but the human understands
    more.
- Whether the tool records the setting in its types is still open.
- **This project:** guided by default. The agent says outright that something is wrong, but not
  why.
  - If the error is very obvious, it just says it.
  - If the error comes from information the human did not have or did not remember, it gives that
    information and asks the human to find the problem.
  - **Exception rule (2026-11-23):** it says the answer straight away when finding it alone would
    teach little, such as an answer that is only a matter of finding the right information. The
    agent finds information faster, and the human then works from it.
- So the setting needs exceptions, not just two values: guided, except where the work would be
  retrieval rather than understanding.

**Candidate need (stated as a goal, 2026-11-23):** both the human and the agent understand the
software better.

- An agent understands well when the spec is precise.
- So does a human, but a human understands more when allowed to struggle toward the answer, asking
  for facts and research, than when served it.

Earlier wording: the tool furthers a full understanding, for both the human and the agent, of
what the software should and should not do, and how.

**Status:** open.

## F5. Check-ins on what has been built

**Raised by:** nikessel, 2026-11-23 (session 0).

**Wanted:**

- Quizzes, questionnaires or check-ins, so the human remembers what has been specced and
  implemented: what was built, why it was built that way, and the pros, cons and trade-offs of
  each decision. Remembering it makes later changes better: they know what to reuse and what to
  rewrite.
- The agent may gather the facts again, but does not give the answers unless the human says they
  want to skip the check-in.
- How often check-ins happen is a setting.
- Higher autonomy warrants more check-ins: the human wrote less of it.
- Possibly enforced, as a setting. The tool could warn or remind the agent how much work has been
  done at a given level since the last check-in.
- **This project:** check-ins are on. The agent picks how often, after a substantial amount of
  work, not after sessions where nikessel gave every answer.

**Status:** open.

## F6. Risk is relative, and autonomy is tracked, not enforced

**Raised by:** nikessel, 2026-11-23 (session 0).

**Wanted:**

- **Risk nests.**
  - A spec has a criticality set by its industry: avionics against a browser's styling.
  - An area's risk is relative to its spec.
  - A requirement's risk is relative to its area.
  - Even a low-risk part of an avionics spec weighs more than the highest-risk part of a browser
    app.
- **Risk and levels change over time.** The changes are recorded in source control.
- **Following a mode cannot be enforced on the agent,** beyond prompts and perhaps hooks. The tool
  can enforce a requirement's declared mode against a ceiling, but not that the agent kept to it.
- **Enforced where possible (2026-11-24):** spottor refuses a write that records a mode the
  autonomy setup does not allow, for example a requirement recorded as implemented at a level the
  agent may not use. What it cannot check (whether the declared mode is true) stays tracked.
- **Modes and risk stay in the types for traceability.** The value is the record of each judgement
  call. With git history, it later allows statistics: did autonomously written parts have more
  defects, and how much faster were they?

Note: the container's `lumi:spec` hook already makes the agent read `guide <kind>` before
`toulmin new` (it fires even on `--help`). That is one existing example of a hook enforcing a
working rule.

**Status:** open.

## F7. Types or guide

**Raised by:** nikessel, 2026-11-23 (session 0).

**Principle:** a rule goes into the tool's types when it can be enforced, or when the audit trail
is wanted. Otherwise it goes into the guide as prose.

**Guide only** (dynamic, set by the human during a session):

- how many questions in a batch;
- how many items to review at once;
- how many options to give, and how much trade-off detail.

These depend on the person, the question, and the time of day. The guide should give the agent
things to weigh and say the human may tell it otherwise. Among those things:

- attention fades over time on task;
- other sessions may be waiting on this human;
- switching between sessions has its own cost.

Research on sustained attention finds a vigilance decrement within 10–30 minutes on one task. It
measures watchfulness, though, not deliberate decisions, and studies of decision fatigue are
contested. So the research gives no firm number.

**Status:** open.

## F8. Modes change over time, globally and per area

**Raised by:** nikessel, 2026-11-23 (session 0).

**Wanted:**

- The default and the level of any area can be raised or lowered as the project goes on. One
  example: an area turns out to be critical and is tightened. Another: an area turns out to be
  secondary, because another part bears the correctness, and is loosened.
- Related to F1: the old tool has no spec-wide default to change.

**Status:** open.

## F9. Defaults for options

**Raised by:** nikessel, 2026-11-23 (session 0).

**Wanted:**

- Under `options` and `recommend`, the old tool's approach (more generally, the existing approach)
  is included as one option by default. It is left out only when the conversation has settled
  against it.
- The number of options and the depth of detail are the agent's call, and the human asks for more
  or less.
- By default, the agent phrases each item in the controlled language. It knows the vocabulary
  better than the human does, and the human reads the result.

**Status:** open.

## F10. Deleting items, with tombstones and reasons

**Raised by:** nikessel, 2026-11-23.

**What the old tool does:**

- An item leaves force only by being superseded or withdrawn, and the file stays in the spec.
- Its guide says never to delete a file.
- `cause` records a typed cause for a retired item.

**Wanted:**

- An item can also be deleted.
  - Its id is never reused: a tombstone records that the id was used.
  - Git keeps the content.
- Withdraw only when the withdrawn item should stay readable to future readers. Otherwise delete
  it. A retired item kept in the spec is, at best, context nobody needs, and at worst a cause of
  misunderstanding.
- Superseding (replacing an item with another) stays.
- **Withdraw is removed (2026-11-23).** With retired items in hidden files, withdraw and delete
  would be the same act, so there is only delete.
- Each of withdraw, supersede and delete records a reason.
- **Retired items leave the main files (2026-11-23).** Tombstones and superseded items move to a
  hidden dot file (or files) that the tool still reads. The main spec keeps only the items that
  are live, such as the replacement, so it does not clutter over time. This holds for every kind,
  needs included.
- **Questions** can simply be deleted once settled.
- Open: where withdrawn items go, since a withdrawn item is kept precisely so that it stays
  readable.
- **Retired is one general concept (2026-11-23),** reused for tombstones, superseded items and
  possibly other things later, rather than a separate mechanism for each.

**Status:** open.

## F11. The agent commits its options before the human answers

**Raised by:** nikessel, 2026-11-23.

**Wanted:**

- Under `human_first`, the agent writes its options down before the human answers, so they cannot
  be shaped by the answer. Afterwards they are compared: did both arrive at a similar conclusion,
  and where do they differ?
- The old tool's `human_first` only says the human commits first. It says nothing about the agent
  committing too.
- **This project:** the options for each batch are committed under `docs/drafts/options/` before
  the questions are asked. The commit shows they came first. nikessel does not open the file
  before answering.

**Status:** open.

## F12. Speed in practice

**Raised by:** nikessel, 2026-11-23.

The old README claims about 150 ms per check in a release build on about 300 items. In nikessel's
use, though, the old tool took a long time to load its files. Speed is a need of the new tool, not
a non-goal. The case where it was slow is still to be found and measured.

**Status:** open.

## F13. The subject of a requirement

**Raised by:** nikessel, 2026-11-23.

**What the old tool does:** the check (L05) refuses anything but `the <system> SHALL`, where the system is a term of
kind system. The old spec uses one system, "the tool", everywhere.

**Wanted:**

- `the` is not forced: a proper name such as `toulmin SHALL …` is possible.
- Whether there is one system or one per area is perhaps a setting per project.
- Research is in `briefing-01b-subjects.md`.

**Consequence here:** this spec is written with 0.6.0, so its statements must use
`the <system> SHALL` whatever the new tool decides.

**Status:** open.

## F14. Anchors to any file

**Raised by:** nikessel, 2026-11-23.

Code comes first, but an anchor could in principle point to any file, documents included. The old
tool anchors non-Rust files only whole, by their bytes.

**Widened (2026-11-23):** an item references content, not code. Example: a requirement that there
is a privacy policy saying such and such, met by a markdown file in the repo that is served, by a
link, or by the code that generates the page. So an anchor names a file or a part of a file, and
the tool hashes that part and reports when it changes. (See F21.)

**Status:** open.

## F15. Needs too vague to act on

**Raised by:** nikessel, 2026-11-23, on reading the old needs in full.

**What the old tool has:** need 001 says only "The tool SHALL report drift." "Drift" is not a
term in the old dictionary. What it means is carried by the title ("The spec does not drift from
the code") and the rationale, not by the statement.

**Wanted:** a need states what is wanted specifically enough to be judged on its own. A one-word
object such as "drift" is not enough.

**Needs are about why; requirements are about how (2026-11-23).** The agent's first draft of
needs let mechanisms creep in (cascading config, reading each file once, never reusing an id). The
guide should make the line plain: a need says why something matters to a user; a requirement says
how the tool meets it. Example: the need is that the tool runs reasonably fast; reading each file
once is a requirement under it.

**Status:** open.

## F16. What a non-goal is for

**Raised by:** nikessel, 2026-11-23, on reading the old non-goals.

**Principle:** a non-goal names something a builder (in practice, the agent) is very likely to
raise or to build unless told not to. It is not a record of every option rejected in design;
those belong to decisions.

**What went wrong in the old spec:**

- The agent wrote non-goals on its own, with too much automation, and did not step back to ask
  whether each one was needed.
- 002 ("checks the words and the links of each item, and not what a statement means") mixes a
  requirement (checks words and links) with a non-goal (meaning). The non-goal half is weak too:
  no builder is likely to try to check meaning with deterministic code.
- 003 (no proof that a person read the code) guards against something no builder would try, and
  that has no obvious way to be done.
- 006 says the tool *lets* two requirements anchor the same code. That is a permission, stated as
  a non-goal. nikessel agrees with the behaviour; it is not a non-goal.
- Several others (the server and lens group, 007) read as design choices rather than likely
  assumptions.
- One good example: 001, "no support for old files". A builder writes compatibility code unless
  told not to. (It is reversed for the new tool: see F17.)

**Fact about the old shape:** each old non-goal already carries an `inference` field, the wrong
conclusion a builder would draw. So the shape matched the principle; nothing asked how likely
that inference was.

**Wanted in the guidance:** principles, not lists of cases. Principles do not go stale and they
generalize. The guide for non-goals should state the test (would the builder likely do this
unasked?) rather than examples to copy.

**Status:** open.

## F17. Versions, format changes and migration

**Raised by:** nikessel, 2026-11-23. Reverses old non-goal 001 ("loads only the files that its
own version writes").

**Wanted:**

- The tool follows semantic versioning, starting at 0.1.
- A change to the on-disk format is either compatible or breaking, and is versioned as such.
- A `migrate` command moves a spec forward where that can be done automatically.
- Where it cannot, the tool provides guidance for upgrading as a conversation with the agent.
- The spec records, once, at its top level, the version of the tool that wrote it. The tool
  overwrites that record when it runs, so the record can be used to tell whether a breaking
  change is to be expected.

**Related, in the old tool:** `toulmin.toml` has `requires = "0.6.0"` (need 020), a pin the
config's author sets by hand. That is a separate record from a version the tool writes itself.

**Open points:** see the session 1 batch 2 follow-ups in `session-01-answers.md`.

**Status:** open.

## F18. A change in meaning gets a new id

**Raised by:** nikessel, 2026-11-23, on old need 002 ("keep the meaning of every id").

**What the old tool does:**

- `status supersede --by NEW` keeps the old item, its id and its text, marked superseded. The
  replacement is a new item with a new id. So supersede does not change what an id means.
- `edit --statement` rewrites the central sentence in place, under the same id. Nothing stops a
  change of meaning there. The only safeguard is that each link stores a hash of what it cites, so
  the items that rest on the edited one must be reviewed (`ack`). Nothing outside the spec
  (commits, documents) is told.
- Need 002's requirements cover ids that vanish or are renumbered, not edited text.

**Wanted:**

- The guide advises against changing an item's meaning in place. An edit only rephrases. A
  substantial change deletes the item (or supersedes it) and adds a new one with a new id.
- Git history shows when a citation was made, so a reader can tell which version it meant; the
  advice still stands.
- **Decided (2026-11-23):** the `edit` command is replaced by one whose name says that the purpose
  of the item does not change: it rephrases, or adds information. `rephrase` is the working name;
  the final word is open.
- Open: whether the items that cite a rephrased item are told.

**Status:** open.

## F19. Any directory, with configuration that cascades

**Raised by:** nikessel, 2026-11-23, on old need 015 ("any repository, given only a config").

**What the old tool does:** one `toulmin.toml` at the repository root, found by walking up from the
working directory to the nearest config or `.git`.

**Wanted:**

- The tool works in any directory of a repository, and a repository can hold several specs in
  several directories. A large code base may need several.
- Configuration cascades, as Cargo's does: the tool reads the config in the current directory, then
  each one above it up to the top of the git repository. Higher files hold wider defaults; lower
  files hold more specific settings.
- The file is TOML, in either of two places in a directory: `spottor.toml` or
  `.config/spottor.toml`. Both in the same directory is an error; different directories may use
  different places. This repository uses the visible `spottor.toml` (settled 2026-11-24).

**Facts:** Cargo reads `.cargo/config.toml` in the current directory and every parent, up to the
filesystem root and the home directory, with nearer files winning. cargo-nextest uses
`.config/nextest.toml`, one tool's file in a shared `.config/` directory.

**Status:** open.

## F20. A spec rename is refused when the spec already has errors

**What happened (2026-11-23):** `toulmin spec rename spottor` was refused with "the edit would add
these errors; nothing was written". The 8 errors were the C01 errors the spec already had. Under
the new path they counted as new. The spec was not on the base revision yet, so it was moved by
hand with `git mv`, and no `formerly` was recorded.

**Wanted:** an error that only moves with a rename is not a new error.

**Status:** open.

## F21. Anchoring parts of files

**Raised by:** nikessel, 2026-11-23.

**Wanted:**

- An anchor can name a range of lines. Only those lines are hashed, and only as much of the file
  as that needs is read.
- Each file is read from disk once per run and cached. The tool assumes nothing on disk changes
  while it runs, unless it is itself writing.
- Text added after the range does not trigger. Text added before it shifts the lines; the tool
  should tell a shift from a change to the anchored text, perhaps by recording the offset.

**Facts:**

- A file on disk has no index of its lines. To find line N, a program reads from the start and
  counts newlines. A recorded byte offset lets it seek straight there, but text inserted before
  the range moves byte offsets as well as line numbers.
- The old tool anchors Rust by symbol (`FILE::SYMBOL`), which survives a shift, and other files
  only whole.

**Leaning (2026-11-23):** relocate on mismatch. If the hash of the recorded range does not match,
search the file for the same block; if found, treat it as moved and record the new start line, so
the search is not repeated. Asking git was judged too heavy.

**The agent's view (F25):** see the session 1 batch 3 options file. Open points raised:

- Recording the new start line is a write. If `check` does it, a check in a hook or in CI changes
  the working tree.
- A block that appears twice in the file cannot be relocated without guessing.
- Where a file has structure (a symbol, a markdown heading), anchoring to the structure needs no
  relocation.

**Settled (2026-11-23):** `check` stays read-only. Anything it finds that can be fixed
automatically is fixed by a separate, general write command (working name `fix`), not one per
case: relocated ranges, the version record and automatic migrations alike. Duplicate blocks are
reported, not guessed, and a range in a structured file is anchored by its structure.

**Changed (2026-11-24):** not a separate command. `check --fix` applies the fixes, as
`cargo clippy --fix` does (F31). "`fix`" elsewhere in these findings means `check --fix`.

**Links:** no anchors to links (URLs) for now; they can be added later. If ever added, no fetching
in the foreground.

**Status:** open.

## F22. Long output goes to a file

**Raised by:** nikessel, 2026-11-23.

**Wanted:** the tool does not force a lot of context on its caller. When the output would be too
long, it writes it to a file and says where, so the agent can search it.

**Fact:** Claude Code already does a version of this for any tool. Output over a limit is saved to
a file and the agent is given the path. The tool doing it itself also serves other agents and
people.

**Status:** open.

## F23. No compatibility on disk before the first release

**Raised by:** nikessel, 2026-11-23. Amends F17.

**Non-goal:** until spottor is published on crates.io, it keeps no compatibility with files that
an earlier build wrote. A builder would add it unasked (F16's test), so it is a real non-goal.
Versioning, the version record and migration (F17) apply from the first release.

**Status:** open.

## F24. Commit on a solid basis, or accept the risk on the record

**Raised by:** nikessel, 2026-11-23, correcting the README story.

**Wanted:** the tool helps correct course before decisions lock in. When a decision is committed,
it rests on a solid basis, or the author accepts on the record either that no more solid basis
can be had, or the risk of going on without one.

**Note on the analogy:** the error in degrees does not grow. The distance off target does, and with
it the work of correcting, the longer the voyage goes on.

**Status:** open.

## F25. After the human answers, the agent says what it would have recommended

**Raised by:** nikessel, 2026-11-23.

**Wanted:**

- When the agent gives options without a recommendation and the human answers, the agent then
  says what its recommendation was, and whether the answer changed it.
- If it still differs from the human's answer, the agent says why it recommended the other option,
  and says plainly if it believes the human is wrong or has missed something.
- The aim is always the most correct spec. The mode only changes how automatic the path to it is.
  The human never silently picks an option the agent disagrees with.
- **This project:** the agent's recommendation is written into the committed options file before
  the question is asked (F11), so what it says afterwards can be checked.
- **Where it lives (2026-11-23):** in the guide, as how an agent acts at the `options` rung. Not in
  the agent's own memory.
- **Where `options` stops paying off (left to the agent, 2026-11-24):** the human answering first
  pays off for a judgement about purpose or trade-offs that the human will have to explain or
  defend, where producing the answer is where the understanding forms. It does not pay off where
  the answers are found by search or recall, picking from a list teaches as much as producing one,
  and a wrong pick is cheap to change. There the agent gives options first (F4's exception). A
  name that carries design, as retire against delete did, is a design question and stays at
  `options`; a name with no design in it goes options first. This goes into the guide.

**Status:** settled.

## F26. The spec's own files and anchored files need different words

**Raised by:** nikessel, 2026-11-23, after N26 was misread as being about anchored files.

**Wanted:** the vocabulary has one term for the files that make up a spec and another for the
files that items are anchored to. "A file of a spec" was ambiguous between them.

**Decided (2026-11-24):** "spec file" for a file of a spec, "content file" for a file that items
govern (option A). Content that an anchor selects, which may be part of a file, is "content".

**Status:** settled.

## F27. The first migration: `toulmin.toml`

**Decided (2026-11-23):** `toulmin.toml` keeps its name while the spec is checked by 0.6.0, which
hard-codes the name (`src/config.rs:47`). Moving it to spottor's own config is the first migration,
once the new tool writes its on-disk format.

**Status:** settled for now.

## F28. Anchors use git's hashes

**Raised by:** nikessel, 2026-11-23; refined 2026-11-24.

**Wanted:**

- **Directory anchors:** an item can anchor a directory, and any change in it fires. Always
  recursive, as a git tree is. There is no "top level only": to govern only the top level, anchor
  the files and directories in it one by one.
- **Git's hashes where git has them:** a directory is compared by its git tree hash and a whole
  file by its git blob hash.
- **Inside a file** (a range or a structure), the tool hashes the part itself, with git's blob
  algorithm, through gix.
- **Both SHA-1 and SHA-256,** since git is moving to SHA-256 as the default (Git 3, per
  nikessel).
- **gix, low-level crates only:** the basic types and hashing, not the whole gix crate set.
- **Anchors compose:** one item can anchor any mix of directories, files and parts of files. What
  it governs is the union of them.
- **An item's anchors form a git tree (2026-11-24):** one entry per anchor, each with its own hash,
  so a report says exactly which anchor changed, and the tree's hash compares the whole item at
  once. A part of a file is an entry whose blob is that part's content.
- **What is compared is configurable (2026-11-24):** the working tree, the index, or the last
  commit. The default is the working tree, because a tool that does not fire on a file just
  edited would surprise its caller.
- **spottor's own index (2026-11-24):** where git's index has a hash spottor can trust, spottor
  uses it. Where it does not (a file edited but not staged, say), spottor hashes the file and keeps
  the hash in an index of its own, in git's index format, without touching the repository's
  index. Once git's index has the file again, spottor uses git's entry and drops its own.

**Facts to weigh (raised 2026-11-23):**

- Git has tree and blob hashes for what is committed or staged. For edits not yet staged, a hash
  has to be computed by reading the file, which is what `git status` does. Git's index keeps file
  sizes and times, so it reads only files that look changed.
- A tree hash covers its subdirectories too. (Settled by dropping "top level only".)
- Reading git's objects means depending on git or a git library.

**The index model (nikessel, 2026-11-24):**

- **One kind of entry for any content.** An entry holds the hash of some bytes; it does not care
  whether they are a whole file or a part of one. The source of the bytes is abstracted out.
- **Entries are durable and maintained.** They stay on disk until no longer needed. An entry for a
  part of a file is never replaced by git, since git never hashes part of a file; it goes only
  when its anchor goes. Removing an anchor removes its entries.
- **Invalidation is its own concept.** What ends an entry: git's index having the file, the anchor
  being removed, or the content moving (a renamed file, a relocated range).
- **Renames:** do no better than git. nikessel's first view (detect `git mv`, but not a plain
  rename) rests on a premise that does not hold; see the facts below.
- **Where:** inside the repository, with no ignore rule to maintain, and never in the user's cache
  directory.
- **Writes are typed.** The type system tells a write that changes the working tree from one that
  does not. A check command cannot write a file that git tracks, except under `--fix` (F31).
- **Filters:** spottor applies every filter git would (line endings, `ident`, working-tree
  encoding, filter drivers such as Git LFS), so the same file gives a hash byte-identical to
  git's.

**Facts on renames (2026-11-24):** git records no renames. `git mv a b` is a plain rename followed
by staging both paths, so once staged, the two are the same to git. Git finds renames when it
compares two trees: an exact rename is a removed path and an added path with the same blob hash,
and a rename with edits is found by content similarity. So spottor can find exact renames the way
git does, once the change is staged or committed, whichever command made it.

**Facts on clones (2026-11-24):** git's index (`.git/index`) is never committed, pushed or cloned.
A clone writes a fresh one when it checks out the files. Tools that keep their own state in the
git directory include Git LFS (`.git/lfs`), git-annex (`.git/annex`) and git's own rerere
(`.git/rr-cache`). A linked worktree has a git directory of its own.

**Facts (2026-11-24):** gix-index 0.59 can build an index in memory, add entries, and write it to
any path, and it reads and writes git's tree cache. gix-hash 0.29 has SHA-1 and SHA-256, each
behind a feature flag. Comparing the working tree with an index is gix-status.

**Requirement (2026-11-24):** an entry written in the same timestamp tick as the file it hashes
can look current by size and time when it is not. Git hashes such entries again; spottor's index
does the same.

**Decided (2026-11-24, batch 6):**

- **The reviewed hash is in the spec files,** committed. spottor's own index holds only current
  hashes and can be rebuilt from the content at any time; keeping it between runs is for speed.
- **The index lives in the git directory:** `.git/spottor/` in a normal clone, and the worktree's
  own git directory in a linked worktree.
- **A rename,** found as git finds an exact rename once it is staged or committed: `check` reports
  the anchor as moved, and `fix` rewrites the anchor's path, as with a relocated range.

**Status:** open.

## F29. Version record: warn and fix, no pin

**Decided (2026-11-23):** no human-set pin. The spec records the version that last wrote it.
`check` warns when the spec was written by an older version, and `fix` migrates where it can (F21's
general fix command).

**Decided (2026-11-24), for now:** a binary older than the record refuses. Telling compatible
from breaking format changes is deferred: nikessel has a type schema crate, to be open-sourced
later, that can handle it properly. It is recorded as a deferred need (N24a in the needs draft).
Whether the item model has a "deferred" status is for session 2.

**Status:** open.

## F30. Who spottor is not for

**nikessel, 2026-11-23:**

- Small projects are not excluded. There, spottor is mostly a way to understand the code.
- Using it is a bet: on needing to explain the code, its reasons and its decisions; on the
  software being used; and on maintaining it. This rewrite is an example. It was not certain that
  a spec paid off, but the revisions before any code suggest it did, and coding at once would have
  built the wrong tool under the wrong name.
- Not for: getting something working to show as fast as possible, such as a demo, or experimenting
  without knowing yet what you want. Build that quickly. Once there is a market fit, come back,
  use the old code as a reference, and write a proper spec.
- **Where (2026-11-24):** both. A README section, "When spottor pays off", for a person deciding
  whether to adopt it; and guide text read at `init`, telling the agent to say once, on a project
  that looks like a demo or an experiment, that spottor may not pay off yet, then do what the user
  asks. The agent never refuses and does not repeat it.

**Status:** settled.

## F31. Fixes are a flag on `check`

**Decided (nikessel, 2026-11-24):** no separate `fix` command. `check` reports, and `check --fix`
applies whatever can be fixed automatically, mirroring `cargo clippy --fix`.

**What this changes:** the typed writes of F28 still hold: plain `check` gets only the write that
leaves the working tree alone (spottor's own index), and `--fix` adds the write that changes it.

**Fact:** `cargo clippy --fix` refuses to run when the working tree has uncommitted changes,
unless `--allow-dirty` (or `--allow-staged`) is given, so its fixes can be reviewed and undone
apart from the user's edits.

**Decided, then changed (2026-11-24):** first "as clippy", then, the same day: no `--allow-dirty`
flag at all. `check --fix` always runs, on committed and uncommitted files alike, since spottor
compares the working tree by default (F28). It lists each change it made.

**Status:** settled.

## F32. An id alone says nothing to a reader

**Raised by:** nikessel, 2026-11-24, on being asked about "N12".

**Wanted in the guidance:** an agent that mentions an item by its id also says what the item is,
unless the same message already did. A reader does not remember what an id stands for, and
looking each one up costs more than the agent spelling it out. This holds for the agent's
messages to the human, and is a principle for any text an agent writes about the spec.

**Status:** settled; goes into the guide.

## F33. Non-goals, judged (session 1 batch 7)

**nikessel, 2026-11-24,** applying F16's test (would a builder start building it unasked?):

- A modern agent given the spec would ask before building any of the brainstorm's candidates,
  except compatibility code, which it does add unasked (NG1 covers that).
- **Network access** is a non-goal anyway, so the spec also documents what spottor does not do.
  First worded as "nothing that is not deterministic"; narrowed the same day to "nothing that is
  potentially unreliable". The clock (review dates, triggers) and the local file system are
  fine. Tests set the clock and use temporary file systems. The non-goal says no network access,
  and a requirement says which inputs are allowed.
- **Why no daemon is needed yet:** git is fast without one by skipping work (the index's size and
  time cache, binary formats read in place). It adds an optional file-system monitor daemon only
  for very large repositories. spottor's extra cost is parsing (spec files, source structure,
  item text), which a cache keyed by content hash avoids for unchanged files.
- **Enforcing the autonomy setup** is wanted where possible, not a non-goal (F6).
- **A daemon or file watcher** is likely wanted later: a deferred need, not a non-goal.
- **Running tests or the build** is out of scope, but not written as a non-goal.
- The rest (LLM judging, generating code, the old tool's dropped parts, merging, a version pin,
  issue trackers, a GUI, other languages, shared items) are not written down.

**Status:** settled.

# Session 0 answers (the configuration of this project)

nikessel's answers, 2026-11-23. They cannot be recorded in the spec yet: see F1.

- **Spec text:** `options`, global default. nikessel answers first, but the agent commits its
  options to the repo before asking (F11).
- **Disagreement:** guided (F4).
- **Check-ins:** on; the agent picks how often (F5).
- **Code:** parked until the spec is further along. Tests are written at the same level as the code
  they test.
- **By kind of item:** no difference for now. Only spec and code differ.
- **Areas:** candidate subjects agreed: file format, CLI surface, controlled-language rules, code
  anchoring, check codes, rendering. Each area's level can later move either way.
- **Risk:** to be tagged, relative to area and spec (F6). A risk binding is not enforced on the
  agent.
- **Wording:** the agent phrases items in the controlled language.
- **No-ask work:**
  - adding plain words;
  - fmt and render;
  - briefings;
  - commits on the branch;
  - opening PRs;
  - logging findings here.
- **Question batches:** the first batch (14 questions) was too long for one sitting. Keep batches
  shorter.

## F34. Evidence of a need comes from users

**Raised by:** nikessel, 2026-11-24 (batch 9).

**Wanted:**

- A need is evidenced by users: research showing that someone needs it, or, better, real users
  asking for it. An author's wish is not evidence of a user need, though the author may be one
  user among others.
- spottor lets an author defer a need's evidence, or accept on the record that there is none
  (compare F24 for decisions). A need with only the author's word rests on low confidence until
  more data is gathered.
- The assumption a need rests on does not have to belong to an area (0.6.0 requires it). If
  requirements must belong to areas, a requirement's assumption probably belongs to the same
  area. For session 2 (item model).

**In this spec:** each need justifies 0.6.0's warning H25 (no evidence, no assumption) with the
shared reason `@one-user`.

**Status:** ruled in session 2 (batch 3). A need's grounds hold a confidence level and a reason in
plain text, and cite a report where research exists. The needs of this spec are set to low for
now. Confidence is judged against the spec's stated user base (F39). Needs and non-goals are
spec-wide; an assumption under a need is spec-wide too. The scale and the review point are asked
in batch 4.

**Batch 4 (2026-11-25):** the IPCC scale is kept, and the reason it was chosen can be backed by
research. The IPCC guidance has two measures, confidence and likelihood, and batch 3's "low" is a
confidence word; which one a need carries is asked in batch 5. A need's confidence comes back for
review at an event where one can settle it, and at a time only as a last resort; the author may
plan the event, such as a report to be written (F36, F40).

**Batch 5 (2026-11-25):** both IPCC measures, confidence and likelihood, become types reused
wherever something is graded (needs, research, possibly spikes), with their definitions written
down and explained in `guide`. A need's grades sit on its link to each user group (F39). Where
else the measures sit, and whether a likelihood may be left out, are asked in batch 6.

**Batch 6 (2026-11-25):** a likelihood is optional, and refused below high confidence, as the IPCC
defines it. The choice of the IPCC measures dogfoods itself: that they model confidence well is an
assumption resting on a research report, each with its own grades. That report is not written yet.
Where grades sit (items, links or both) is still open: nikessel asked for examples first.
Then (same day): probably both, and the type system says which items and links must carry a
grade and which carry none; a likelihood sits inside high or very high confidence so it cannot be
written below. The agent's design is in `options/session-02-batch-7.md`.

**Batch 7 (2026-11-25):** ruled as designed there. Statements about the world are graded (an
assumption, an active report, a need's link to a group); choices, definitions and plans are not.
The likelihood is optional at high confidence and above. There is no "not graded yet": knowing
nothing is very low. A lowered grade brings what cites it back for review; a raised one does not,
and "a grade rises to a level" is an event an item may wait on (F40).
A grade counts as lowered when either measure falls, a likelihood set to none included: better a
few false positives than a missed review. How a wait on a rising grade is kept from being
forgotten is asked in batch 7 (Q6, Q7).
Ruled the same day: an item resting on weak grounds waits on their rise or gives a reason why not,
refused or warned about by configuration (F42); every grade has a review point ending in a time,
and a review also asks whether the item is still worth keeping.

## F35. Robustness: git's bar, weighed by risk

**Raised by:** nikessel, 2026-11-24 (batch 10).

**Wanted:** spottor survives a crash or power loss in the middle of a write. For each of 0.6.0's
core dimensions, spottor does what git does, unless that is very complex and out of scope, and
the risk decides: spottor is not a database or a service, and a failed write is seen by the agent
or human, who runs it again. Where spottor does less than git, the spec says so and why.

**Applied (agent, 2026-11-24):**

- **Runs cut short** (crash, power loss, full disk): each file written beside the old, synced and
  renamed over it, as git does. Corner cut: a command that writes several files is not atomic as
  a whole; check and git show and undo a half-done command. spottor's own index is rebuilt.
- **Concurrent runs:** a lock file for writes, refused at once and naming the lock, as git's
  index lock; a stale lock is reported with how to remove it. Corner cut: reads take no lock.
- **Malformed files:** reported and never loaded in part, as git stops on a corrupt object.
- **Excluded:** clock jump (claims due early or late; file times trusted as git trusts them, with
  the same rare blind spot), CPU load (only slower), memory pressure (stops a run as a crash).

**Status:** applied as proposed; nikessel reviews in the rendered view.

**Check-in (2026-11-24, session 2):** asked about concurrent runs, nikessel answered that they are
out of scope: no lock, only a line in the docs that spottor assumes one run at a time, since a lock
brings stale locks after a crash. That contradicts the active dimension "Concurrent runs" (a write
lock, as git's index lock) and the git's-bar rule above. The agent believes dropping the lock is
wrong and gave nikessel the facts: agents issue tool calls in parallel, and `new` takes the next
free id. **Ruled the same day:** nikessel took the answer back. The lock stays as the dimension
says, a stale one reported as git reports its index lock.

## F36. Drift by content, drift by time

**Raised by:** nikessel, 2026-11-24, in the session 2 check-in.

**Wanted:**

- Content-bound and time-bound review are two ways of finding drift. Check content wherever it can
  be checked: the feedback is immediate and deterministic. A review date is for what no content can
  show false, and only because nothing else can flag it.
- "The world" was a confusing word for this, since the repository is part of the world too. What
  matters is only whether content can show a claim false.
- A review date has a cost: a claim that turns false a week after its review stays unseen until
  the next one. Time could also catch content drift, only slowly, so it never replaces hashing.
- The author of a claim sets its review time from how likely the claim is to change and what it
  costs if it does. A claim whose falsity would not hurt (agents running commands in parallel: if
  they stop, the lock is still sound) can wait long.
- Content outside the repository (APIs, web pages) could later be hashed too. That needs the
  network, a non-goal for now; if it is lifted, such content is checked as content.

**Applied (2026-11-24):** the review-date need was reworded to "each claim that no content can
show false", reviewed after a time an author sets, with the above as its rationale; the need that
keeps the spec and its content in step names the other as its time-bound pair. The meaning is
unchanged, so the id stays (F18). nikessel reviews in the rendered view.

**Events too (nikessel, 2026-11-24, batch 1 round 2):** 0.6.0 also brings an assumption back when
a named spike concludes or a named need comes into force. nikessel wants that in the needs: the
review-date need now says "at a point that an author sets", an event in the spec where one can
settle the claim, and a time only where none can.

**Status:** applied; the interval rule and the events go to session 4 (grounds and staleness).

## F37. Several parents, with the reason on the link

**Raised by:** nikessel, 2026-11-24 (session 2, batch 1 round 4).

**Wanted:**

- A requirement may refine several parents, so the parent links form a graph.
- Requirements with several parents can be reviewed as a set, and each extra parent link records
  why it exists. The reason is held on the link, not on the requirement.
- Links are types in their own right, like items, so the item types are reconsidered with links
  in them.
- petgraph is considered for holding the graph.

**What the old tool has today:** exactly one parent per requirement. Links already carry data (the
target's revision as last reviewed), stored in the citing item's file, but the graph holds one
generic edge record with a kind enum of 13 kinds, in its own `BTreeMap` adjacency with its own
Tarjan (briefing 2, "The links as a graph").

**Status:** ruled in session 2 (batch 1 round 4, batch 2). The first parent explains itself; each
extra parent carries a reason, required by its type, so one without cannot be written. The
rendered spec lists requirements with several parents; a parent's change brings the requirement
back; no standing notice. Links live in the citing item's file, a type per link kind; the graph
is built with petgraph. A general command to show parts of the spec with filters goes to
session 11.

## F38. Each area has its own words

**Raised by:** nikessel, 2026-11-24 (session 2, batch 3).

**Wanted:** areas stay, partly because each area has its own vocabulary. In db2, "commit" meant
committing a transaction in the part modelled on Postgres, and creating and hashing objects in the
part modelled on git. Two areas held the two definitions of the one word. So an area is a way to
split a complex spec, and its words are part of it.

**Status:** areas kept (session 2 batch 3). Where terms live (spec, area, built-in) and how an
area's definition overrides the spec's go to session 3.

**No clash across a dependency (nikessel, 2026-11-25, batch 4):** 0.6.0 lets an area read the
words of the areas it may depend on, and reports the same word defined in two of them as a clash.
So two areas may define one word differently only if neither may depend on the other. nikessel
rejects that rule: an area's words are meant to be understood only within that area, and
depending on an area does not mix the two vocabularies. In db2 the git part depended on the
Postgres part, and both defined "commit". For session 3: if an area reads only its own words and
the spec's, a word defined only in an area it depends on cannot be used in its statements unless
it defines the word too, or the word moves to the spec.

**Naming the other area's word (nikessel, 2026-11-25, batch 5):** as an engineer working on one
part would, the area names the other area's word so the two are told apart, such as "Postgres
commit", and may rename its own to "git commit", so the vocabulary is clear about both. Ideally a
word has one meaning in the spec. Where it cannot, a word might have a base meaning and
refinements for its contexts, possibly held in the type system. For session 3.

**Both sides qualified (nikessel, 2026-11-25, batch 6):** enforced. Within one area, if "Postgres
commit" exists, bare "commit" may not stand for git's commit; it is renamed "git commit". If one
word needs qualifying, both are qualified.

**Spec words by default (nikessel, 2026-11-25, batch 9):** a word goes in the spec's vocabulary
unless it needs more than one definition. An area defines a word of its own only where the word is
ambiguous across areas, and the guidance says so. "Confidence", "likelihood", "due", "fires",
"backstop" and "falls" are spec words until one of them needs a second meaning. 0.6.0's rule leans
the other way: a term goes in the area whose meaning it is, and in the spec only when it means the
same in every area.

## F39. A need's confidence is judged against a stated user base

**Raised by:** nikessel, 2026-11-24 (session 2, batch 3).

**Wanted:** how confident a spec is that users need something depends on who the users are. If
the user base is the author alone, the author's word makes a need near certain. If it is anyone in
the open-source community, one person's word makes it low, unless research backs it. So the spec
defines its user base, and each need's confidence is judged against it.

**Status:** ruled in session 2 (batch 4). User groups are a kind, and a need links to one or
more groups. For now the spec names the author's use as an internal design tool, and anyone using
spottor as an open-source tool, without being specific about who. Whether that is one group or
two, and whether the confidence is held per need or per link to a group, are asked in batch 5.

**Batch 5 (2026-11-25):** two groups: the author, using spottor as an internal design tool, and
anyone using it as an open-source tool. A need's confidence and likelihood sit on its link to each
group.

## F40. Deferral, brought back by an event

**Raised by:** nikessel, 2026-11-25 (session 2, batch 4), from when a need's confidence comes back
for review.

**Wanted:**

- Good tooling for deferring work. Not everything can be done at once: parts of the item model
  and design decisions get deferred, and often the code starts before the spec is finished.
- Nothing deferred may be forgotten. Every deferral says for how long, at the very least, and is
  ideally tied to an event instead. A time is the last resort, where nothing else can bring it
  back.
- The triggers are dynamic. For example, when one area is implemented, the design of another area
  comes due. An author may also plan an event, such as a report to be written, so that the event
  is the reminder.

**What the old tool has today:** an assumption comes back at a date, when a named spike concludes,
or when a named need comes into force (F36). A question may wait on a spike. There is no deferral
of an item or an area as such, and no event for "an area is implemented".

**Status:** open. What can be deferred and what a deferral holds are part of the item model and
are asked in session 2 batch 5. The events that can bring a deferral back go to session 4, with
due and waiting items. Whether code may start before this project's whole spec is reviewed (plan,
phase 2) is asked in batch 5.

**Batch 5 (2026-11-25):** a deferral may hold an event alone, with no time. Events may form a
chain with no cycles, and every chain must end in a backstop that is sure to fire, such as a
deadline for writing a report or for deciding not to. Deciding not to fires the event too, and
everything that waited on it then needs a decision. What can end a chain, and what can be deferred
(not answered in batch 5), are asked in batch 6.

**Batch 6 (2026-11-25):**

- Most things can be deferred, for as long as the author says, always with a fallback: a date or
  an event. An event is one generic concept, reused wherever something waits.
- A backstop is anything that fires by itself at a future date: a deadline, or a review on a
  schedule. Whether a chain with no backstop is refused or warned about is configuration.
- Code may start on an area before the spec is reviewed. spottor recommends, without enforcing,
  that a requirement and all it depends on be settled with reasonable confidence first. A spec is
  a living document: needs are found, areas come and go, requirements are deleted and new ones
  added, and building brings up what nobody foresaw. This project specs this far up front only
  because reference code exists and the aim is clear, and iterating on English is cheaper than on
  code. The plan's whole-spec review before code is no longer a hard gate.

**Batch 12 (2026-11-25):** what a deferral is beside the "later" state, what can be deferred,
which events exist, what happens when a deferral comes back, what a deferred item does while it
waits, and what a deferral records. Options in `options/session-02-batch-12.md`.

## F41. A place for loose findings and ideas

**Raised by:** nikessel, 2026-11-25 (session 2, batch 4).

**Wanted:** knowledge that comes up while discussing, before anyone knows whether it goes into the
spec, gets researched, or is dropped, needs a place. It is written down so a record exists, and it
can be removed without much fuss. This list of findings is an example of it, kept outside the spec
since 0.6.0 has no such kind.

**Status:** ruled in session 2 (batch 5). A finding is an item kind. It is deleted outright when
done with, not hidden, and git is the record. Findings share a file, maybe one per area and one for
the spec (storage: session 10). What deletion means for its id is asked in batch 6.

**Batch 6 (2026-11-25):** findings have no ids. They are sentences, temporary by nature, and are
deleted at will; a temporary id may be shown to find one, and may be given out again. Something
cited by id over weeks has outgrown a finding and becomes a question or a decision. This list is
such a case: its F-numbers are cited in commits, and its entries map to questions and decisions
in the new tool, not to findings.

## F42. One configuration for how strict each check is

**Raised by:** nikessel, 2026-11-25 (session 2, batch 7).

**Wanted:** several rules now end in "refused or warned about, by configuration": a chain of
events with no backstop (F40), an item on weak grounds that neither waits on their rise nor says
why (F34). These are one kind of setting, so they share one scheme: something like warn-on and
deny-on lists, with presets of what is refused and what is warned about, perhaps grouped by event
or by kind. Which kinds a check applies to is configured too, with a default.

**What the old tool has today:** each diagnostic has a fixed severity (E, W or H codes), and
`check --deny-warnings` raises every warning to an error at once. There is no per-check level and
no preset. For comparison: rustc and clippy set allow, warn or deny per lint and per lint group
(such as `clippy::pedantic`); ESLint sets off, warn or error per rule and shares presets through
`extends`.

**Status:** open; for session 11 (diagnostic codes and their format), with the defaults.

## F43. Churn is cheaper when an agent runs the tool

**Raised by:** nikessel, 2026-11-25 (session 2, batch 7).

**Wanted:** when weighing correctness against churn (reviews, waits, reasons to give), remember
that an agent running spottor absorbs much of the churn. spottor can accept more than a tool tuned
on human habits would, and the agent's own sense of what is too much comes from human data. So
defaults lean to the strict side: a few false positives over one missed review (batch 7 Q5).

**A fact to weigh (agent, F4):** what an agent can absorb depends on the mode. At
`options:human_first`, as every item of this spec is, a review that needs a judgment (is this
need still this likely for these users? does this decision still stand?) is the human's, and its
churn lands on the human. The agent absorbs the mechanical part: finding what is due, gathering
the facts, rewording.

**Status:** open; a principle for the defaults (session 11) and the guides.

## F44. Due items pull an author out of the area they work on

**Raised by:** nikessel, 2026-11-25, after the session 2 check-in.

**Wanted:** an author focused on one area should not be pulled away by events firing for unrelated
ones; switching context all the time is costly. The author also chooses when to run spottor, and
can set a review further out or defer longer when the churn is too much. Telling the agent to save
them for later leaves "how much later" open.

**What the old tool has today:** a due finding holds back no write, but the gate is strict and
fails on any due item in the spec, whatever area the change touches.

**Status:** deferred (nikessel, 2026-11-25): an open question, whether to build anything for it
at all. No research and no investigation; wait until it is a real problem, or until the churn
itself is the reminder. **Review on 2027-01-25.** The batch 8 options stay unanswered until then.
0.6.0 could not hold this as a spec item: a question needs an area (this spec has none yet) and
carries no review date, so the date lives here and in the agent's memory, which is the kind of gap
F40 is about.


## F45. Autonomy is tracked against what it later costs

**Raised by:** nikessel, 2026-11-25, with the change of plan after session 2 (below).

**Wanted:** an honest record of how much of each item and each piece of code the agent decided,
so that, over time, one can compare the levels of autonomy by what they cost later: how much of
what was written at a higher level had to be revised or deleted, against what was written with
more human oversight. This project is the first test: its first sessions had close human
oversight, and the rest is written autonomously and reviewed after.

**What the old tool has today:** a mode is declared on requirements only, not on needs,
decisions, questions or assumptions (F1). `causes` totals retirements by cause, but nothing ties
a retirement or a revision to the mode the item was written at, and git history holds the
revisions without saying why.

**Status:** open; for the automation topic (session 8, provenance and modes), which nikessel leads
before the rest is written autonomously.

## F46. Time is measured by the tool, not estimated

**Raised by:** nikessel, 2026-11-25, after asking how long the spec would take.

**Wanted:** spottor measures how long work takes from what is logged, so that an estimate is
judged by neither the human nor the agent but computed from the record. Examples: how long a need
takes to settle, how long a requirement takes to implement on average, and whether a requirement
should be split. Working days are a poor measure: the human runs several sessions at once and is
not always focused on one, so some measure of focus is wanted as well.

**What the old tool has today:** nothing. The only times are status dates and review dates; git
holds commit times.

**Status:** open; research started (`evidence/research-02-time.md`). nikessel wants it to be a
large part of the human-led day.

**Ruled (nikessel, 2026-11-25), after the research:**

- Manual tracking is the only real way. Reading and dictating are active too, and neither leaves a
  trace: a message sent is not a sign of activity, and the gaps before it are not idleness.
  Claude Code's active time counts the agent's work, which is not wanted.
- spottor has one command, a simple toggle: the human is active now, or no longer active. The
  human binds it to a keyboard shortcut; habit makes it cheap.
- Tracking is configurable: off, or on. When on, it may also be enforced: a change at any mode
  other than autonomous needs the human to be active while it is made.
- No integration with Claude Code's messages. The transcripts can be used afterwards to check
  whether the human remembered to toggle.
- Whether sending a message ends the active period is decided later, outside spottor's code;
  spottor only toggles and logs.
- The log is in git somehow, but designed so that it does not grow as one file appended to on
  every commit.
- Tracking is best effort. People forget, this project's author and other users alike, and that
  is fine: they get a worse estimate. spottor gives what help it can, such as refusing writes at a
  mode other than autonomous while no one is active.

**Batch 11 (2026-11-25):** the log is part of the spec, one file appended to unless that proves a
problem. Active is one global state; a period is a time window and nothing else, and what it was
spent on is inferred from git history. A configurable timeout, 30 minutes by default, may be
turned off; toggling on while active resets it. Thinking counts as active, and an explicit toggle
off is better than the timeout. Reads and writes done with a human are warned about or refused
while the human is not active, by configuration.

**Batch 11 follow-up (2026-11-25):** one repository may hold several specs; a file in the git
directory, beside the index (now keyed by spec), says which spec is worked on, and working on
another is refused or switches it, by configuration. Logs from several branches or containers are
merged, and overlapping periods are a conflict, or else a warning or refusal from spottor.
Enforcement covers writes only for now. A period records whether it ended by the toggle or by the
timeout.

**Batch 11 follow-up 2 (2026-11-25):** a run covers the specs at or below where it is run, as
cargo does: one spec inside its directory, every spec at the root. Opening a rendered view could
count as activity; deferred with the views (session 12, at the latest 2027-01-25).

**A fact on growth (agent, 2026-11-25):** a test repository with one JSON-lines file appended
once per commit, 1000 commits, reached 68 KB of file and 12.2 MiB of loose objects, since each
commit stores the whole file again. After `git gc` it packed to 282 KiB, as git stores the
versions as deltas. The cost that stays is per commit: hashing and compressing the whole file,
and an append at the end of one file conflicts when two branches both append.

## Change of plan (2026-11-25)

nikessel, after session 2's answers and the area agreement: the spec takes too long at this rate
(the agent put sessions 0 to 2 at about 18 active hours from commit times, and the rest at
about two weeks; `research-02-time.md` later showed that commit spans overstate the human's time,
which comes out between about 1 and 11 hours a day depending on the idle threshold), and the tool is
needed for other projects.

- About one more day led by nikessel, on deferral and automation (F40, F45), with time tracking
  (F46).
- Then the agent writes the rest of the spec alone, research and spikes included, inferring what
  nikessel would have decided, in a structure based on how sessions 1 and 2 ran. All of it is
  marked as written autonomously.
- nikessel reviews the spec after, for anything that stands out.
- The code is then written autonomously and marked so. Review dates are set so the spec and code
  come back for review.
- Everything is recorded honestly, so that the cost of autonomy can be compared later (F45).

**Refined (nikessel, 2026-11-25, later):**

- The agent notes down the decisions it is least sure of. nikessel expects spottor itself to
  support this, through what a decision already records (its options, why each lost, its grounds).
- The autonomous part puts first what the new tool needs to take over its own spec (plan session
  14, bootstrapping), so that the work moves to spottor as soon as possible, uses its features, and
  finds its issues early.
- nikessel still checks in and guides from time to time, without leading. No review date is set
  for now.
- Order: finish session 2 (batch 10, then its items), then the rest of the human-led part, then
  automation (F45).

## F47. Every kind of item carries a mode

**Raised by:** nikessel, 2026-11-25, with batch 10.

**Wanted:** decisions carry a mode, and so does everything else: an agent may write a whole spec
end to end and build it, run spikes, write reports and take decisions on its own, and all of that
comes down to the mode, so it is tracked (F45). Attribution (who wrote it) is wanted too, or the
mode alone.

**On the agent's decisions:** a decision carries no grade (batch 7); its grounds do. When the agent
decides for the human, it rests the decision on its own claim about the world, "the human would
have chosen X", graded like any assumption. The choices the agent is least sure of then fall out
of the method, as the decisions resting on low grades, and can be found and reviewed first.

**What the old tool has today:** a mode on requirements only (F1). Assumptions carry a likelihood,
so 0.6.0 can already hold the agent's claim as an assumption a decision cites.

**Status:** open; for the automation topic (session 8). Until then, in 0.6.0, each decision the
agent takes alone cites such an assumption.

## F48. A spec cannot give a core term its own meaning

**Raised by:** the agent, 2026-11-25, writing the MODEL decisions.

**What happened:** 0.6.0 has `likelihood` as a core term, "how probable an assumption is, in one of
four words". spottor's spec means the IPCC likelihood, given only at high confidence or above
(MODEL-D011, MODEL-D012), and `term add likelihood` was refused. MODEL-R001 now cites the core
term, whose definition says something else, and the generated dictionary shows the core one.

**Wanted:** a spec can give a core term its own definition, recorded as such, so that each
statement is read by the spec's meaning (NEED-017). Or core terms are few and generic enough that
none needs it.

**Status:** open; for the controlled language topic (session 3). Until then the IPCC meaning is in
the definitions of `grade` and `confidence` and in MODEL-D011.

## Change of plan, again (2026-11-25, evening)

nikessel, replacing the autonomous part of the change of plan above:

- **Automation stays led by nikessel, in full:** modes, autonomy tracked against cost, every kind
  carrying a mode (F45, F47). Whether automation is an area of its own is open.
- **Everything else is not written autonomously.** The agent makes one quick pass over all the
  spec still needs, with little research, and writes it as a suggested spec in
  `docs/drafts/suggested/`, a draft, not spec items.
- **Each suggestion is triaged** by its risk and by how sure the agent is that nikessel would have
  chosen it. nikessel weighs in on the most consequential, reviews others quickly, and leaves some
  for later. The rest is then written by the agent as spec items, marked as such.
- **Batch 12 (deferral)** folds into the pass: its questions are among the suggestions.
- **The spec viewer** is a separate local repository that reads any spec given its path. It is
  not specced; a viewer may be added to spottor later.

## Change of plan, overnight (2026-11-25, 20:00 CET)

nikessel, after session 8's first batch was asked and before answering it ("I've changed my mind,
and I won't be working anymore today"; dictated as "changed my life"):

- **Automation is delegated too.** The agent answers session 8 as it believes nikessel would have,
  and rules the rest of the automation items the same way.
- **Then the agent writes the full spec and all the code, end to end,** as planned before (build
  order SG-BOOT-01; modes and the agent's own choices recorded honestly, F45, F47), with the state
  committed before it starts.
- **The agent notes the decisions it is least sure of.**
- **By 2026-11-26 07:00 CET:** the code implemented, the spec written in full and anchored, every
  warning fixed by the agent's judgement; the spec viewer shows the full spec as it is then,
  leading with what most needs nikessel's attention.
- **Two pull requests:** one with the spec, and one built on it with the code.

Everything written from here on is `autonomous`. Where the agent decides for nikessel, it records
how sure it is that nikessel would have chosen the same (F47).
