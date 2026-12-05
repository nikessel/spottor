# The least-confident decisions of the overnight spec (2026-11-25)

nikessel left on 2026-11-25 at 20:00 CET and asked the agent to write the rest of the spec, and the
code, on their behalf. Of the 89 decisions, nikessel ruled 22; the agent took 67, each resting on an
assumption "nikessel agrees: ..." graded by the agent's confidence (4 low, 33 medium, 28 high,
2 very high). This list is where a review should start: least sure first, then the choices the
agent made outside any one decision.

Each id is a decision in `docs/spec/spottor`. A decision with low or medium confidence and a costly
or one-way lock-in justifies H21 (weak grounds) until nikessel reviews it.

## Low confidence

| Id | Decision | Why the agent is unsure |
|---|---|---|
| AUTO-D009 | The code of a requirement carries one mode, declared when it is built | The agent first chose a trailer on each commit (read by blame) and changed to this simpler design on the coordinator's advice. Coarser: a requirement whose code was written partly by a human and partly by the agent has one mode. |
| LANG-D005 | Needs keep the shape of a requirement (EARS, the product as the subject that lets a user act) | nikessel may prefer free-form needs; the shape is what the old tool did, not something nikessel ruled. |
| AUTO-D012 | Risk is nested: criticality of the spec, risk of an area relative to it, of an item relative to its area | Three levels may be more than nikessel wants; one flat risk per item was the alternative. |
| AUTO-D014 | Disagreement is a setting that the guide reads; check-ins are recorded with a reminder after N writes above recommend | The count that triggers a reminder, and whether a reminder is wanted at all, were guesses. |

## Medium confidence, costly or one-way

| Id | Decision |
|---|---|
| AUTO-D007 | The rungs: facts only, options, recommend, autonomous, unknown, with agent first or human first. **No rung for "delegated"**: delegation is recorded on the write instead (AUTO-D008). |
| AUTO-D008 | Each write records its mode, its author, and for an agent the human it wrote for and whether that human delegated. |
| AUTO-D013 | A report totals, for each rung, the items written, how many were amended or retired later, and the active time. |
| LANG-D004 | A spec declares its subjects (the product by its name, each system as a term); each requirement names one. |
| STORE-D005 | The layout of a spec: a directory with settings, dictionary, a directory for each kind and area, a file of retired items. |
| ANCHOR-D007 | A spec id written in a content file is an error; the way from a file to its items is a command. |
| PARSE-D007 | A custom parser runs once per run, after the user allowed it, and is stopped after it fails on several files in a row. |
| CLI-D003 | About twenty commands, merged from the forty of toulmin 0.6.0. |
| VIEW-D006 | The dependency budget: a short list of crates, no async runtime, no network crate, no code in another language. |

The other 24 medium-confidence decisions are cheap to change; `toulmin trace <ID>` shows each, and
every one names its draft (SG-...) in its context.

## Choices outside any one decision

- **Area codes.** The draft area "Rust" is PARSE (it holds the Rust parser and the custom parsers),
  and "Governed content" is ANCHOR, because an area code has at most six letters.
- **Dropped: a mode trailer on each commit.** See AUTO-D009; the rejected option is recorded there.
- **Git filters are not applied when hashing** (ANCHOR, ruled by nikessel in F28/F31 as "not yet"):
  a file with a clean/smudge filter or `text=auto` line endings hashes differently from `git
  hash-object`. Noted, not specified.
- **Five needs had no requirement** and got one each, written by the agent: MODEL-R015 (a one-way
  requirement rests on a decision, NEED-006), MODEL-R016 (a non-goal names its guards, NEED-011),
  STORE-R014 (a newer format with the same first number is read, NEED-024), VIEW-R009 (one second
  on a repository of ten thousand files, NEED-026), CLI-R018 (existing content can be anchored,
  NEED-028).
- **What a non-goal's guard is** (MODEL-R016 used the word without defining it; the lead ruled it
  while building): a guard is a sentence naming something a builder would likely add unasked that
  the non-goal blocks. A non-goal holds a list `guards`; toulmin 0.6.0's `inference` field becomes
  its first entry, and `new wont` takes `--guard`, repeatable. An empty list is a warning, not an
  error, so a non-goal can be written before its guards are known.
- **Read-only storage requirements answer the crash and contention dimensions as `holds`**
  (STORE-R004, R005, R007, R008, R009): a run that only reads loses nothing when cut short, and
  sees a whole file because every write renames. This cleared C26 honestly but adds tests.
- **Decisions no requirement carries** justify O03: the build-process decisions CLI-D015 to D018,
  the converter (CLI-D002), the command count (CLI-D003), the readme (GUIDE-D004) and the risk
  setting (MODEL-D021).
- **Every assumption "nikessel agrees: ..." with medium or low confidence** is graded `about-even`;
  each is due for review on 2027-01-25 at the latest, or when nikessel changes the decision.

## Choices the lead made while building spottor

These were made on the code branch (`code/spottor`), after the spec above. They are rulings to
check; the first was a question, which the coordinator answered.

- **Answered: the converter copied old text, so the copies were rewritten.** spottor's built-in
  terms are fewer than toulmin 0.6.0's, so the converter (`tools/convert`) brings into the spec's
  dictionary the 28 old built-in terms that the converted statements use. It copied 22 of their
  definitions word for word from 0.6.0's `core_terms.json` and rewrote 6. The coordinator ruled on
  2026-11-25 that the copies break "never copy text from the old tool". All 28 now have
  definitions of our own, with the same meaning, in the spec and in the converter's
  `term_overrides`. The 170 items that use the 22 terms were reviewed against the new wording.
- **Allows mapped, not carried over in bulk.** toulmin 0.6.0's allows of L21 become spottor's
  L005, and those of H21 become R003. The other allows in the 0.6.0 spec (H25, O03, L20, C21)
  are dropped: spottor's check either has no such code or does not raise it on this spec.
- **One selector may implement a requirement and enforce it by construction** (a type whose shape
  makes the wrong state unwritable is both). It still holds each role once. The anchor check
  refused this at first; the fix is in commit 975b812, with a test.
- **Ids are allowed in tests, guides and `docs/format.md`.** spottor.toml's `[govern]
  ids_allowed` exempts `tests/**`, `guides/**` and `docs/format.md` from ANCHOR-D007 (a spec id
  in a content file is an error): tests build specs of their own whose ids match by chance, and
  the guides and the format document show ids as examples.
- **One requirement is enforced by construction alone**, not also by a test: MODEL-R010 (each
  item is in one state of the one lifecycle, held by the `Lifecycle` type). The review pass gave tests to
  the six others first listed here (MODEL-R002, MODEL-R006, MODEL-R012, REVIEW-R003, REVIEW-R004,
  REVIEW-R011): MODEL-R002, MODEL-R012 and REVIEW-R011 held text that could be empty, which a
  `String` does not refuse, so they were not construction in fact until a non-empty text type
  replaced it.
- **`amend --wording-only`** is the lead's choice of how an author marks a change as wording only
  (REVIEW-R014 had no way to mark one but a hand edit). CLI-D009 keeps one command for rewording,
  so it is a flag of `amend`, not a command `rephrase`; the tool trusts the mark, as REVIEW-D011
  rules, and the citing items still come back.

## Found by the review pass

After the build, four reviewers that did not write the code read all of it, each for one concern:
invalid states the types allow, error handling, tests that prove what the code does when it runs,
and fidelity to this spec (each of the 138 requirements against the code, mostly by running the
binary). Each fix came with a test that failed on the old code and is anchored as an enforcer of
the requirement it proves.

| Review | Findings | Fixed | Listed below |
|---|---|---|---|
| Error handling | 16 | 15 | 1 |
| Invalid states | 13 | 9 (one in part) | 4 |
| Tests | 11 | 11 | 0 |
| Spec fidelity | 46 | 29, and one in part | 16 |

These are left for nikessel, because each needs a ruling, a change of the file format, or a
rewording of the spec:

**Rulings**

- **Where `unknown` sits among the rungs** (AUTO-D007 lists it without placing it). The code now
  ranks a write of unknown mode above every ceiling below autonomous, so it is refused where a
  ceiling applies. The alternative: refuse unknown for new writes and keep it only for history.
- **Whether a delegated decision's on-behalf grade is "the grade of an item"** (REVIEW-R002). A
  fall in it brings no citer back now. Counting it means re-pinning the citers of the 67 delegated
  decisions in this spec. The same question holds for the grade of a need's link to a group
  (REVIEW-D004).
- **Which files the spec-id scan reads** (ANCHOR-D007 says any content file; the code reads only
  governed directories and anchored files). Reading every file reports the ids in this
  repository's README and drafts unless `ids_allowed` names them.
- **Whether every command's output is limited** (CLI-R004): only `check` and `lint-text` are now.
- **What a test is in a custom language** (PARSE-R007, PARSE-D006): with a custom parser, test
  enforcers are never checked, and a line-range test enforcer is accepted as it is.
- **Whether `move` rewrites old ids in other items' prose** (CLI-R010, CLI-D010): it does not;
  rewriting prose changes their wording.
- **Which directories the spec walk skips** (STORE-R009): every dot directory and every `target`
  directory at any depth, and nothing below a spec.
- **The exit code of a refused write** (CLI-D008): `render` and `fmt` exit 1 on an unreadable
  spec, and `fmt` exits 0 when there is no spec.
- **Ids in prose in the views** (VIEW-R004): shown bare, not as links, because a prose id may not
  resolve.
- **Weak grounds** (REVIEW-R006, REVIEW-D006): no command takes the sentence on why (a hand edit
  only), and the reach is fixed in the code though D006 says configuration.
- **Unknown files in a spec directory** (STORE): a misspelled kind directory is never reported;
  that needs a ruling on what else may live in a spec (a README, the views, a nearer
  `spottor.toml`).
- **When a missing enforcer is reported**: a requirement may list one enforcer class twice, and a
  listed class with no anchor is not reported; a check fires on every requirement not yet built.
- **Items named inside review points and deferral events** are not checked as links; an event that
  names a missing item never fires, and only the backstop check bounds the wait.

**Format changes**

- **Five kinds record no terms** (LANG-R009): an assumption, question, spike, dimension or group
  whose term is redefined does not come due. Needs and non-goals were fixed in the review.
- **The vocabulary has no history** (AUTO-R001): `word add` and `word remove` record no mode,
  author or ceiling, since the vocabulary file is shared by specs.
- **An area has no lifecycle** (MODEL-R010, MODEL-D001 counts the area as a kind): either exempt
  it in the decision or add one.
- **Directory-anchor drift keeps only tree ids** (ANCHOR-R012): git may collect the objects, and
  the diff is then lost.
- **The Rust normal form** (PARSE-R004) misses rustfmt's removal of nested parentheses and the
  merging of derives, so such an edit drifts an anchor; a new form (after `rust-1`) changes the
  stored hash only of symbols whose text holds a pattern it rewrites.
- **A requirement not yet built holds the mode `unknown: not built yet`**, a value with a meaning
  of its own; removing its last implementation anchor keeps the old mode.
- **Small load checks no requirement asks for**: an option key is free text, and a decision's
  chosen key may equal a rejected one; an empty unknown mode, term names and reason keys load
  unchecked; a period may be renewed before it starts.

**Spec rewordings**

- **Text that is never linted** (LANG-R013, LANG-R008): non-goal guards, the reasons of later
  parents, `how_you_will_know`, the cost of a criticality and the spec title. Linting them reports
  errors in this spec's own text.
- **Another area's multi-word term passes** (LANG-R010), and the message names only its lone word.
- **Statements that claim more than their decisions**: STORE-R011 (each item in a file of its
  own), STORE-R012 (it names an index), ANCHOR-R001 (any item is anchorable; only requirements
  are, and a file whose name holds `#` or `:` is not anchorable whole), AUTO-R014 and AUTO-R017
  (overlap and active time per human).
- **Behaviour no requirement states**: content that does not read is an error, never an absence
  (suggested: "IF a content file does not read, THEN spottor SHALL report an error that names
  it"); a decision and the question it answers hold one link from both sides, and a check (M014)
  reports a hand edit that leaves one side; an unknown section of the configuration is an error;
  `check --due` keeps every error. A report whose markdown does not read is neither due nor
  re-hashed, and nothing says so.
- **Decisions no code carries**: AUTO-R006 holds, but no command sets `risk_binding`; STORE-D003
  says `check --fix` migrates the format, and nothing does.

**Limits of fixes made in the review**

- `check --base` checks the base spec with today's configuration. A custom parser is not allowed
  at the base (trust is kept per repository root), so its anchors fail there, which can hide an
  error of the same kind now.
- An old id is followed by `review`, `defer`, `anchor` and the links of `new`, but not inside a
  point (`--until X:word`, `--next`), and `review` and `defer` echo the id as it was typed.
- A delegated decision written without `--on-behalf-*` is refused now; one already in a spec
  without it is reported by no check.
