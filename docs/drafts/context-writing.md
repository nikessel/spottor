# Writing context: principles, the new items, samples, and how the work is split

Status: **proposal for nikessel's agreement, 2026-11-26.** Nothing here is written to the spec yet.
It applies the rulings in `options/decision-context-batch-1.md` and the plan
`/root/.claude/plans/cheerful-whistling-firefly.md`. Once agreed, part 1 becomes the guide
`guides/context.md`, and part 3 becomes spec items.

## 1. Principles

1. **Write for a developer who wasn't there.** The reader is a capable developer who has not seen
   this work, or saw it a month ago and forgot. The context tells them what they need to judge
   the item: what it is, why it exists, what was weighed, and what it touches. It is the
   explanation you would give a colleague reviewing your implementation.
2. **The less a human was involved, the more you explain.** An item taken without a human
   (nobody reviewed it) gets the full explanation, because the reader knows nothing of how it
   came about. An item decided with nikessel gets a shorter record. It is still written down, so
   that months later the reader can see why it was decided, and if it was wrong, how it went
   wrong.
3. **Length has an upper limit and no minimum.** A simple item gets a short context. If the
   context of one item needs more words than the limit for its rung, the item is probably doing
   too much and should be split. Default limits for the background, set in `[context] max_words`:
   - `facts_only` 300
   - `options` 400
   - `recommend` 600
   - `autonomous` 800

   References don't count toward the limit.
4. **Reference, don't repeat.** When a report, a spike, another decision or a finding already
   explains something, put its id in `refs` and say in one sentence what it shows. Don't copy it.
5. **For a decision, the context and options are the blind part.** The background, the question
   and the options are shown before the answer. They must not reveal or hint at the choice:
   - argue every option at its best, at a similar length, with its real gain and real cost;
   - no "currently", "today" or "the code does";
   - the reasons for the choice go only in `chosen.because` and `rejected`.

   Other kinds (requirements, needs and so on) have no hidden answer. Their background may
   explain directly.
6. **Show the shape.** Where an option changes data, a file or a command, its `shape` shows it: a
   few lines of JSON, TOML or a command line. Abstract prose about data structures is not enough.
7. **Keep it current.** When a human reviews an item, the outcome (agreed or changed, with a
   note) goes into `context.reviews`. When a decision changes, the agent removes the background
   that no longer applies in the same change. Git keeps the old text, so the context doesn't
   grow without bound.
8. **Define terms on first use.** Define spottor's own words (mode, rung, ceiling, anchor,
   enforcer, pin, revision) in a clause the first time they appear, or point to the dictionary
   term.
9. **Plain English and the house style.** Short sentences, active voice, lists where they help.
   No undefined jargon, no marketing words, no emoji. Inline code for commands, files and
   fields. Never copy text from toulmin 0.6.0 or its spec; describe it in your own words.
10. **Honest about the record.** Say who decided and how sure they were where it matters. Say what
    is unverified ("not run", "from memory") rather than implying it was checked.

## 2. What each kind's context covers

The figures in brackets are typical sizes, not rules. The hard limit is the per-rung maximum
above.

- **Decision, taken without a human** (≈ 250–600 words):
  - the problem and the terms;
  - why it matters, with one concrete scenario;
  - what it touches (needs, findings, other decisions);
  - what 0.6.0 or comparable tools do;
  - what nikessel said before that bears on it.

  It also has 2–4 options, each with summary, shape where it applies, gain and cost. `chosen.because`
  says why; each rejected option gets a reason of one or two sentences.
- **Decision, taken with nikessel** (≈ 80–250): the question as it was put, what nikessel said
  (quoted briefly, with the batch and question number), and the options as weighed. The same
  option fields apply.
- **Question** (≈ 150–500): like a decision taken without a human, but there is no answer yet,
  and the options must be complete enough for nikessel to pick.
- **Requirement** (≈ 40–200):
  - why this statement, in one or two sentences;
  - what it covers and what it leaves out;
  - how it is checked: the enforcer, and why a stronger one wasn't possible;
  - which decision it rests on (in `refs` and a clause, not restated).
- **Need** (≈ 60–200): whose need it is, the situation that gives rise to it, what goes wrong
  without it, and where it came from (session, finding).
- **Non-goal** (≈ 60–200): what is excluded, why, and what it would cost to include it later.
- **Dimension, group** (≈ 40–150): what it is for and how it is used.
- **Report, assumption** (≈ 40–150): what was measured or assumed, how, and what rests on it.
  The report's own `.md` holds the content; the background only places it.

## 3. The spec items for this change (Phase 0)

The agent writes these for nikessel, as `kept`. Ids are given by spottor; the letters below are
placeholders. Each decision gets a full context in the new shape, and AUTO-D009 is the sample in
part 4.

**MODEL** (mode `options:human_first`: nikessel answered before seeing options)

- **MODEL-Da "Every item carries its context".** Ruling: every item holds a context (background,
  references, reviews), kept outside the item's meaning. Options:
  - `core`: in every kind;
  - `decisions`: decisions only;
  - `beside`: a markdown file next to each item.

  Chosen `core`.
- **MODEL-Db "A decision keeps its question and options apart from its answer".** Options:
  - `apart`: question and options, then chosen and rejected by key;
  - `inline`: each summary inside chosen and rejected, as before.

  Chosen `apart`. Questions use the same option shape.
- **MODEL-Dc "Context has an upper bound, set per rung".** Mode `recommend:agent_first`. Options:
  - `upper`: an upper bound per rung, no minimum;
  - `both`: a minimum and a maximum;
  - `fixed`: one fixed limit.

  Chosen `upper`. A missing part is the lint `missing-context`, whose level is configured.
- **Requirements (MODEL):**
  - spottor SHALL hold, for each item, a context of a background, references and reviews.
  - spottor SHALL keep the question and the options of a decision apart from its choice.
  - IF an item lacks a part of the context that its kind needs, THEN spottor SHALL report a
    diagnostic at the level that the configuration sets.
  - IF the background of an item holds more words than the configuration allows for the rung of
    the item, THEN spottor SHALL report a warning.
  - IF the references of a context name an item that does not exist, THEN spottor SHALL report an
    error.
  - spottor SHALL keep the revision of an item when only its context changes.
  - spottor SHALL write the context of an item and the options of a decision on command.

**REVIEW** (mode `options:human_first`)

- **REVIEW-Da "A person's review ends a decision taken alone".** Ruling: an item is taken without
  a human until a person reviews it, and the review's outcome joins its context. Options:
  - `entry`: a review entry; `on_behalf` stays, so confidence can later be compared with
    outcomes;
  - `clear`: remove `on_behalf`;
  - `status`: a new lifecycle state.

  Chosen `entry`.
- **Requirements (REVIEW):**
  - WHEN a person reviews an item with an outcome, spottor SHALL add the outcome, the date and the
    person to the context of the item.
  - IF an agent records a review outcome, THEN spottor SHALL refuse the write.

**VIEW** (mode `options:human_first`)

- **VIEW-Da "What is shown first follows the autonomy".** Options:
  - `follow`: blind first when the item was taken without a human, answer first otherwise;
  - `always-blind`;
  - `always-answer`.

  Chosen `follow`.
- **Requirements (VIEW):**
  - WHILE a decision is taken without a human, spottor SHALL show its choice after its background,
    question and options, folded.
  - WHEN `show` runs with `--blind`, spottor SHALL leave out the choice of a decision.

**ANCHOR / AUTO** (mode `recommend:agent_first`: options shown, and nikessel chose otherwise than
suggested)

- **AUTO-D009 amended.** Ruling: the code mode is a property of the anchored code, held once for
  each piece of code. Options:
  - `requirement`: one mode per requirement, as before;
  - `link`: one mode per requirement's anchor;
  - `code`: one record per piece of code, which requirements name;
  - `commit`: a trailer on each commit, read through blame;
  - `notes`: line attribution in git notes.

  Chosen `code`.
- **ANCHOR-Da "Code records are kept in one file, keyed by selector".** Options:
  - `file`: `code.json` keyed by selector;
  - `ids`: `CODE-NNN` files that requirements name by id.

  Chosen `file`.
- **Requirements (ANCHOR / AUTO):**
  - AUTO-R011 amended: spottor SHALL record the code mode of each anchored piece of code once,
    whatever the number of requirements that anchor it.
  - WHEN an anchor names code that already has a record, spottor SHALL keep the mode of that
    record unless the write declares another.
  - IF the code mode of a piece of code is above the ceiling of a requirement that anchors it,
    THEN spottor SHALL refuse the write.
  - IF a requirement names code that has no record, THEN spottor SHALL report an error.
  - IF no requirement names a code record, THEN spottor SHALL report an error.
  - spottor SHALL count the anchored code of each mode in the statistics of modes.

**STORE / CLI** (mode `options:human_first`)

- **STORE-D004 amended "A run finds the spec around it".** Ruling: a run uses the spec whose
  directory holds the place where it runs; else the specs at or below that place; else the one
  spec in the repository. The root stays the git root.
- **CLI-Da "Typed paths are read from where spottor runs".** Options:
  - `here`: the current directory, as Cargo does;
  - `root`: the repository root, as before.

  Chosen `here`.
- **Requirements (STORE / CLI):**
  - WHEN spottor runs inside the directory of a spec, spottor SHALL use that spec.
  - WHEN no spec is at or below the directory where spottor runs, and the repository holds one
    spec, spottor SHALL use that spec.
  - spottor SHALL read a selector typed on the command line relative to the directory where it
    runs, and store it relative to the repository root.

## 4. Samples

### AUTO-D009 in the new shape

This decision was taken without a human, then changed on review, so it also shows a review entry.

```json
{
  "title": "Code carries its mode for each piece of code",
  "context": {
    "background": "A **mode** records how much the agent decided in a piece of work, as a rung on a ladder: `facts_only`, `options`, `recommend`, `autonomous` (or `unknown:WHY`). Items record the mode of each write in `writes`. This decision is about the *code*: how the mode the code was written at is recorded.\n\nAn **anchor** ties a requirement to the code that implements or enforces it: a selector such as `src/cli/commands/check.rs::run` and a hash of that code. Spec ids are not allowed in source files (ANCHOR-D007), so a mode record lives in the spec or in git.\n\nWhy it matters: NEED-003 and F45 ask for an honest record of how much of each item and each piece of code the agent decided, so that the rungs can later be compared by what they cost (how much `autonomous` code was rewritten, against code written with the human closer). The comparison is only as fine as the record.\n\nThe hard cases:\n- **Shared code:** 56 of the 543 anchored selectors are named by more than one requirement; `check.rs::run` by seven. Whatever holds the mode must give such code one answer.\n- **Mixed authorship:** the agent builds a function and nikessel later rewrites part of it by hand.\n- **Linking existing code:** anchoring code that already exists to a further requirement says nothing about how that code was written.\n\nGit's author field does not answer it: Claude Code adds a `Co-Authored-By` trailer that says an agent took part, not at which rung. toulmin 0.6.0 held one `code_mode` per requirement. The outside tool git-ai records per line, in git notes, which lines an agent wrote.",
    "refs": ["NEED-003", "AUTO-R011", "ANCHOR-D007"],
    "reviews": [
      {"date": "2026-11-26", "by": "nikessel", "outcome": "changed",
       "note": "The mode belongs to the code: two requirements can anchor the same code, so neither the requirement nor the link can hold it. It is kept in the spec, not in commit trailers: a trailer means walking history, and it grows with every requirement linked to the same code."}
    ]
  },
  "question": "Where does spottor record the mode that a piece of code was written at?",
  "options": {
    "requirement": {
      "summary": "One mode on each requirement, set when it is built.",
      "shape": "\"code_mode\": \"autonomous\"   (a field on the requirement)",
      "gain": "One field and one flag; easy to total per rung.",
      "cost": "Shared code gets one mode per requirement, which can disagree; a later edit or a new link changes it without anyone writing that code."
    },
    "link": {
      "summary": "One mode on each anchor inside a requirement.",
      "shape": "\"implementation\": [{\"selector\": \"src/x.rs::f\", \"hash\": \"…\", \"mode\": \"autonomous\"}]",
      "gain": "Finer than one per requirement; rides on the anchor hash, so a change to the code is already noticed.",
      "cost": "Code anchored by several requirements holds several copies of its mode, which can disagree."
    },
    "code": {
      "summary": "One record per piece of code, holding its hash and mode; requirements name it.",
      "shape": "code.json: {\"src/x.rs::f\": {\"hash\": \"…\", \"mode\": \"autonomous\"}}\nrequirement: \"implementation\": [\"src/x.rs::f\"]",
      "gain": "One answer per piece of code however many requirements name it; linking existing code does not change it.",
      "cost": "A new file to keep in step with renames and removals; one mode per piece of code, so an edit inside a function still shares its label."
    },
    "commit": {
      "summary": "A trailer on each commit, read through `git blame`.",
      "shape": "Spottor-Mode: recommend:human_first   (a commit trailer)",
      "gain": "Line by line, so mixed authorship is exact; churn per rung comes from history.",
      "cost": "Costly and slow to read; rebases and squashes must keep trailers; the record lives outside the spec."
    },
    "notes": {
      "summary": "Line attribution in git notes written by the agent's harness, as git-ai does.",
      "shape": "refs/notes/…: line ranges → agent session",
      "gain": "Exact for mixed commits, with nothing to type.",
      "cost": "Needs a hook in every agent and an outside format; notes are not pushed by default; says agent or human, not the rung."
    }
  },
  "ruling": "The code mode is a property of the anchored code, held once for each piece of code.",
  "chosen": {"key": "code", "because": "Two requirements can anchor the same code, so only a record of the code itself gives one answer; it stays in the spec, where it can change over time and be found without walking history."},
  "rejected": {
    "requirement": "Shared code would carry as many modes as requirements, and linking existing code would overwrite how it was written.",
    "link": "The same code anchored twice holds two copies that can disagree.",
    "commit": "Reading it means walking history, and a trailer grows with each requirement linked to the same code.",
    "notes": "Outside the spec, not pushed by default, and it gives agent or human rather than a rung."
  }
}
```

### A requirement (AUTO-R011 as amended)

> **background:** The mode the code was written at is what F45 compares against later churn, so
> each piece of anchored code needs exactly one. The record sits on the code (AUTO-D009), so a
> requirement that links existing code does not change how that code is said to have been
> written. Checked by tests, since the mode is read from files at run time, where the compiler
> does not reach.
> **refs:** AUTO-D009, NEED-003

### A need (NEED-003)

> **background:** nikessel wants to know, later, which parts of the spec and the code the agent
> decided, and at what rung. Without that, there's no way to tell whether letting the agent
> decide more paid off or caused rework (F45). It came from session 1. It is the reason every
> write records a mode, and the reason code records one too.
> **refs:** AUTO-D009

### A question from the review pass (RV-RULE-01, a ruling left open)

This becomes **AUTO-Qn "Where a write of unknown mode stands against a ceiling"**. Its
background is the brief's context, cut to what a reader needs and checked against the code. Its
options are the brief's three, each with summary, shape, gain and cost. There is no answer until
nikessel gives one.

## 5. How the work is split

1. **Phase 0 items:** I write them myself (part 3), after you agree.
2. **Code, migration, viewer (Phases 1–4 and 6):** I write them myself, in sequence. They touch
   the same files, so splitting them gives conflicts.
3. **Context content (Phase 5), with Opus 5.5 subagents:**
   - **Pilot first.** One agent writes the AUTO area (14 decisions, the requirements, AUTO's
     questions from the review pass). You read it, in the viewer or as a file, and we adjust part
     1 and 2 before anything else is written.
   - **Then one agent per remaining area** (ANCHOR, CLI, GUIDE, LANG, MODEL, PARSE, REVIEW, STORE,
     VIEW), plus one for the spec-wide kinds (needs, non-goals, dimensions, groups, reports, the
     assumption).
   - Each agent gets parts 1 and 2 and the AUTO pilot as the model, and reads:
     - the item JSON;
     - the SG drafts and session batches it came from;
     - the findings (`old-tool-findings.md`);
     - the code and the existing briefs.

     It writes a draft file (`/root/spottor-build/context/<AREA>.toml`) and nothing else.
   - **I check every draft before applying it:**
     - limits and refs (by script);
     - neutrality of the decision options (by script and by reading);
     - facts against the code (by sampling).

     Then I apply it through spottor's own commands, so every change is a recorded write
     (`autonomous`, for nikessel, delegated).
4. **Questions from the review pass:** the 13 rulings, 7 format changes and 5 spec rewordings
   become Question items in their areas. They are written by the agent for that area.

## 6. To agree before starting

1. The principles in part 1, and the limits per rung (300 / 400 / 600 / 800 words).
2. What each kind's context covers (part 2), and the typical sizes.
3. The Phase 0 items, their options and the chosen keys (part 3).
4. The samples (part 4): is AUTO-D009 the right depth and shape?
5. The process (part 5): pilot on AUTO, you read it, then the rest.

## Answers, round 1 (nikessel, 2026-11-26)

- Principle 1 extends to the developer who *was* there and forgot.
- Context is always written in full; the amount in absolute terms is the model's judgment (a small
  item needs little). "The less a human was involved, the more you explain" becomes a rule for
  *display*, not for writing.
- Context is split into **levels of detail**. Limits are per level (and per kind, with defaults),
  not per rung. Configuration allows a minimum and a maximum per level; this repo sets no minimum.
  Each level's default is relative to the one before (an addition of N words). The first level is
  a short summary. Names and numbers to be proposed.
- spottor's commands are run by an agent, which filters by level and decides what to bring up; the
  guide tells it how. The viewer picks its default depth from one metric: the time since a human
  last looked at the item. Never counts as the longest possible time.
- Keeping context current: a change to the code or a rephrased item triggers a re-review of the
  context (revise, remove what no longer applies).
- The principles go into the guide.
- Writing context has its own automation setting, separate from the kind's mode, defaulting to
  autonomous.
- Warn or deny on missing context is configurable.
- Shape includes code (real or pseudo code); anything markdown can hold. Diagrams later.
- A reference can quote a part of a report (a sentence), read inline.
- An example configuration lists every option at its default; a test keeps the code's defaults
  and the example in step, and holds that the example lists every option. A need and a
  requirement against drift. This repo's own configuration stays as it is (it sets non-defaults).

## Agreed in round 2 (nikessel, 2026-11-26)

The agent proposed, nikessel agreed (the chat after 0d7c030):

- **Levels** (each adds to the one before; markdown, code blocks allowed; a small item may stop at
  `summary`; depth is the model's judgment): `summary` (default max 60 words), `overview` (+200),
  `detail` (+400), `record` (+600). Per-kind defaults; requirements about half. Configuration takes
  a min and a max per level and kind; this repo sets no minimum.
- **Shape**: not tied to one level. An option (and a context) may hold several shapes, each placed
  at the level the model judges: a one-line shape can sit at `summary`, an elaborate one at
  `detail`. Shapes are code, pseudo code, JSON, TOML or a command; diagrams later.
- **Last seen by a human**: the latest of a write by a person, a write by an agent at a rung below
  `autonomous`, and a review entry by a person; never counts as infinitely long ago. Only recorded
  events count; the viewer keeps no state.
- **The agent records human reviews** (into the guide): when nikessel gives feedback on an item, in
  the viewer or in conversation, the agent marks it reviewed by nikessel. If the agent then changes
  the item, the new version is not reviewed, unless nikessel agrees to the change; then it is.
- **Viewer defaults by last seen**: within 7 days `summary`, 30 `overview`, 90 `detail`, older or
  never everything, with decisions blind first. The command-line tool shows what the agent asks
  for, by level.
- **Re-review triggers** (proposed; nikessel did not object): the item is rephrased, its anchored
  code changes, or a referenced item changes. `context.as_of` pins the item's revision when its
  context was last checked; a due context is a new lint, warning by default; a context write or
  `spottor context ID --reviewed` clears it.
- **Quotes**: a ref may carry a quote copied from a report, shown inline; `check` errors when the
  quote no longer appears in the report.
- **Context automation**: the autonomy setup gets a `context` entry, its own default and ceiling,
  default `autonomous`, whatever the kind's own mode.
- **Example configuration**: `spottor.example.toml` lists every option at its default; a test holds
  that its values equal the code's defaults and that it lists every option. A need (documented
  defaults never drift from the tool's) and a requirement for it.
- **Process**: format first; then one agent pilots the AUTO area; nikessel reads it; adjust the
  guide; then the other areas.

Next: rewrite part 3 (the spec items) and redo the AUTO-D009 sample in levels, and ask nikessel for
a yes on that list alone.
