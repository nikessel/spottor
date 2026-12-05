# The suggested spec of 2026-11-25, with its rulings

The drafts in `docs/drafts/suggested/` and session 8's first batch, as they stood when the agent wrote them as spec items on the night of 2026-11-25. Each item marked **Ruled** was ruled by nikessel; each ruled by the agent says so, with its confidence. This report is the evidence the decisions written from them cite.

---

### A suggested spec for the rest of spottor

A quick pass over everything the spec still needs, written by the agent on 2026-11-25 with little
research, as a draft and not as spec items (change of plan, "again", in `old-tool-findings.md`).
99 suggestions in 16 files. Read this page first: it says which ones need you.

### What is decided and what is not

Nothing in this draft is decided unless it says **Ruled**. Everything else is a proposal by the
agent:

- **decide:** a question for you. Each one states the question, gives lettered options with what
  each costs, and says which the agent suggests and why it is yours to settle. Answer with a letter
  or in your own words.
- **session:** settled in the automation session you lead.
- **review:** a proposal stated as the agent would write it. Read the one-liner; strike or amend
  what reads wrong. Silence lets it stand.
- **later:** put off, with what brings it back.
- **auto:** a proposal that follows from a ruling you already made (cited in it). The agent writes
  it unless a title reads wrong to you.

Each suggestion is also marked with **risk** (what a mistake costs, F6), **confidence** (how sure
the agent is that you would have chosen this; low means "ask") and **lock-in** (`one-way`: public
once released or once cited; `costly`: a format or code rewrite; `cheap`: a setting or policy).
Questions are ranked by risk, then by how unsure the agent is, then by lock-in.

### Decided by you (12)

- **SG-IDEN-02 Ids that collide across branches.** The main branch (by default the repository's
  default branch: `main`, else `master`) is the source of truth; ids made elsewhere are provisional
  and renumbered on merge; a collision stops the merge; `init` says so and offers a hook where git
  does not catch it. The agent added details to review: git already reports the common case as a
  conflict, and `origin/HEAD` is read first.
- **SG-STOR-01 The file format.** JSON, one file per item.
- **SG-RUST-03 Drift on a Rust symbol.** A change to its tokens, as 0.6.0: formatting, comments,
  doc comments and lint levels do not drift.
- **SG-RUST-01 Any language.** Rust ships; the configuration picks the profile per set of files
  (`.rs` reads as Rust by default); a user can add a profile for another language (how: SG-RUST-06).
- **SG-RUST-06 Parsers per file type.** A map of file types to parsers: bytes, built in (Rust only,
  ignoring what rustfmt changes) or a custom program over stdin and stdout. `.rs` defaults to Rust,
  the rest to bytes. Proposals to review in the item: extensions as keys, no daemon, a trust step,
  a cut-off.
- **SG-RUST-07 No formatter run by spottor.** The guide recommends running a formatter first, or a
  custom parser, or asking for a new built-in language.
- **SG-RUST-02 Dropped.** No logic for test files or features; a parser says which structures are
  tests, and spottor neither counts code lines nor runs tests.
- **SG-COND-01 Conditions as a checklist** for the spec and each area; no per-requirement answers.
- **SG-BOOT-02 A one-off converter** moves this spec from 0.6.0 to spottor.
- **SG-VIEW-04 Speed:** `check` under 1 s warm and 10 s cold, on 500 items and 10,000 files. The
  agent set the same bar, on your behalf, for 1,000,000 files and for write commands.
- **SG-GRND-07 Deferral and "later" are two things.** "Later" is a state; a deferral waits on one
  act for an item in any state.
- **SG-GRND-09 Events.** What spottor sees in the spec, and named events fired by hand, each with a
  backstop. Your concern (who remembers to fire one) has the agent's answer to review in the item.

### Decide now (0)

Every question put to you so far is ruled. What is left for you: the automation session, and the
quick review below.

### The automation session (8, led by you)

No suggestions are shown for these: the agent's options go into the batch files before you answer
(F11). SG-AREA-02 (is automation an area), SG-AUTO-01 (the rungs), SG-AUTO-02 (what carries a mode,
who wrote it), SG-AUTO-03 (the setup, first and over time), SG-AUTO-04 (the agent's own choices,
graded), SG-AUTO-05 (risk, nested), SG-AUTO-06 (autonomy against cost), SG-AUTO-07 (disagreement
and check-ins).

### Quick review (35)

Worth a closer look, in this order:

1. **SG-IDEN-01 The id grammar**, with ids for user groups and reports. (one-way)
2. **SG-LANG-05 Statement shapes by kind:** needs written as "A developer can…", not "The tool
   SHALL let…". Rewrites the 30 needs. The agent is least sure of this one among the reviews.
3. **SG-LANG-04 The subject of a statement:** the product by its proper name, systems declared.
4. **SG-CLI-01 The commands:** about twenty, down from forty; what merges and what goes.
5. **SG-CLI-04 Lint levels in the configuration** (F42), as Cargo's `[lints]`.
6. **SG-STOR-02 The layout of a spec.**

The rest, by file: areas (01), language (03), grounds and deferral (04), content (05), identity
(08), storage (09), CLI (10), views (11), verification (12), bootstrapping (13), guidance (15),
model (16).

### Later (3)

SG-CLI-08 (a command that installs hooks; the collision hook of SG-IDEN-02 comes forward),
SG-CLI-09 (adopting existing code), SG-ACTV-06 (opening a view as activity, back by 2027-01-25).

### Written by the agent without asking (42)

Each follows from a ruling already made (cited in it). Skim the titles in the viewer; open one only
if a title reads wrong.

### What happens next

You decide the seven, lead the automation session, and skim the reviews. The agent then writes
everything as spec items, in the build order of SG-BOOT-01, marking each with the mode it was
written at, and the `auto` ones as the agent's own choices.

---

### 01. The areas

The map of the whole spec: which areas there are, and which may depend on which. MODEL and REVIEW
exist. Everything else in this draft is placed in one of the areas below.

### SG-AREA-01. The areas of the spec
- kind: area
- triage: review
- risk: medium
- confidence: medium
- lock-in: cheap

Ten areas, each with its own words where it needs them (F38):

| code | name | holds |
|---|---|---|
| MODEL | Item model | kinds, links, lifecycle, grades, user groups (exists) |
| REVIEW | Review | revisions, due items, events, deferral, backstops (exists) |
| LANG | Controlled language | dictionary, vocabulary, statement shapes, lint |
| CONTENT | Governed content | anchors, hashing, spottor's index, drift, fences, `which` |
| RUST | Rust profile | symbols, tests and lints of Rust code |
| STORE | Storage | layout, format, writes, lock, configuration, version record |
| CLI | Command line | commands, output, diagnostics and their levels |
| VIEW | Views | the rendered markdown |
| GUIDE | Guidance | the guide texts the binary prints |
| AUTO | Automation | modes, ceilings, risk, activity log, check-ins (see SG-AREA-02) |

Dependencies, lowest first: MODEL; REVIEW, LANG, STORE on MODEL; CONTENT on MODEL and STORE; RUST
on CONTENT; AUTO on MODEL and REVIEW; VIEW on all of those; CLI and GUIDE on everything.

Dimensions (conditions) get no area of their own: see SG-COND-01.

**Why you:** a wrong split is cheap to fix (`move`), but it decides which words are shared.

### SG-AREA-02. Automation is an area of its own
- kind: area
- area: AUTO
- triage: session
- risk: medium
- confidence: low
- lock-in: cheap

You said this is open. For an area: modes, ceilings, risk, the activity log and check-ins share
one subject (how far the agent goes and what that costs, F45), have their own words (mode, rung,
ceiling, active), and are what a non-agent user of spottor could switch off as a whole. Against:
modes sit on every kind of item, so AUTO's types reach into MODEL, and an area that every other
area cites is close to being part of the model.

- **A.** AUTO as its own area, MODEL holding only a slot for the mode.
- **B.** Modes in MODEL; the activity log and check-ins in their own small area.
- **C.** All of it in MODEL.

**Ruled (agent, for nikessel, 2026-11-25):** A, AUTO as its own area; MODEL holds only the slot
for a write's mode and author. Confidence: medium (session 8 batch 1, Q6).

### SG-AREA-03. One crate, library and binary, one module per area
- kind: decision
- area: CLI
- triage: review
- risk: low
- confidence: high
- lock-in: cheap

One package `spottor` with a library (all logic, one module per area) and a thin binary (argument
parsing and output). No workspace until a second crate is needed (for example a viewer). Edition
2024; the MSRV is the stable Rust of the first release, raised on purpose only.

---

### 02. Automation (delegated to the agent overnight)

Automation was led by nikessel until the overnight change of plan (2026-11-25, 20:00 CET), when
nikessel delegated it. Session 8 batch 1 was asked (`../options/session-08-batch-1.md`) but not
answered; the agent ruled every item below as it believes nikessel would have, and says how sure
it is of that (**confidence**, F47). Nothing here was tested against nikessel's own view, so each
ruling comes back for review (2027-01-25).

### SG-AUTO-01. The rungs of the ladder
- kind: decision
- area: AUTO
- triage: session
- status: ruled by the agent 2026-11-25
- risk: high
- confidence: medium
- lock-in: costly
- findings: F3, F25

**Ruled (agent, for nikessel):** 0.6.0's five rungs and two orders: `facts_only`,
`options:ORDER`, `recommend:ORDER`, `autonomous`, `unknown:WHY`, with ORDER `agent_first` or
`human_first`. `facts_only` takes F3's meaning for spec and code alike: every idea with an effect
is the human's, the agent may clean up the wording, and it raises any suspected error (F4). A
human reading autonomous work after is a review (REVIEW), not a rung. Delegation is recorded as
attribution (SG-AUTO-02), not as a rung. Where `options` stops paying off is guidance (F25).

**Least sure:** whether nikessel wants `delegated` as its own rung.

### SG-AUTO-02. What carries a mode, and who wrote it
- kind: decision
- area: AUTO
- triage: session
- status: ruled by the agent 2026-11-25
- risk: high
- confidence: medium
- lock-in: costly
- findings: F1, F45, F47

**Ruled (agent, for nikessel):** each write records its mode: a new item, an edit, a status
change, a link, a review, a deferral, a change to the setup. Beside the mode, the author (a
person, or an agent by name and model) and, for an agent, the human it acted for and whether
that human delegated this choice. spottor fills in the person from git and the agent from the
environment (`SPOTTOR_AGENT`). The item's mode is the mode of the last write to its statement.

Code carries its mode per commit, in a git trailer (`Spottor-Mode:`); a requirement's code mode
is computed from the commits that last touched the lines its anchors cover.

**Least sure:** the per-commit trailer for code (confidence low); 0.6.0's per-requirement mode is
simpler and may be what nikessel would pick.

### SG-AUTO-03. The autonomy setup, first and over time
- kind: decision
- area: AUTO
- triage: session
- status: ruled by the agent 2026-11-25
- risk: high
- confidence: medium
- lock-in: cheap
- findings: F1, F6, F8

**Ruled (agent, for nikessel):** the setup has a default rung and a ceiling for the spec, and
either may differ per area and per kind; the strictest ceiling holds. A write that names no mode
records the default. A write above its ceiling is refused (F6). `init` asks for the setup before
the first item, and refuses to create an item until it is set. A change to the setup is a write
with a reason and a mode like any other, so its history is kept (F8). Items written above a
ceiling that is later lowered are reported, not refused: they come back for review.

### SG-AUTO-04. The agent's own choices, graded
- kind: decision
- area: AUTO
- triage: session
- status: ruled by the agent 2026-11-25
- risk: medium
- confidence: medium
- lock-in: cheap
- findings: F47

**Ruled (agent, for nikessel):** a decision the agent takes for a human carries the claim "the
human would have chosen this", as a field of the decision: whom it was taken for, a grade on the
MODEL scale (confidence, and likelihood at high confidence) and a one-sentence reason. Not an
assumption item per decision: there would be one for every decision the agent takes, each with
one citer. A report (`spottor attention`) lists the decisions taken for a human, least sure first,
with their risk, so that review starts where it matters.

While this spec is held by 0.6.0, each such decision cites an assumption instead (F47's interim
rule); the converter turns each into the field.

### SG-AUTO-05. Risk, nested
- kind: decision
- area: AUTO
- triage: session
- status: ruled by the agent 2026-11-25
- risk: medium
- confidence: low
- lock-in: cheap
- findings: F6

**Ruled (agent, for nikessel):** the spec names its criticality in its setup (one sentence on what
a failure costs, and a level from `low` to `critical`); an area's risk is relative to its spec and
an item's to its area, as 0.6.0's four words. Risk changes two things: the ceiling, through the
spec's risk binding (as 0.6.0), and how soon an item written by the agent comes back for review
(a shorter wait at higher risk). It does not change how strict the checks are.

**Least sure:** whether the spec-level criticality should change anything mechanically. The agent
made it a recorded statement only.

### SG-AUTO-06. Autonomy against what it later costs
- kind: decision
- area: AUTO
- triage: session
- status: ruled by the agent 2026-11-25
- risk: medium
- confidence: medium
- lock-in: costly
- findings: F45, F46

**Ruled (agent, for nikessel):** from the write history (SG-AUTO-02), `spottor costs` totals per
rung: items written, how many had their statement later changed, how many were retired and by
which cause, and the human's active time in the periods in which they were written (F46). For code,
the same per commit trailer: lines written at each rung and how many were later changed. It is a
report only, with its denominators.

### SG-AUTO-07. Disagreement and check-ins
- kind: decision
- area: AUTO
- triage: session
- status: ruled by the agent 2026-11-25
- risk: low
- confidence: low
- lock-in: cheap
- findings: F4, F5, F7

**Ruled (agent, for nikessel):** disagreement (direct or guided, with F4's exception) is a setting
in the configuration that `guide` reads, so the agent is told which applies; it is not recorded
per write. Check-ins are recorded: `spottor checkin` logs one, and `check` reminds (a note, not a
warning) when the writes above `recommend` since the last check-in pass a number the
configuration sets (off by default).

**Least sure:** whether nikessel wants the check-in reminder to warn, which would block pushes
under `--deny-warnings`.

---

### 03. Controlled language

How statements are written and checked. Rulings so far: spec words by default, an area's own word
only where a word is ambiguous across areas, and both sides qualified (F38); the subject is the
product's proper name or a system (session 1, Q4); "spec file" and "content file" (F26). The needs
it serves: NEED-016 (written right the first time) and NEED-017 (one reading).

### SG-LANG-01. A dictionary, a plain vocabulary, and nothing else
- kind: decision
- area: LANG
- triage: auto
- risk: low
- confidence: very high
- lock-in: costly
- findings: F38

Every word of a statement is a term of the spec's or an area's dictionary, a built-in word, or a
plain word of the repository's vocabulary. Terms have kinds (noun, verb, adjective, proper noun,
system) and their inflections are written once, with the term. As 0.6.0, which worked.

### SG-LANG-02. An area reads only its own words and the spec's
- kind: decision
- area: LANG
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap
- findings: F38

Ruled in batch 4 to 9: depending on an area does not bring its words in. A word defined in two
places is qualified on both sides ("git commit", "Postgres commit"), and the check refuses the bare
word in an area where a qualified form exists.

### SG-LANG-03. A spec can redefine any built-in term
- kind: decision
- area: LANG
- triage: review
- risk: low
- confidence: medium
- lock-in: cheap
- findings: F48

Built-in terms are few (the kinds of item, SHALL, the EARS keywords) and a spec may give any of
them its own definition, recorded as an override, so that its statements read by its own meaning.
Grades (`confidence`, `likelihood`) become spottor's built-in terms with the IPCC meaning, since
the item model now holds them.

### SG-LANG-04. The subject of a statement
- kind: decision
- area: LANG
- triage: review
- risk: medium
- confidence: medium
- lock-in: costly
- findings: F13

A spec declares its subjects: the product, by its proper name and used with no "the" ("spottor
SHALL"), and any systems or subsystems as dictionary terms of kind system ("the index SHALL"). An
area may name the subjects it uses; a requirement's subject is checked against them. One subject
per spec is a setting a spec may turn on.

### SG-LANG-05. Statement shapes by kind
- kind: decision
- area: LANG
- triage: review
- risk: medium
- confidence: low
- lock-in: cheap
- findings: F15

Requirements keep EARS (`[WHERE|WHILE|WHEN|IF … THEN] <subject> SHALL <response>`). Needs change:
a need says why something matters to a user group, so it is written as a ruling-strength sentence
naming the group ("A developer can explain…"), not as `The tool SHALL let…`. Today's needs already
read that way in their titles. Non-goals stay `<subject> SHALL NOT…` with the inference a builder
would draw. Decisions and terms are rulings: words and length, no EARS.

This rewrites the 30 needs' statements (same meaning, same ids, F18).

### SG-LANG-06. One act per response
- kind: decision
- area: LANG
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap

A response with `and` or `or` is a warning (split it, or justify it with an allow that names the
reason). Kept from 0.6.0.

### SG-LANG-07. Length and words
- kind: decision
- area: LANG
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap

At most 25 words per statement by default, set per spec. Modal words other than SHALL (may, must,
should, would, can, cannot) are refused in statements. A list of vague words (fast, easy, simple,
user-friendly, appropriate…) is a warning in statements. Prose (rationale, context) is checked only
for deprecated terms and normative keywords: three strictness levels, as 0.6.0.

### SG-LANG-08. A changed term brings its users back
- kind: decision
- area: LANG
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap

Each item records the revision of every term it uses; redefining a term makes those items due
(REVIEW-D004 applied to terms). Deprecating a term makes its uses warnings with the replacement.

### SG-LANG-09. English only
- kind: non-goal
- triage: review
- risk: low
- confidence: medium
- lock-in: cheap

spottor checks English statements only. A builder adding i18n of the controlled language is
unlikely, so this is perhaps not worth a non-goal (F16); listed for you to strike.

---

### 04. Grounds, review and deferral

What an item rests on, how a change to it is noticed, and how work is put off without being
forgotten. Rulings so far: MODEL-D011 to D015 (grades), REVIEW-D001 to D007 (events, backstops,
what brings an item back), F36 (content before time). Batch 12 (deferral) folds in here: its six
questions are SG-GRND-07 to SG-GRND-12, with the same suggestions as its options file.

### SG-GRND-01. The kinds of ground
- kind: decision
- area: MODEL
- triage: review
- risk: medium
- confidence: medium
- lock-in: cheap

An item rests on reports (evidence, research, spike results; MODEL-D019), assumptions (graded
claims), decisions and other items. 0.6.0's measurements and waivers are dropped: no item of the
old spec used them. A requirement that is knowingly not met is a deferral of its build
(SG-GRND-07), not a waiver. Either can come back when a real case needs it.

### SG-GRND-02. Each link holds the revision it was reviewed at
- kind: decision
- area: REVIEW
- triage: auto
- risk: medium
- confidence: very high
- lock-in: costly

As 0.6.0 and MODEL-D009: a revision is a short hash of the cited item's meaning-bearing fields
(statement or ruling, grade, kind-specific fields), not of its title, rationale or layout. A
citation whose target's revision moved is due.

### SG-GRND-03. A rephrase still brings citations back, marked as such
- kind: decision
- area: REVIEW
- triage: review
- risk: low
- confidence: medium
- lock-in: cheap
- findings: F18

F18 left open whether the items citing a rephrased item are told. Suggested: yes, since the tool
cannot tell a rephrase from a change of meaning, but the due item says "rephrased", so a review is
quick. A rephrase that changes meaning is the author's error, which the review exists to catch.

### SG-GRND-04. One review command
- kind: decision
- area: REVIEW
- triage: review
- risk: low
- confidence: medium
- lock-in: cheap

0.6.0 has `ack` (record the current revisions of what an item cites) and `review` (a claim checked
again, next point set). One command, `review ITEM`, does both: it records the revisions it now
rests on, the new review point if it has one, and an optional note. `--only LINK` limits it to one
citation.

### SG-GRND-05. Where review points come from
- kind: decision
- area: REVIEW
- triage: review
- risk: low
- confidence: medium
- lock-in: cheap
- findings: F36

The author sets each review point (an event, or a date where no event can settle the claim; F36).
Where none is given, a default per kind and grade comes from the configuration: the lower the
confidence, the sooner. The guide tells the agent to choose from how likely the claim is to change
and what it costs if it does.

### SG-GRND-06. Decisions and questions
- kind: decision
- area: MODEL
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap

A decision holds its ruling, the options (chosen and rejected, each with why), lock-in and grounds,
as today. A question holds options and an answer; once answered it becomes a decision or is
deleted (MODEL-D004 hides answered questions). A spike holds its aim and the event that ends it,
and produces a report.

### SG-GRND-07. Deferral beside the "later" state (batch 12 Q1)
- kind: decision
- area: REVIEW
- triage: decide
- status: ruled 2026-11-25
- risk: medium
- confidence: low
- lock-in: costly

**Ruled:** B, two things (nikessel, 2026-11-25). "Later" is a state: the item is not wanted now.
A deferral is a wait on one act (decide, build, review, refine) for an item in any state, so an
accepted requirement whose build is put off stays accepted.

You ruled that "wanted later, not now" is one of the states of the lifecycle (MODEL-D003), and
that most items can be deferred to a date or an event (REVIEW-D001).

**The question was:** are a deferral and the "later" state one thing or two?

- **A. One thing.** Deferring an item moves it to "later", and the date or event that brings it
  back is held beside the state. An accepted requirement whose build is put off leaves "accepted"
  while it waits.
- **B. Two things.** "Later" is a state: the item is not wanted now (as a need's horizon). A
  deferral is a wait on one act (decide, build, review, refine) for an item in any state, so an
  accepted requirement whose build is put off stays accepted.
- **C. Only deferral.** No "later" state: an item not wanted now is a proposal deferred to a point.

**Suggested:** B. "Not wanted now" and "wanted, but not done yet" are different claims, and the
second does not take an accepted item out of force.

**Why you:** it shapes the lifecycle you ruled (MODEL-D003), and every kind of wait after it.

### SG-GRND-08. What can be deferred (batch 12 Q2)
- kind: decision
- area: REVIEW
- triage: review
- risk: low
- confidence: medium
- lock-in: cheap

Any item, an area as a whole (its spec or its build), and a due review (a snooze, recorded, so a
review put off again and again shows).

### SG-GRND-09. Which events exist (batch 12 Q3)
- kind: decision
- area: REVIEW
- triage: decide
- status: ruled 2026-11-25
- risk: medium
- confidence: low
- lock-in: costly

**Ruled:** B (nikessel, 2026-11-25): what spottor sees in the spec, and named events an author
declares and fires by hand, each with a backstop.

You ruled that a deferral or a review comes back at a date or on an event (REVIEW-D001), that an
event is one concept (REVIEW-D002), and that every chain of events ends in a backstop
(REVIEW-D003).

**The question was:** which events can a wait name?

- **A. Only what spottor sees in the spec:** a date; an item reaches a state (accepted, answered,
  built, retired); a report is written; a grade reaches a level; an area is built (each
  requirement in force is built); a deferral comes back.
- **B. A, and named events an author declares and fires by hand,** such as "a second user starts
  using spottor". Each needs a backstop, since nobody may ever fire it.
- **C. B, and events from outside the spec:** a git tag, a release, a branch merged.

**Suggested:** B. Many real triggers are things only a person knows of (MODEL-A001 waits on a
second user), and the backstop keeps a forgotten one from waiting for ever. C means reading git
refs on every run, and can be added later.

**Why you:** the list fixes what a wait can name, in the files and in the guide.

**Your concern** (nikessel, 2026-11-25): a hand-fired event kicks the can down the road, since
nothing reminds the user to fire it. The agent's answer, proposals for you to review:

- **The backstop bounds the cost.** Every named event already needs one (REVIEW-D003): a date by
  which whatever waits on it comes back for review anyway. Forgetting to fire an event costs at
  most the time until its backstop, never for ever.
- **Each named event says how you will know.** Declaring one takes a line saying where to look
  ("the second user opens an issue"), shown wherever the event is listed.
- **Unfired events are shown, oldest first,** with what waits on each, in `status` and the
  attention view. An agent working on the spec asks about them at the start of a session; how
  often is for the automation session.
- **An event spottor can see is better than one fired by hand.** Where a trigger becomes visible to
  spottor (a git tag, if C is added later), the named event is replaced by it.

### SG-GRND-10. When a deferral comes back (batch 12 Q4)
- kind: decision
- area: REVIEW
- triage: review
- risk: low
- confidence: medium
- lock-in: cheap

The item is due, in the tally, until someone acts on it or defers it again. A due item turning into
an error after a time is a setting, off by default (F42), so an autonomous agent is not blocked on
the human.

### SG-GRND-11. A deferred item holds back its own warnings (batch 12 Q5)
- kind: decision
- area: REVIEW
- triage: review
- risk: medium
- confidence: medium
- lock-in: cheap

The item is shown, marked deferred with its point, and the warnings about the act that waits (such
as "nothing refines this need") are held back until it comes back. Every other check holds. Today's
30 such warnings become 30 recorded plans.

### SG-GRND-12. What a deferral records (batch 12 Q6)
- kind: decision
- area: REVIEW
- triage: auto
- risk: low
- confidence: medium
- lock-in: cheap

The point, a one-sentence reason, and the mode and author, as any write (F47).

### SG-GRND-13. Due items and the gate
- kind: decision
- area: REVIEW
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap
- findings: F44

`check` lists due items as warnings and in its tally; `check --due` lists only them. Whether due
items fail a gate follows the levels configuration (SG-CLI-04). Focus on one area (F44) stays
deferred to 2027-01-25.

---

### 05. Governed content (anchors and drift)

How items are tied to content and how a change is noticed. Most of this was ruled in session 1 and
2 (F14, F21, F28, F31); those items are `auto`. Needs: NEED-007 (built or planned), NEED-012 (in
step), NEED-013 (nothing ungoverned unnoticed), NEED-014 (from file to items), NEED-015 (any
content).

### SG-CONT-01. What an anchor selects
- kind: decision
- area: CONTENT
- triage: auto
- risk: medium
- confidence: very high
- lock-in: costly
- findings: F14, F21, F28

A directory (always recursive), a file, a range of lines, or a structure in a file (a Rust symbol,
a markdown heading). An item's anchors form a git tree, one entry each, so a report names the
anchor that changed (F28).

### SG-CONT-02. Git's hashes, through low-level gix crates
- kind: decision
- area: CONTENT
- triage: auto
- risk: medium
- confidence: very high
- lock-in: costly
- findings: F28

Tree and blob hashes, SHA-1 and SHA-256, git's filters applied, the reviewed hash committed in the
spec files, current hashes in spottor's own index in the git directory, keyed by spec. All ruled.

### SG-CONT-03. A markdown heading anchors its section
- kind: decision
- area: CONTENT
- triage: review
- risk: low
- confidence: medium
- lock-in: costly

`FILE#heading-slug` selects the heading and everything up to the next heading of the same or a
higher level. A renamed heading is a moved anchor when the section's text is unchanged
(`check --fix` rewrites it), as a relocated range is. This is the structure anchor for documents
(F14's privacy policy).

### SG-CONT-04. A range that moves is found again
- kind: decision
- area: CONTENT
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap
- findings: F21, F31

On a mismatch, the block is searched for in the file; found once, it is reported as moved and
`check --fix` records the new place; found twice, it is reported and not guessed. Ruled.

### SG-CONT-05. Implementation and enforcers
- kind: decision
- area: CONTENT
- triage: auto
- risk: medium
- confidence: high
- lock-in: costly

A requirement anchors what implements it and, apart from that, what enforces it. Enforcer classes,
strongest first: construction, analysis (a lint), test, inspection; each weaker one says why a
stronger one cannot. An enforcer's content is sealed: a change to it is drift to review. Kept from
0.6.0, minus measurements (SG-GRND-01).

### SG-CONT-06. Fences: governed directories
- kind: decision
- area: CONTENT
- triage: review
- risk: medium
- confidence: medium
- lock-in: cheap
- findings: F19

A spec names, in its configuration, the directories it governs. In them, every content file is
governed by an item or listed as excluded with a reason, or `check` warns (NEED-013). This replaces
0.6.0's `root` command and its line-count baselines: the list is plain configuration, and a new
file nobody governs shows at once.

### SG-CONT-07. No spec ids in code
- kind: decision
- area: CONTENT
- triage: review
- risk: low
- confidence: medium
- lock-in: cheap

Kept from 0.6.0: a spec id written in a content file is an error, since links run from the spec to
the content and an id in code goes stale unseen. `which FILE` (SG-CONT-08) is the way from code to
spec. Against: a comment naming the requirement helps a reader without the tool. Suggested: keep
the ban; it is what makes the spec the one place links live.

### SG-CONT-08. From a file to its items
- kind: decision
- area: CONTENT
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap

`which FILE[:LINE]` lists the items that govern the file or that line, and what each does there;
for a file no item governs, the items that govern its neighbours (NEED-014).

### SG-CONT-09. A drift report shows what changed
- kind: decision
- area: CONTENT
- triage: review
- risk: low
- confidence: medium
- lock-in: cheap

Where the reviewed content is still in git's object store (it usually is, since its hash is git's),
the report shows the diff from the reviewed version to the current one, not only that the hash
moved. This is the most useful thing a reviewer sees, and it costs nothing in storage.

### SG-CONT-10. Renames as git finds them
- kind: decision
- area: CONTENT
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap
- findings: F28

An exact rename, once staged or committed, is reported as a moved anchor and fixed by
`check --fix`. No better than git. Ruled.

---

### 06. The Rust profile

How spottor reads Rust code: symbols, tests and lints. The plan asked whether Rust is the only
language or sits behind a real profile boundary, and how much of rustc's module and cfg logic to
rebuild (0.6.0 rebuilt much of it, and it strained).

### SG-RUST-01. A profile per language: Rust ships, a user adds others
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

### SG-RUST-02. Test code and features: from each file, or from the crate's module tree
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

### SG-RUST-03. When a change to a Rust symbol counts as drift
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

### SG-RUST-04. syn for parsing, one parse per file per run
- kind: decision
- area: RUST
- triage: review
- risk: low
- confidence: medium
- lock-in: cheap

syn (full) parses each Rust file once per run, cached by blob hash between runs. A file that does
not parse is reported, and its anchors are reported as unreadable rather than drifted. The other
option, tree-sitter, tolerates broken files but gives a looser tree and a C dependency.

### SG-RUST-05. What counts as a test and a lint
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

### SG-RUST-06. How a user adds a language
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
### every other file type: "bytes"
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

### SG-RUST-07. A formatter spottor runs before it hashes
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


---

### 07. Conditions and dimensions

0.6.0 has core dimensions (eight conditions a system meets, such as a run cut short or a malformed
file), answered once per spec (included as a dimension item, or excluded with a reason), then per
area and per requirement (holds, within, covered-by, not-applicable), with load goals and
measurements. In 0.6.0's own spec only 37 of 246 requirements answer them. This spec answered the
eight at spec level (DIM-001 to DIM-003 included) and every area so far excludes all three.

### SG-COND-01. What stays of conditions
- kind: decision
- area: MODEL
- triage: decide
- status: ruled 2026-11-25
- risk: medium
- confidence: low
- lock-in: costly
- findings: F35

**Ruled:** B, a checklist for the spec and each area (nikessel, 2026-11-25). The spec
includes or excludes each core dimension; each area says whether each included one applies, or
excludes it with a reason. No per-requirement answers, degrees, load goals or measurements.

0.6.0 has eight core dimensions (conditions a system meets, such as a crash in the middle of a
write or a malformed file). A spec answers each once (included as a dimension item, or excluded
with a reason), each area answers them again, and each requirement can answer them too (holds,
within, covered-by, not-applicable), with degrees, fallbacks, load goals and measurements. In
0.6.0's own spec, 37 of 246 requirements answer them, mostly by rote. This spec answered the eight
at spec level (DIM-001 to DIM-003 included), and both areas so far exclude all three.

**The question was:** how much of this does spottor keep?

- **A. All of it,** as 0.6.0.
- **B. A checklist for the spec and each area.** The spec includes or excludes each core
  dimension; each area says whether each included one applies, or excludes it with a reason. No
  per-requirement answers, degrees, load goals or measurements. Where a dimension applies, the area
  writes ordinary requirements that refine the dimension item.
- **C. The spec level only.** The spec answers once; areas say nothing.
- **D. None.** The core dimensions become a list in the guide, with no items and no checks.

**Suggested:** B. It keeps the prompt to think about each condition, area by area, and drops the
per-requirement answers that were mostly ceremony. The cost: no check that each requirement of an
area considered a dimension that applies to it.

**Why you:** it removes mechanism 0.6.0 had, and changes the shape of DIM items and of areas.

### SG-COND-02. The core dimensions
- kind: decision
- area: MODEL
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap

The eight of 0.6.0 (power loss, process crash, disk full, contention, malformed input, clock jump,
CPU load, memory pressure), and a spec may add its own.

---

### 08. Identity and change over time

Ids, renames, deletion and comparing against a base. Rulings so far: ids never reused, tombstones
and retired items in hidden files (F10, MODEL-D004, D005), a change in meaning gets a new id (F18),
`rephrase` replaces `edit` (F18), ids final only on the main branch (SG-IDEN-02).

### SG-IDEN-01. The id grammar
- kind: decision
- area: MODEL
- triage: review
- risk: medium
- confidence: medium
- lock-in: one-way

As 0.6.0 for the kinds it has: spec-wide `NEED-001`, `WONT-001`, `DIM-001`; in an area
`AREA-R001` (requirement), `-D` (decision), `-Q` (question), `-A` (assumption), `-S` (spike). New
kinds: user groups `GROUP-001` (spec-wide), reports `AREA-E001` or `EV-001` for a spec-wide one
(today's report names like `briefing-02-item-model.md` stay as their file names, and the id is what
items cite). Findings have no id (MODEL-D020).

### SG-IDEN-02. Ids collide across branches
- kind: decision
- area: STORE
- triage: decide
- status: ruled 2026-11-25
- risk: high
- confidence: low
- lock-in: one-way

**Ruled:** one branch is the source of truth for ids, by default the repository's default branch.
An id made on any other branch is provisional until the branch is merged into it, and if it
collides there, the branch's item takes the next free number. A collision stops the merge, as a
merge conflict does.

**The question was:** two branches each add a requirement to MODEL, and both get `MODEL-R007`.
What happens when they meet?

The ruling in full (nikessel, 2026-11-25):

- **The main branch** is set in the configuration. Its default is the repository's default branch,
  found locally: `main` if it exists, otherwise `master`. Asking GitHub (or any remote) is out of
  scope.
- **A spec can be written on any branch.** An item made there (a need, a requirement, any kind) is
  not final until it is merged into the main branch, since its id may still change.
- **On a collision,** the item from the branch being merged gets the next free number; the one
  already on the main branch keeps its id.
- **`init` says so** when it sets up a spec, and asks which branch is the main one, showing the
  default it found.
- **A merge with colliding ids is refused,** ideally by git itself as a merge conflict. If git does
  not catch a case, `init` asks the user whether to install a git hook that does.

**Added by the agent** (proposals, for you to review):

- **Git catches the common case by itself.** Tested with git 2.56: since each item is its own file
  named by its id (SG-STOR-02), two branches that add `R007.json` give `CONFLICT (add/add)`, in a
  merge and in a rebase alike, and GitHub marks the pull request as conflicting. Both versions sit
  in git's index during the conflict, so spottor can read them.
- **A command resolves the conflict** (name open, e.g. `spottor renumber --collisions`): run during
  the conflicted merge or rebase, it keeps the main branch's item at the id, gives the branch's
  item the next free number, and rewrites every mention of it on the branch's side.
- **Where git does not catch it:** an id that is a file on one branch but appears only inside a
  shared file on the other (a retired item or a tombstone in `.retired/`, the old id of a moved
  item). `check` reports any id held twice as an error, whatever the layout. The hook is for
  these: `pre-merge-commit` (runs when git finishes a merge with no conflict) and `pre-push`, both
  running `spottor check`.
- **A merge made on GitHub runs no local hook,** so `init` also prints the CI step that runs
  `spottor check` on a pull request (GitHub checks out the merged result for it).
- **The main branch, found locally, first from `origin/HEAD`:** `git clone` records the remote's
  default branch there, with no network call. Then `main`, then `master`. (This repository has
  `origin/HEAD` pointing at `origin/main`.)
- **The next id is computed, never stored:** the highest id ever given in the area (live, retired
  or moved) plus one. A stored counter would conflict on every merge, collision or not.
- **SG-CLI-08** (installing hooks, put off until later) comes forward for this one hook.

### SG-IDEN-03. The name of the command that rephrases
- kind: decision
- area: CLI
- triage: review
- risk: low
- confidence: medium
- lock-in: cheap
- findings: F18, F25

`rephrase` (working name) changes the wording or adds information without changing what the item
is for. Options first, as F25 asks for a name with little design in it: `rephrase`, `amend`,
`reword`, `revise`. Suggested: `amend`, since it also covers adding a rationale or a link, which is
not rephrasing.

### SG-IDEN-04. Move and renumber
- kind: decision
- area: MODEL
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap

`move ITEM AREA` gives the item a new id in the other area, rewrites every mention, and records the
old id so it still leads to the item and is never given out again. A plain renumber is the same
with the same area (it also serves SG-IDEN-02).

### SG-IDEN-05. Comparing against a base
- kind: decision
- area: CLI
- triage: review
- risk: low
- confidence: medium
- lock-in: cheap
- findings: F20

`check --base REF` reports only what is new against the base revision. An error is matched across
the two by its code and its item, with renames and moves followed, so an error that only moved is
not new (F20).

### SG-IDEN-06. git is needed for history, not for checking
- kind: decision
- area: CONTENT
- triage: review
- risk: low
- confidence: medium
- lock-in: cheap

spottor runs in a directory with no git repository: it hashes content itself, with git's
algorithm. What needs history (`--base`, renames, the drift diff) needs git and says so when it is
absent.

---

### 09. Storage and formats

Layout, file format, writes and configuration. Rulings so far: atomic writes and a write lock as
git does (F35, DIM-001, DIM-002), malformed files never loaded in part (DIM-003), configuration in
`spottor.toml` or `.config/spottor.toml`, cascading (F19), a version record and `check --fix`
migrations (F17, F29), no compatibility before the first release (WONT-001), JSON, one file per item (SG-STOR-01), several specs per
repository and runs that cover the specs at or below where they run (batch 11).

### SG-STOR-01. JSON, one file per item, canonical form
- kind: decision
- area: STORE
- triage: decide
- status: ruled 2026-11-25
- risk: high
- confidence: medium
- lock-in: one-way

**Ruled:** A, JSON, one file per item (nikessel, 2026-11-25).

**The question was:** in which format is each spec file written?

- **A. JSON, one file per item** (as 0.6.0): serde maps the types one to one, any program reads it
  (NEED-021), one item per file keeps merges small. Long prose is one escaped line, which is poor to
  read raw and to diff.
- **B. TOML per item:** multi-line strings read well raw; nested enums (status, level, grades) are
  awkward in TOML and serde's TOML is slower.
- **C. Markdown with a front-matter block:** the statement and prose read naturally on GitHub; the
  parser is two formats in one, and a hand edit can break either.

Canonical form: fields in the order of the type, two-space indent, a final newline, `fmt`
rewrites, `check` reports a file not in canonical form.

### SG-STOR-02. The layout of a spec
- kind: decision
- area: STORE
- triage: review
- risk: medium
- confidence: medium
- lock-in: costly
- findings: F10

```
<spec>/spec.json            title, settings, version record, dimensions, shared reasons
<spec>/dictionary.json      spec terms
<spec>/groups/NNN.json      user groups
<spec>/needs/NNN.json  non-goals/NNN.json  dimensions/NNN.json  reports/NNN.md(+json)
<spec>/areas/CODE/area.json  dictionary.json  requirements/ decisions/ questions/ assumptions/ spikes/ reports/
<spec>/findings.md          loose findings (no ids); areas/CODE/findings.md per area
<spec>/activity.log         the activity log (batch 11), merge=union
<spec>/.retired/<kind>.json retired items and tombstones, one file per kind (F10)
<spec>/generated/           rendered views (SG-VIEW-02)
```

A report is a markdown file with a small JSON sidecar for its id, status and grade.

### SG-STOR-03. The write lock and the index live in the git directory
- kind: decision
- area: STORE
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap
- findings: F28, F35

`.git/spottor/` holds the index (keyed by spec), the lock (refused at once, naming the lock; a stale
one reported with how to remove it), the parse cache and the file naming the spec worked on. In a
linked worktree, its own git directory.

### SG-STOR-04. A parse cache keyed by content hash
- kind: decision
- area: STORE
- triage: review
- risk: low
- confidence: medium
- lock-in: cheap
- findings: F12, F33

Each spec file and each parsed source file is cached by its blob hash, so a run reparses only what
changed. The cache can be deleted at any time. This is the main lever for NEED-025 and NEED-026, in
place of a daemon (F33).

### SG-STOR-05. Hand edits are allowed and checked
- kind: decision
- area: STORE
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap

A spec file may be edited by hand. `check` reports a malformed file and loads none of it, and
reports a hand edit that skips what a command would record (such as a revision) as an error with
the command that does it right. The guide still says to write through spottor.

### SG-STOR-06. Configuration keys
- kind: decision
- area: STORE
- triage: review
- risk: low
- confidence: medium
- lock-in: cheap
- findings: F19, F42

`spottor.toml` sections: `[spec]` (where specs live, defaults such as the word limit and the wait),
`[lints]` (levels, SG-CLI-04), `[govern]` (fenced directories and exclusions, SG-CONT-06),
`[activity]` (tracking on or off, timeout, enforcement), `[compare]` (working tree, index or
commit, F28). Nearer files win, key by key.

---

### 10. The command line

The command surface, output and diagnostics. Rulings so far: `check --fix` instead of a `fix`
command, with no `--allow-dirty` (F31); typed writes, so plain `check` never changes the working
tree (F28); long output goes to a file (F22); one scheme for how strict each check is (F42);
defaults lean strict (F43).

### SG-CLI-01. The commands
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

### SG-CLI-02. A write that adds an error is refused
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

### SG-CLI-03. Each kind has its own subcommand and its own flags
- kind: decision
- area: CLI
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap

Follows MODEL-D002 (one type per kind): `new requirement`, `new decision`… and `amend` take only
the flags that kind has, checked by clap, so no command rejects a flag at run time (a strain of
0.6.0's `edit`).

### SG-CLI-04. Lint levels in the configuration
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

### SG-CLI-05. Output for people and for agents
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

### SG-CLI-06. Exit codes
- kind: decision
- area: CLI
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap

0: nothing at deny level. 1: something at deny level (or due, with `--due`). 2: the command could
not run (bad arguments, an unreadable repository, a held lock).

### SG-CLI-07. Guides are built in and need no repository
- kind: decision
- area: GUIDE
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap
- findings: F2

`guide <topic>` prints text compiled into the binary and runs anywhere (F2). Every command's
`--help` ends with the rules for what it writes, as 0.6.0 does.

### SG-CLI-08. Hooks: the collision hook at init, the rest documented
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

### SG-CLI-09. Adopting existing code comes later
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

---

### 11. Views, speed and footprint

What spottor shows a reader, how fast it runs, and what it depends on. Needs: NEED-021 (usable
without the tool), NEED-025 and NEED-026 (fast on every edit, fast on a large repository), NEED-027
(does not flood its caller), NEED-029 (a person reads the whole spec).

### SG-VIEW-01. Markdown only; no HTML, server or lenses in spottor
- kind: decision
- area: VIEW
- triage: review
- risk: medium
- confidence: high
- lock-in: cheap

spottor renders markdown and nothing else. 0.6.0's HTML, `serve` and TypeScript lenses (51
requirements, 10 of 17 non-goals, Node at run time) are dropped. A browser viewer lives outside
spottor, unspecced, reading the spec files (as `/root/spec-viewer` does now); one may be added to
spottor later.

### SG-VIEW-02. The rendered views are committed
- kind: decision
- area: VIEW
- triage: review
- risk: low
- confidence: medium
- lock-in: cheap

`generated/` is committed, so the spec reads on GitHub without the tool, and `render --check` keeps
it in step. The cost: every write touches the views, and two branches conflict there; `render`
after a merge resolves it, since the views are derived. The other option: render on demand into
`target/`, never committed.

### SG-VIEW-03. The views
- kind: decision
- area: VIEW
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap

An index (counts, what is due), one page per area with its items in full, the needs, non-goals,
decisions and questions, the dictionary, the refinement tree, the trace table (requirement,
standing, enforcers, stale links), and modes and time once AUTO exists. Every id is shown with its
title (F32) and linked.

### SG-VIEW-04. Speed targets
- kind: decision
- area: VIEW
- triage: decide
- status: ruled 2026-11-25
- risk: medium
- confidence: low
- lock-in: cheap
- findings: F12

**Ruled:** A, with looser numbers (nikessel, 2026-11-25). The agent is the main
user, and is used to waiting a little for a tool call: `check` on a spec of 500 items in a
repository of 10,000 files finishes in under 1 s with a warm cache, and in under 10 s cold. Faster
is welcome; there is no reason to be slow. The very large repository and the write commands were
decided by the agent on your behalf (below).

You raised speed as a need (F12). Each target becomes a measured requirement with a benchmark in
CI, run on a release build on an ordinary laptop. F12's slow case in 0.6.0 is still to be found and
measured.

**The question was:** which speed does spottor promise?

- **A. Tight targets now.** `check` on a spec of 500 items in a repository of 10,000 files, with
  a warm cache: under 100 ms. The same in a repository of 1,000,000 files with 2,000 anchors: under
  1 s. A cold run (no cache, no index): at most ten times the warm one. A write command: under
  100 ms on top of its check.
- **B. Looser targets now,** tightened once measured: 500 ms warm, 5 s on the very large
  repository.
- **C. No numbers yet.** Measure F12's slow case and a first build of spottor, then set targets
  from what was measured.

**Suggested:** A. 100 ms is about where a command stops feeling instant, and it decides early how
much caching to build (SG-STOR-04).

**Why you:** the numbers decide how much caching is built, and how much work goes into speed.

**Decided by the agent** (2026-11-25, as nikessel asked, from their ruling above; confidence
medium): the same bar everywhere, since the agent waits on every call whatever the repository's
size. On the repository of 1,000,000 files with 2,000 anchors, `check` finishes in under 1 s warm
and under 10 s cold; spottor hashes only anchored files and reads git's index for the rest, so the
file count should cost little once warm. A write command finishes in under 1 s, its check
included. If the very large case misses 1 s once measured, it comes back to you rather than being
loosened quietly.

### SG-VIEW-05. Deterministic output
- kind: decision
- area: VIEW
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap

The same spec and content give byte-identical views and diagnostics, in a fixed order. The only
input from outside is today's date, which `--date` sets.

### SG-VIEW-06. The dependency budget
- kind: decision
- area: VIEW
- triage: review
- risk: low
- confidence: medium
- lock-in: cheap

serde and serde_json, toml, clap, petgraph (MODEL-D010), low-level gix crates (gix-hash,
gix-object, gix-index, gix-status), syn, blake3 for revisions, thiserror. No async runtime, no
network crates (WONT-002), no C dependencies. A new dependency is a decision.

---

### 12. Verification

How each kind of requirement is shown to hold.

### SG-VERI-01. A fixture per diagnostic
- kind: decision
- area: CLI
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap

Each diagnostic code has a fixture spec that triggers it and one that does not, run by a test that
compares the output with a snapshot (insta). A code with no fixture fails the build.

### SG-VERI-02. Hashes are compared with git's
- kind: decision
- area: CONTENT
- triage: auto
- risk: medium
- confidence: high
- lock-in: cheap

Tests build repositories with the git CLI (both SHA-1 and SHA-256, filters, LFS-like drivers) and
compare spottor's hashes with git's own.

### SG-VERI-03. Property tests where there is a law
- kind: decision
- area: STORE
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap

`fmt` is idempotent and keeps meaning; a write then a read gives the same item; renders are
deterministic. Checked with proptest over generated specs.

### SG-VERI-04. Runs cut short are tested by injected faults
- kind: decision
- area: STORE
- triage: review
- risk: medium
- confidence: medium
- lock-in: cheap

The writer has a test-only fault point between each step (write, sync, rename); a test stops at
each one and checks that every spec file is the old or the new version, never a mix (DIM-001).

### SG-VERI-05. spottor checks its own spec
- kind: decision
- area: CLI
- triage: auto
- risk: low
- confidence: very high
- lock-in: cheap

From the bootstrap point (SG-BOOT-01), CI runs spottor's own `check`, `render --check` and
`fmt --check` on this spec, and the requirements of each built area are anchored and enforced.

---

### 13. Bootstrapping

When spottor takes over its own spec, and how. nikessel asked for this first in the built part, so
the work moves to spottor as soon as it can and its issues show early.

### SG-BOOT-01. The first milestone is spottor reading its own spec
- kind: decision
- area: CLI
- triage: review
- risk: medium
- confidence: medium
- lock-in: cheap

Build order: MODEL (types), STORE (read, write, lock), LANG (lint), REVIEW (revisions, due), the
CLI for `new`, `amend`, `link`, `status`, `review`, `check`, `render`, `fmt`. At that point spottor
holds and checks this spec, and toulmin 0.6.0 retires from it. CONTENT and RUST come next, since
there is no code to anchor before them; then AUTO, VIEW polish, GUIDE.

### SG-BOOT-02. How this spec moves from 0.6.0 to spottor
- kind: decision
- area: CLI
- triage: decide
- status: ruled 2026-11-25
- risk: medium
- confidence: medium
- lock-in: one-way

**Ruled:** A, a one-off converter in `tools/`, outside the product (nikessel,
2026-11-25).

Once spottor can read and check a spec (SG-BOOT-01), this spec moves from toulmin 0.6.0's format
to spottor's, and 0.6.0 stops being the gate.

**The question was:** how is the spec moved?

- **A. A one-off converter** in `tools/`, outside the product. It maps each item, rewrites "The
  tool SHALL" to "spottor SHALL", carries the modes and dates, renames `toulmin.toml` to
  `spottor.toml` (F27), and drops what has no place in spottor (such as per-area condition
  answers, if SG-COND-01 is B). The result is reviewed as one commit.
- **B. By hand:** the agent writes each item again through spottor's commands. No converter to
  write, but slow, and it is easy to lose a date or a link.
- **C. An `import` command in spottor** that reads any 0.6.0 spec. Others could move too, but it
  is a compatibility promise, against WONT-001 (no compatibility before the first release).

**Suggested:** A.

**Why you:** it is the one-way step at which 0.6.0 stops being the gate.

### SG-BOOT-03. One gate at a time
- kind: decision
- area: CLI
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap

Until the switch, 0.6.0 is the gate and spottor runs read-only on a converted copy in CI, to compare.
At the switch, the pre-push hook and CI move to spottor in one commit, and 0.6.0 never writes the
spec again.

---

### 14. The activity log

Ruled in batch 11 and its follow-ups (F46). Listed so nothing is lost; the agent writes these as
items once the automation session settles where they live (SG-AREA-02). Nothing here needs you
unless something reads wrong.

### SG-ACTV-01. One toggle for the human's activity
- kind: requirement
- area: AUTO
- triage: auto
- risk: low
- confidence: very high
- lock-in: cheap
- findings: F46

`active on` and `active off`; one global state per human, not per area. Toggling on while active
resets the timeout.

### SG-ACTV-02. A timeout ends a forgotten period
- kind: requirement
- area: AUTO
- triage: auto
- risk: low
- confidence: very high
- lock-in: cheap

30 minutes by default, set in the configuration, may be turned off. A period records whether it
ended by the toggle or by the timeout.

### SG-ACTV-03. The log is one file in the spec, merged by union
- kind: requirement
- area: AUTO
- triage: auto
- risk: low
- confidence: high
- lock-in: costly

`activity.log`, one line per period, appended; `init` adds `merge=union` for it to `.gitattributes`.
Overlapping periods after a merge are a warning or an error by configuration. Another layout only
if this one proves a problem.

### SG-ACTV-04. Writes need the human while enforced
- kind: requirement
- area: AUTO
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap

When enforcement is on, a write at a mode other than autonomous is warned about or refused (by
configuration) while no human is active. Reads, checks included, are never held back.

### SG-ACTV-05. The spec worked on
- kind: requirement
- area: AUTO
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap

A file in `.git/spottor/` names the spec being worked on. A write to another spec is refused or
switches it, by configuration.

### SG-ACTV-06. Opening a view as activity
- kind: question
- area: AUTO
- triage: later
- risk: low
- confidence: medium
- lock-in: cheap

Deferred with the views: comes back on 2027-01-25 at the latest (batch 11 follow-up 2).

---

### 15. Guidance

The texts `guide` prints, and the README. Most of their content was ruled across the findings; the
items here say where each rule goes.

### SG-GUID-01. The guides are governed content
- kind: decision
- area: GUIDE
- triage: review
- risk: low
- confidence: medium
- lock-in: cheap
- findings: F14

The guide texts are markdown files in the repository, compiled into the binary, and each section is
anchored (by heading, SG-CONT-03) by the requirement it carries out. spottor governs its own
documents as it would any user's (dogfooding F14).

### SG-GUID-02. The method guide
- kind: decision
- area: GUIDE
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap
- findings: F9, F15, F16, F25, F30, F32

Principles, not lists of cases (F16): needs say why, requirements say how (F15); a non-goal is what
a builder would likely do unasked (F16); the existing approach is one of the options by default
(F9); after the human answers, the agent says what it would have recommended (F25); an id is always
given with what it is (F32); where `options` stops paying off (F25); when spottor pays off (F30).

### SG-GUID-03. A guide per kind, read before writing one
- kind: decision
- area: GUIDE
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap

`guide <kind>` gives what the kind is and the rules for writing one, and `new <kind> --help` ends
with them, as 0.6.0. Each rule the check enforces names its diagnostic code.

### SG-GUID-04. "When spottor pays off" in the README
- kind: decision
- area: GUIDE
- triage: auto
- risk: low
- confidence: very high
- lock-in: cheap
- findings: F30

A README section for a person deciding whether to adopt spottor, and a line in the `init` guide: on
a project that looks like a demo or an experiment, the agent says once that spottor may not pay off
yet, then does what the user asks (F30, settled).

### SG-GUID-05. How much to ask at once is guidance, not a type
- kind: decision
- area: GUIDE
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap
- findings: F7

Batch size, how many items to review at once, how many options and how much detail: guidance with
things to weigh (attention fades, other sessions wait, switching costs), which the human overrides
(F7).

---

### 16. The rest of the item model and review

What follows from the 28 MODEL and REVIEW decisions already written, and has no new choice in it.

### SG-MODL-01. The two user groups as items
- kind: decision
- area: MODEL
- triage: auto
- risk: low
- confidence: very high
- lock-in: cheap
- findings: F39

GROUP-001, the author using spottor as an internal design tool; GROUP-002, anyone using it as an
open-source tool (batch 5). Each need links to the groups it serves, with a grade per link: high
confidence for the author where the author asked for it, low for open-source users until research
or users back it (F34).

### SG-MODL-02. The remaining MODEL and REVIEW requirements
- kind: requirement
- area: MODEL
- triage: auto
- risk: low
- confidence: high
- lock-in: cheap

About thirty more requirements carry out the decisions already written (kinds and their types, the
lifecycle, what is hidden, retirement causes, reports and findings, review points), written as the
first twelve were. You read them in the viewer; none needs a choice.

### SG-MODL-03. The needs that wait
- kind: decision
- triage: review
- risk: low
- confidence: medium
- lock-in: cheap

NEED-024 (a newer spec is read when nothing breaks) and NEED-026 (fast on a very large repository)
stay proposed. Each gets a deferral (SG-GRND-07): NEED-024 until the type schema crate is published
(F29), NEED-026 until the first release, with 2027-06-01 as backstop for both.

---

### Session 8, batch 1: the rungs, what carries a mode, and the setup

Topic: automation, led by nikessel in full (change of plan, 2026-11-25 evening). This batch asks
what a mode is and where it sits: the rungs (SG-AUTO-01), what carries a mode and who is recorded
beside it (SG-AUTO-02), the autonomy setup and its ceiling (SG-AUTO-03), and whether automation is
an area of its own (SG-AREA-02). nikessel answers first (F25). Later batches: the agent's own
choices (SG-AUTO-04), nested risk (SG-AUTO-05), autonomy against later cost (SG-AUTO-06), and
disagreement and check-ins (SG-AUTO-07). The facts are in F1, F3, F6, F8, F45 and F47.

Facts:

- toulmin 0.6.0 has five rungs: `facts_only`, `options:ORDER`, `recommend:ORDER`, `autonomous`,
  `unknown:WHY`, with ORDER `agent_first` or `human_first`. `autonomous` is read by a human after
  with `ack`; `unknown` carries its real reason.
- 0.6.0's `facts_only` means word for word, and for code a literal translator that says nothing
  when the code will not work. F3 (ruled) gives it a new meaning: every idea with an effect is the
  human's, the agent may clean up the wording, and it still raises a suspected error (F4).
- Where `options` stops paying off is settled and goes into the guide (F25), so it is not asked
  here.
- 0.6.0 puts modes on requirements only: `spec_mode` for the text and `code_mode` for the code,
  each the latest declaration, every report saying "declared". History is in git, without the
  mode a past version was written at.
- 0.6.0 caps the agent per area (`--spec-ceiling`, `--code-ceiling`) and per risk (the spec's
  risk binding); the stricter holds. A mode above its ceiling is an error (M01); an unknown mode
  under a ceiling is a warning (M02). There is no spec-wide default (F1, F8), and nothing on any
  kind other than a requirement (F47, ruled in principle: every kind carries a mode).
- Ruled so far: spottor refuses a write that records a mode the setup does not allow, and tracks
  what it cannot check (F6). A deferral records its mode and author "as any write" (SG-GRND-12).
  When activity tracking is enforced, a write at any mode but autonomous needs the human active
  (batch 11).
- In this project, several kinds of authorship have already happened: items nikessel answered
  first (sessions 1 and 2), suggestions the agent drafted and nikessel ruled, items triaged `auto`
  that the agent will write alone, and SG-VIEW-04's targets, which the agent decided because
  nikessel asked it to.
- MODEL-R005: citations follow the area dependencies, and the draft map has AUTO depending on
  MODEL, not the other way round.

### Q1. The rungs

- **A. 0.6.0's five rungs and its two orders,** with `facts_only` given F3's meaning for both spec
  and code: the human's ideas, the agent's wording, errors raised.
- **B. A, with a rung `delegated` between `recommend` and `autonomous`:** the human saw the
  question and asked the agent to decide it (as SG-VIEW-04), against `autonomous`, where the human
  may never have seen it.
- **C. Two axes in place of a ladder:** who had the idea (the human, the agent offering, the agent
  choosing) and when the human saw it (before it was written, after, not yet). The 0.6.0 rungs are
  names for points on the grid.
- **D. Fewer rungs:** decided by the human, decided by the agent, or unknown. How the human was
  asked (facts, options, a recommendation) is the guide's business and is not recorded.

**Recommendation:** A. The ladder has carried two sessions without strain, and the cost study
(F45) needs few, stable categories. A human reading an autonomous item after is a review, which
REVIEW records, not a rung. Delegation (B) is real but is about who asked, so it belongs to
attribution (Q3), where it does not split the counts.

### Q2. What carries a mode

- **A. The item:** one mode for the item as it stands, the latest declaration, as 0.6.0 has it
  for requirements, now on every kind.
- **B. Each part of the item:** the statement, the rationale, the options of a decision, each
  link, each with its own mode, since the human may write the statement and the agent the
  rationale.
- **C. Each write:** every change (a new item, an edit, a status change, a link, a review, a
  deferral, a change to the setup) records its mode, and spottor keeps that history. The mode of
  an item, or of one part, is computed from it.

**Recommendation:** C. F45 compares what each mode later cost, so it needs the mode each version
was written at, not only the latest one; and acts like a review or a deferral are choices of their
own, which an item-level mode cannot hold. Per-part modes then come for free (the last write to the
statement). Where the history is stored is a storage question for later.

### Q3. Who is recorded beside the mode

- **A. The mode only.**
- **B. The mode and an author:** a person, or an agent by name and model.
- **C. B, and on whose behalf:** for an agent, the human it worked for, and whether that human
  asked for this one to be decided by the agent (delegation, Q1 B).

**Recommendation:** C. One human will run several agents and models over time, and F45's
comparison is only fair if it can tell them apart, and tell a choice the human handed over from
one the setup allowed. spottor fills in what it can (the git identity; the agent from the
environment), so the cost to the writer is small.

### Q4. How code carries its mode

- **A. Per requirement,** as 0.6.0's `code_mode`: one mode for all the code that builds it.
- **B. Per anchor:** each place in the code that cites a requirement carries its own mode.
- **C. Per commit:** each commit records its mode and author (a git trailer, say), and spottor
  reads the mode of any line from git blame. A requirement's code mode is computed from the lines
  its anchors cover.

**Recommendation:** C. Code changes in commits, and blame already ties every line to one; a mode
per requirement mixes code written at several rungs, and a mode per anchor puts provenance into the
source. The cost: a squash merge must keep the trailers, and a commit mixing rungs has to be split.

### Q5. The autonomy setup

- **A. A ceiling per scope** (the spec, each area): the highest rung an item may be written at.
  Each write declares its mode; spottor refuses one above the ceiling.
- **B. A default and a ceiling per scope:** the rung the agent works at unless told otherwise, and
  the highest it may go. A write that names no mode records the default.
- **C. B, with kinds as scopes too** (decisions at `options`, the rest at `recommend`), the
  strictest ceiling holding. `init` asks for the setup before the first item, and a change to it is
  a write with a reason and a mode like any other (F8).

**Recommendation:** C. F1 asks for a spec-wide default and the areas or kinds that differ, set
first; a default alone cannot refuse anything (F6) and a ceiling alone does not say how the agent
should work. Risk as a scope is SG-AUTO-05, in a later batch.

### Q6. Whether automation is an area

- **A. AUTO as its own area:** rungs, setup, ceilings, risk, the activity log and check-ins.
  MODEL holds only the slot for a mode and author on each write.
- **B. Modes in MODEL;** the activity log and check-ins in a small area of their own.
- **C. All of it in MODEL.**

**Recommendation:** A. It is one subject (how far the agent goes and what that costs, F45), with
its own words (rung, ceiling, active), and a user with no agent could switch it off as a whole.
MODEL needs only the slot, which keeps MODEL-R005's direction: AUTO cites MODEL, not the reverse.

### Answers

nikessel did not answer: before answering, they delegated the automation session to the agent
(change of plan, overnight, 2026-11-25). The agent answered each question as it believes nikessel
would have, with how sure it is of that (F47). Each is ruled in `../suggested/02-automation.md`.

1. **The rungs:** A, with delegation recorded as attribution (Q3). *Confidence: medium.* nikessel
   has used 0.6.0's ladder for two days without objecting to its shape; what they changed was
   the meaning of one rung (F3). The agent is less sure that nikessel would not want `delegated`
   as a rung of its own, since this whole night is delegated.
2. **What carries a mode:** C, each write. *Confidence: medium-high.* F45 asks for revisions tied
   to the mode an item was written at, which needs the mode of each version.
3. **Who is recorded:** C. *Confidence: high.* F47 asks for attribution "too, or the mode alone".
4. **Code:** C, per commit, with a requirement's mode computed. *Confidence: low.* It follows F45
   best, but it puts a git trailer on every commit; nikessel may prefer 0.6.0's per-requirement
   mode for its simplicity.
5. **The setup:** C. *Confidence: medium-high.* F1 and F8 ask for exactly this.
6. **An area:** A. *Confidence: medium.*

The agent's recommendations above were A, C, C, C, C, A; the answers equal them. That is expected
when the agent answers for nikessel, and it is the case F45 is meant to watch: nothing here was
tested against nikessel's own view.
