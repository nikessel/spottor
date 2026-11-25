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

These were made on the code branch (`code/spottor`), after the spec above. The first is a question
for nikessel; the rest are rulings to check.

- **Question: does the converter break "never copy text from the old tool"?** spottor's built-in
  terms are fewer than toulmin 0.6.0's, so the converter (`tools/convert`) brings into the spec's
  dictionary the 28 old built-in terms that the converted statements use: anchor, author, builder,
  citation, cite, claim, code, construction, dictionary, drift, due, enforcer, grounds, guard, id,
  kind, live, measure, one-way, parent, rest, review, revision, spec, statement, term, test,
  vocabulary. 22 definitions are copied word for word from 0.6.0's `core_terms.json`; 6 are
  rewritten (guard, claim, grounds, measure, live, due). The rule was read as covering the code
  and the guides, and a definition as part of the spec. If it covers definitions too, the 22 are
  to be rewritten before the code PR merges.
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
- **Seven requirements are enforced by construction alone**, not also by their tests: MODEL-R002,
  MODEL-R006, MODEL-R010, MODEL-R012, REVIEW-R003, REVIEW-R004, REVIEW-R011. The tests that
  exercise these types exist but are not anchored as enforcers, so a change to them does not
  show as drift on these requirements.
