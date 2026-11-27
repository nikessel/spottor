# Writing context: principles, the new items, samples, and how the work is split

Status: **agreed by nikessel in round 3, 2026-11-26** (see the end). Being written to the spec. Parts 1 to 4 are rewritten to the design agreed in rounds 1 and 2 (the two sections at
the end). It applies the rulings in `options/decision-context-batch-1.md` and the plan
`/root/.claude/plans/cheerful-whistling-firefly.md`, whose format section the rounds replace.
Once agreed, parts 1 and 2 become the guide `guides/context.md`, and part 3 becomes spec items.

## 1. Principles

1. **Write for a developer who wasn't there, or was there and forgot.** The reader is a capable
   developer who has not seen this work, or saw it a month ago and no longer remembers it. The
   context tells them what they need to judge the item: what it is, why it exists, what was
   weighed, and what it touches. It is the explanation you would give a colleague reviewing your
   work.
2. **Always write in full.** Every item gets its whole context, whoever took part in it. A decision
   taken with nikessel is explained as fully as one taken without, so that months later a reader
   can see why it was decided and, if it was wrong, how it went wrong. How much an item needs is
   the writer's judgment: a small item may stop after its summary.
3. **Write in levels of detail.** A context has four levels. Each adds to the one before and reads
   on from it, so a reader can stop after any of them:
   - `summary`: what it is and why it exists, in two or three sentences;
   - `overview`: the terms, the problem, and what it touches;
   - `detail`: scenarios, hard cases, trade-offs, shapes, what comparable tools do;
   - `record`: where it came from and when: sessions, findings, what was said.

   Each level has a maximum number of words, set per kind in the configuration (part 3). A level
   that needs more is a sign that the item does too much and should be split. References, quotes
   and code blocks don't count toward it.
4. **How much is shown depends on the reader, not on how it was written.** The longer since a
   human last saw an item, the more of its context is shown. Never counts as the longest time. The
   viewer shows `summary` within 7 days, `overview` within 30, `detail` within 90, and everything
   after that or if never. The agent uses the same thresholds when it brings an item up, by asking
   `spottor show ID --level LEVEL` for the depth it needs.
5. **Reference, don't repeat.** Never repeat what the spec already holds in a better form: the
   item's own fields (title, statement, ruling, enforcers and why a stronger one wasn't possible,
   `on_behalf`, the writes with their dates, modes and authors, the links), another item, a report
   or a finding. Point to it instead: put its id in `refs` and say in one sentence what it shows.
   The one exception is a quote: when one sentence of a report is what matters, quote it in the
   reference; it is shown inline, and `check` makes sure the report still says it.

   (nikessel, 2026-11-26, on the AUTO pilot: "anything that is available in a better format should
   not be repeated", quotes from reports excepted.)
6. **For a decision, the context and the options are the blind part.** The levels, the question
   and the options are shown before the answer when no human has seen the decision. They must not
   reveal or hint at the choice:
   - argue every option at its best, at a similar length, with its real gain and its real cost;
   - no "currently", "today" or "the code does";
   - the `record` tells the history up to the question. How it was answered, and who suggested
     what, goes into `chosen.because`, `rejected` and the review entries, which sit behind the
     reveal;
   - the title is shown with the blind part, so a decision's title names what is decided, not the
     answer: "Where the mode of code is recorded", not "A record per piece of code holds its
     mode". The ruling states the answer.

   Other kinds have no hidden answer, so their context may explain directly.
7. **Show the shape.** Where an option or an item changes data, a file, a command or code, show
   it: real or pseudo code, JSON, TOML, a command line; anything a markdown code block can hold
   (diagrams later). In a context, a shape is a code block in the level where it helps. An option
   holds a list of shapes, each at the level you judge: a one-line shape can sit at `summary`, an
   elaborate one at `detail`. Abstract prose about data structures is not enough.
8. **Keep it current.** A context explains an item at a given revision, its anchored code and the
   items it references. When any of them changes, the context is due for another look (`check`
   says so). Revise it, and remove what no longer applies: git keeps the old text, so the context
   doesn't grow without bound. A context write, or `spottor context ID --reviewed` when nothing
   needed changing, clears it.
9. **Record the reviews a human gives.** When nikessel gives feedback on an item, in the viewer or
   in a conversation, the agent records a review entry for nikessel: the outcome (`agreed` or
   `changed`) and a note of what was said. If the agent then changes the item, the new version is
   not reviewed, unless nikessel agrees to the change; then the agent records that too.
10. **Define terms on first use.** Define spottor's own words (mode, rung, ceiling, anchor,
    enforcer, pin, revision) in a clause the first time a context uses them, or point to the
    dictionary term.
11. **Plain English and the house style.** Short sentences, active voice, lists where they help.
    No undefined jargon, no marketing words, no emoji. Inline code for commands, files and fields.
    Never copy text from toulmin 0.6.0 or its spec; describe it in your own words.
12. **Honest about the record.** Who decided, when, at which mode and how sure the agent was are
    in the writes and `on_behalf`; don't restate them. Say what those fields cannot hold, where it
    matters: who suggested which option, what a human said. Say what is unverified ("not run",
    "from memory") rather than implying it was checked.

## 2. What each level holds, by kind

Every item needs a `summary`. How far past it an item goes is the writer's judgment, within the
maximum per level (part 3).

- **Decision:**
  - `summary`: the question in plain words and why it matters;
  - `overview`: the terms, the problem, and what it touches (needs, findings, other decisions);
  - `detail`: one concrete scenario at least, the hard cases, what 0.6.0 or comparable tools do,
    shapes;
  - `record`: where the question came from (session, batch, finding, draft), what nikessel said
    before that bears on it, quoted briefly with the batch and question number.

  Besides the levels, the question, and 2 to 5 options, each with a summary, a gain, a cost and
  shapes where they apply. Every option that was weighed in the sources (a session batch, a draft,
  a report) is an option of the decision, so the options are the record of what was weighed. A
  decision that needs more than five, or whose options answer only part of its question, asks
  two questions and is split. `chosen.because` says why; each rejected option gets a reason of
  one or two sentences, specific to that option.
- **Question:** like a decision, with no answer yet. The options must be complete enough for
  nikessel to pick one.
- **Requirement:**
  - `summary`: why this statement;
  - `overview`: what it covers and what it leaves out; how it is checked, only where something
    is particular to this requirement and not already in its enforcer fields (a gap in what the
    enforcer proves, a second way it is held); the decision it rests on, only where a clause adds
    to the link (why this decision, or which part of it);
  - `detail`: edge cases, and the shape of what it reads or writes;
  - `record`: where it came from.
- **Need:**
  - `summary`: whose need it is and what goes wrong without it;
  - `overview`: the situation that gives rise to it, and what rests on it;
  - `record`: where it came from (session, finding).
- **Non-goal:**
  - `summary`: what is excluded and why;
  - `overview`: what a builder would be tempted to add, and what it would cost to include it
    later;
  - `record`: where it came from.
- **Dimension, group:** `summary`: what it is for; `overview`: how it is used.
- **Report, assumption:**
  - `summary`: what was measured or assumed;
  - `overview`: how, and what rests on it.

  A report's own `.md` holds the content; the context only places it.

## 3. The spec items for this change (Phase 0)

### The format the items describe

Every kind holds `context` in its core. It replaces `rationale` and the decision's list
`context`, and is not part of the item's meaning, so editing it changes no revision.

```json
"context": {
  "summary": "Markdown.", "overview": "Markdown.", "detail": "Markdown.", "record": "Markdown.",
  "refs": [
    {"item": "NEED-003", "revision": "8d1f0c2a77e4"},
    {"item": "EV-006", "revision": "3fa7119e2203", "quote": "One sentence copied from the report."}
  ],
  "reviews": [{"date": "2026-11-26", "by": "nikessel", "outcome": "changed", "note": "…"}],
  "as_of": {"revision": "570f81435470", "code": "9c1e0a7d2b44"}
}
```

- Levels may be left out from the end: an item may stop at `summary`.
- `refs` pin each referenced item's revision, as citations do; a changed target makes the context
  due.
- `as_of` holds the item's revision, and a hash over the hashes of its anchored code, when its
  context was last written or checked.

A decision (and a question, without the answer) keeps the question and the options apart from
the answer:

```json
"question": "Where does spottor record the mode that a piece of code was written at?",
"options": {
  "code": {"summary": "…", "gain": "…", "cost": "…",
           "shapes": [{"level": "summary", "lang": "json", "text": "{\"src/x.rs::f\": {\"hash\": \"…\", \"mode\": \"autonomous\"}}"}]}
},
"ruling": "…",
"chosen": {"key": "code", "because": "…"},
"rejected": {"requirement": "Why not, in one or two sentences."}
```

Configuration, every value at its default (this repo adds only the `[lints]` line, once the
content is in):

```toml
[context]                        # words each level adds, for decisions and questions
summary  = { max = 60 }          # a level also takes `min`; none is set by default
overview = { max = 200 }
detail   = { max = 400 }
record   = { max = 600 }
[context.kinds.requirement]      # the same for one kind, over [context]; built in: half
summary  = { max = 30 }          # for every other kind (question 3 below)
overview = { max = 100 }
detail   = { max = 200 }
record   = { max = 300 }

[lints]
missing-context = "deny"         # default: warn
```

The autonomy setup (`spec.json`, and `area.json` for an area) gets a `context` entry:

```json
"autonomy": {"default": {"options": "human_first"}, "ceiling": "autonomous",
             "context": {"default": "autonomous", "ceiling": "autonomous"}}
```

New diagnostics (codes given in the build):

| Name | Default | Reported when |
|---|---|---|
| `missing-context` | warn | an item has no `summary`; a decision lacks its question, two options, a gain or cost, or leaves an option neither chosen nor rejected; a question lacks its question or two options |
| `context-length` | warn | a level holds more words than its maximum, or fewer than its minimum |
| `context-ref-unknown` | error | a reference names no item |
| `quote-not-found` | error | a quote no longer appears in the report it names (line breaks and runs of spaces ignored) |
| `context-due` | warn | the item was rephrased, its anchored code changed, or a referenced item changed, since `as_of` |
| `code-record-missing` | error | a requirement names code that has no record |
| `code-record-orphan` | error | no requirement names a code record |

### How the items are written

The agent writes them for nikessel, `kept`, through spottor. Ids are given by spottor; the letters
below are placeholders. Modes:

- `options:human_first`: the idea and the ruling are nikessel's, given before any options were
  shown;
- `recommend:agent_first`: the agent proposed with a recommendation, and nikessel agreed or chose
  otherwise.

The items get a short context when they are written, since the levels don't exist yet. Their
levelled context is written right after Phase 1, before the AUTO pilot, so they serve as more
samples.

### MODEL

- **MODEL-Da "Every item carries its context"** (`options:human_first`). Ruling: every item holds
  a context of levels, references, reviews and `as_of`, kept outside its meaning; it replaces
  `rationale` and the decision's `context` list. Options:
  - `core`: in the core of every kind;
  - `decisions`: in decisions only;
  - `beside`: a markdown file next to each item.

  Chosen `core`.
- **MODEL-Db "A decision keeps its question and options apart from its answer"**
  (`options:human_first`). Options:
  - `apart`: the question and the options, then the choice and the rejected options by key;
  - `inline`: each summary inside `chosen` and `rejected`, as before.

  Chosen `apart`. A question uses the same option shape.
- **MODEL-Dc "Context is written in levels of detail"** (`recommend:agent_first`: the idea is
  nikessel's, the names and sizes the agent's). Ruling: a context has four levels, `summary`,
  `overview`, `detail` and `record`, each adding to the one before; the writer judges how deep an
  item goes. Options:
  - `levels`: four named levels, each adding to the last;
  - `single`: one background text, with a limit that grows with the rung;
  - `free`: one text with no limit; the reader skims.

  Chosen `levels`.
- **MODEL-Dd "The configuration bounds each level for each kind"** (`recommend:agent_first`).
  Ruling: the configuration takes a minimum and a maximum of words for each level and kind; the
  defaults are a maximum of 60, 200, 400 and 600 words added, half that for every kind but
  decisions and questions, and no minimum; references, quotes and code blocks don't count.
  Options:
  - `level-kind`: bounds per level and kind;
  - `level`: bounds per level, the same for every kind;
  - `rung`: one bound per rung of autonomy (the first proposal).

  Chosen `level-kind`.
- **MODEL-De "A shape sits at a level"** (`options:human_first`). Ruling: an option holds a list
  of shapes, each at the level its writer judges; in a context, a shape is a code block inside a
  level. Options:
  - `levelled`: each shape names its level;
  - `detail`: shapes show from `detail` only;
  - `single`: one shape per option, always shown.

  Chosen `levelled`.
- **MODEL-Df "A reference may quote a report"** (`options:human_first`). Ruling: a reference
  names an item with a pin, and may carry a sentence copied from a report, which `check` holds to
  the report's text. Options:
  - `quote`: copied text, checked against the report;
  - `section`: a selector into the report's markdown, such as a heading;
  - `id`: the id alone, as before.

  Chosen `quote`.
- **Requirements (MODEL):**
  - spottor SHALL hold, for each item, a context of levels, references and reviews.
  - spottor SHALL keep the revision of an item when only its context changes.
  - spottor SHALL keep the question and the options of a decision apart from its choice.
  - IF an item lacks a part of the context that its kind needs, THEN spottor SHALL report a
    diagnostic at the configured level.
  - IF a level of a context holds more words than its configured maximum, or fewer than its
    minimum, THEN spottor SHALL report a warning.
  - spottor SHALL leave references, quotes and code blocks out of the word count of a level.
  - IF a reference names an item that does not exist, THEN spottor SHALL report an error.
  - IF a quote no longer appears in the report it names, THEN spottor SHALL report an error.
  - spottor SHALL write the context of an item, and the options of a decision or a question, on
    command.
  - MODEL-R014 amended: IF an option of a decision is neither chosen nor rejected, THEN spottor
    SHALL report a diagnostic. (It folds into `missing-context`.)

### REVIEW

- **REVIEW-Da "A person's review is recorded in the context"** (`options:human_first`). Ruling:
  an item is taken without a human until a person reviews it; the review's person, date, outcome
  and note join its context. Options:
  - `entry`: a review entry; `on_behalf` stays, so confidence can later be compared with
    outcomes;
  - `clear`: remove `on_behalf`;
  - `status`: a new lifecycle state.

  Chosen `entry`.
- **REVIEW-Db "The agent records the reviews a person gives"** (`options:human_first`). Ruling:
  when a person gives feedback on an item, the agent records a review entry for that person; a
  later change by the agent is not reviewed until the person agrees to it. Options:
  - `agent`: the agent records the entry for the person it acts for;
  - `person`: only a command run by the person counts;
  - `viewer`: the viewer records it when the person opens the item (state in the viewer).

  Chosen `agent`.
- **REVIEW-Dc "When a human last saw an item"** (`recommend:agent_first`). Ruling: the latest of
  a write by a person, a write by an agent at a rung below `autonomous`, and a review entry by a
  person; with none, never, which counts as the longest time. Only recorded events count.
  Options:
  - `recorded`: recorded events only;
  - `opened`: the viewer also records each time a person opens an item;
  - `rung`: no date, only whether a human ever took part.

  Chosen `recorded`. A content write by an agent at `autonomous` after it keeps the date and marks
  the item as changed since a human last saw it (round 3, question 4).
- **REVIEW-Dd "A context is checked again when what it explains changes"**
  (`recommend:agent_first`; question 5 below). Ruling: `as_of` pins the item's revision and its
  anchored code, and each reference pins its target; a change to any of them makes the context
  due, a warning by default; a context write or `spottor context ID --reviewed` clears it.
  Options:
  - `pinned`: pins and a lint;
  - `guide`: the guide asks the agent to keep context current, with no check;
  - `age`: a context is due again after a fixed time.

  Chosen `pinned`.
- **Requirements (REVIEW):**
  - WHEN a review is recorded, spottor SHALL add the person, the date, the outcome and a note to
    the context of the item.
  - IF an agent records a review for a person it does not act for, THEN spottor SHALL refuse the
    write.
  - spottor SHALL show, for each item, the date a human last saw it, or that no human has.
  - spottor SHALL show whether an agent changed an item at `autonomous` after a human last saw it.
  - WHEN an item is rephrased, its anchored code changes, or an item its context references
    changes, spottor SHALL report its context as due.
  - WHEN a context is written or marked reviewed, spottor SHALL record the revisions and the code
    it now explains.

### AUTO and ANCHOR

- **AUTO-D009 amended** (`recommend:agent_first`: the agent suggested `link`, nikessel chose
  `code`). Ruling: the code mode is a property of the anchored code, held once for each piece of
  code. Options:
  - `requirement`: one mode per requirement, as before;
  - `link`: one mode on each anchor, with a check that keeps the copies for the same code equal;
  - `code`: one record per piece of code, which requirements name;
  - `commit`: a trailer on each commit, read through blame;
  - `notes`: line attribution in git notes.

  Chosen `code`. The sample in part 4.
- **AUTO-Da "Writing context has its own autonomy"** (`options:human_first`). Ruling: the
  autonomy setup holds a default and a ceiling for writes of context, apart from those of the
  kind; the default is `autonomous`. A write of context records its own act, `context`, so it
  doesn't count as a change to the item's content. Options:
  - `own`: an entry of its own in the setup;
  - `kind`: context follows the mode of the item's kind;
  - `fixed`: always `autonomous`, with no setting.

  Chosen `own`.
- **ANCHOR-Da "Code records are kept in one file, keyed by selector"**
  (`recommend:agent_first`). Options:
  - `file`: `code.json` at the spec root, keyed by selector;
  - `ids`: `CODE-NNN` files that requirements name by id.

  Chosen `file`.
- **Requirements (AUTO and ANCHOR):**
  - AUTO-R011 amended: spottor SHALL record the code mode of each anchored piece of code once,
    however many requirements anchor it.
  - WHEN an anchor names code that already has a record, spottor SHALL keep the mode of that
    record unless the write declares another. (The bug hit in ea89c8c becomes its test.)
  - IF the code mode of a piece of code is above the ceiling of a requirement that anchors it,
    THEN spottor SHALL refuse the write.
  - spottor SHALL count the anchored code of each mode in the statistics of modes.
  - spottor SHALL hold a write of context to the default and the ceiling that the setup gives for
    context.
  - spottor SHALL record a write of context with an act of its own.
  - IF a requirement names code that has no record, THEN spottor SHALL report an error.
  - IF no requirement names a code record, THEN spottor SHALL report an error.

### VIEW

- **VIEW-Da "What is shown first follows whether a human has seen the item"**
  (`options:human_first`). Ruling: a decision no human has seen shows its context, question and
  options first, with its choice, reasons and reviews folded behind them; any other decision
  shows its answer first. Options:
  - `follow`: blind first until a human has seen it;
  - `blind`: always blind first;
  - `answer`: always the answer first.

  Chosen `follow`.
- **VIEW-Db "spottor shows the depth it is asked for"** (`recommend:agent_first`). Ruling: the
  views print every level; `show` prints up to the level asked for (all by default) and the date
  a human last saw the item; choosing the depth from that date is left to the viewer and to the
  agent, through the guide. Options:
  - `asked`: full views, `show --level`, the depth chosen by the reader;
  - `dated`: spottor picks the depth from the date, in views and `show`; the views would then
    change with the date, against VIEW-D005 (the same input gives the same output);
  - `summary`: views and `show` print the summary only, the rest on request.

  Chosen `asked`.
- **Requirements (VIEW):**
  - WHILE no human has seen a decision, spottor SHALL show its choice, reasons and reviews after
    its context, question and options, folded.
  - WHEN `show` runs with `--blind`, spottor SHALL leave out the choice of a decision.
  - WHEN `show` runs with a level, spottor SHALL print the context and the shapes up to that
    level.
  - spottor SHALL print every level of the context of an item in its view.

### STORE, CLI and GUIDE

- **STORE-D004 amended "A run finds the spec around it"** (`options:human_first`). Ruling: a run
  uses the spec whose directory holds the place where it runs; else the specs at or below that
  place; else the one spec in the repository. The root stays the git root.
- **CLI-Da "Typed paths are read from where spottor runs"** (`options:human_first`). Options:
  - `here`: from the current directory, as Cargo does;
  - `root`: from the repository root, as before.

  Chosen `here`. `lint:` selectors stay at the root.
- **NEED-0xx "The documented defaults are the tool's defaults"** (`options:human_first`).
  Statement: a user finds the default of every option in one file, and it is the default the tool
  uses.
- **STORE-Da "An example configuration lists every option at its default"**
  (`options:human_first`). Options:
  - `example`: `spottor.example.toml` in the repository, held to the code by a test both ways;
  - `docs`: the defaults written in `docs/format.md` only, as now;
  - `printed`: a command prints the defaults from the code, so there is nothing to drift.

  Chosen `example`. This repo's own `spottor.toml` stays as it is: it sets values that differ from
  the defaults.
- **GUIDE-Da "A guide on writing context"** (`options:human_first`). Ruling: `spottor guide
  context` prints the principles, what each level holds by kind, how deep to show an item by when
  a human last saw it, recording a human's reviews, and keeping context current. Options:
  - `guide`: a guide of its own, which the method guide points to;
  - `kinds`: a part of each kind's guide;
  - `docs`: a document in the repository that spottor doesn't print.

  Chosen `guide`.
- **Requirements (STORE, CLI and GUIDE):**
  - WHEN spottor runs inside the directory of a spec, spottor SHALL use that spec.
  - WHEN no spec is at or below the directory where spottor runs, and the repository holds one
    spec, spottor SHALL use that spec.
  - spottor SHALL read a selector typed on the command line relative to the directory where it
    runs, and store it relative to the repository root.
  - spottor SHALL ship an example configuration that sets every option to the value it takes when
    unset. (Enforcer: a test that the example's values equal the code's defaults, and that it
    lists every option.)
  - spottor SHALL print a guide on writing context.

## 4. Samples

### AUTO-D009 in the new shape

The decision was taken without a human, then changed on review, so it also shows a review entry.
Before that review, the viewer would have shown everything blind; now nikessel has seen it, so
the answer shows first.

```json
{
  "title": "Code carries its mode for each piece of code",
  "context": {
    "summary": "Where spottor records the **mode** that a piece of code was written at: how much the agent decided, as a rung from `facts_only` to `autonomous`. The record feeds the later comparison of each rung against the rework it caused (NEED-003), so it must give each piece of code one honest answer, including code that several requirements anchor.",
    "overview": "A **mode** records how much the agent decided in a piece of work: `facts_only`, `options`, `recommend` or `autonomous`, or `unknown` with a reason. Every write to an item records one. This decision is about the *code*: where the mode it was written at is kept.\n\nAn **anchor** ties a requirement to the code that implements or enforces it, by a selector such as `src/cli/commands/check.rs::run` and a hash of that code. Spec ids may not appear in source files (ANCHOR-D007), so the record lives in the spec or in git.\n\nThree cases make it hard:\n- **Shared code:** 56 of the 543 anchored selectors are named by more than one requirement, and `check.rs::run` by seven. Each needs one answer.\n- **Mixed authorship:** the agent writes a function, and nikessel later rewrites part of it by hand.\n- **Linking existing code:** anchoring code that already exists to a further requirement says nothing about how that code was written.",
    "detail": "**What the record is for.** F45 asks whether letting the agent decide more paid off. In outline, the comparison reads:\n\n```text\nfor each piece of anchored code:\n    mode  = the mode it was written at\n    churn = lines changed since it was first built   (from git)\nreport churn per mode, against lines built per mode\n```\n\nIt is only as fine as the record. A mode held more than once for the same code can count it under two rungs; a mode per line can tell nikessel's edit from the agent's.\n\n**What git says.** A commit's author is whoever ran git. Claude Code adds a `Co-Authored-By` trailer, which says an agent took part, not at which rung. Git alone can't answer the question.\n\n**Comparable tools.** toulmin 0.6.0 held one `code_mode` on each requirement, set when it was built. git-ai, an outside tool, has the agent's harness write line ranges into git notes, saying which lines an agent wrote.\n\n**What else it touches.**\n- AUTO-R011 states that the mode is recorded.\n- The ceiling: a write whose mode is above the strictest ceiling that reaches it is refused (AUTO-R005, AUTO-R006). Shared code is reached by the ceilings of every requirement that anchors it.\n- `stats modes` totals items by mode (AUTO-R010); code needs the same totals, whichever option holds its mode.\n- `check --fix` rewrites a selector when its code moves, so whatever holds the mode must move with it.",
    "record": "Session 8, batch 1, question 4 asked how the code records its mode (draft SG-AUTO-02). The agent took the decision for nikessel on the night of 2026-11-25, with low confidence, so it was on the list of the least sure decisions.\n\nOn 2026-11-26 nikessel read its blind brief, RV-AUTO-D009, and found the spec too thin to review: a one-line context and one rejected option. That led to the design of context itself. The question was put again with the shared-code case spelled out, and two further options for holding the mode once per piece of code (`link` and `code`).",
    "refs": [
      {"item": "NEED-003", "revision": "8d1f0c2a77e4"},
      {"item": "AUTO-R011", "revision": "2b9e04d1c6a3"},
      {"item": "ANCHOR-D007", "revision": "e1a7735c09bf"},
      {"item": "AUTO-R006", "revision": "4c0d9e8f12aa"}
    ],
    "reviews": [
      {"date": "2026-11-26", "by": "nikessel", "outcome": "changed",
       "note": "Options shown with the agent's suggestion, `link`; nikessel chose `code`: two requirements can anchor the same code, so the mode is a property of the code itself, which the requirements link to. Not a commit trailer: reading it means walking history, and it grows with every requirement linked to the same code."}
    ],
    "as_of": {"revision": "570f81435470"}
  },
  "question": "Where does spottor record the mode that a piece of code was written at?",
  "options": {
    "requirement": {
      "summary": "One mode on each requirement, set when it is built.",
      "gain": "One field and one flag, and totals by rung come straight from the requirements.",
      "cost": "Code that several requirements anchor gets one mode from each, which can disagree; linking existing code to a requirement gives it a mode nobody wrote it at.",
      "shapes": [{"level": "summary", "lang": "json", "text": "\"code_mode\": \"autonomous\"   // a field of the requirement"}]
    },
    "link": {
      "summary": "One mode on each anchor, with a check that keeps the copies for the same code equal.",
      "gain": "Nothing new to find: the mode sits beside the hash it describes, and `anchor` updates every copy at once.",
      "cost": "The mode is stored once for each requirement that anchors the code, and every write to one copy must touch all the others.",
      "shapes": [{"level": "summary", "lang": "json", "text": "\"implementation\": [{\"selector\": \"src/x.rs::f\", \"hash\": \"…\", \"mode\": \"autonomous\"}]"}]
    },
    "code": {
      "summary": "One record per piece of code, holding its hash and mode, which requirements name.",
      "gain": "One answer per piece of code, however many requirements name it; linking existing code leaves it alone.",
      "cost": "A new file to keep in step with renames and removals; one mode per piece of code, so a hand edit inside a function shares its label.",
      "shapes": [
        {"level": "summary", "lang": "json", "text": "code.json: {\"src/x.rs::f\": {\"hash\": \"…\", \"mode\": \"autonomous\"}}"},
        {"level": "detail", "lang": "json", "text": "// a requirement names the record by its selector\n\"anchors\": {\"implementation\": [\"src/x.rs::f\"],\n            \"enforcer\": [{\"class\": \"test\", \"selector\": \"tests/x.rs::f_works\"}]}"}
      ]
    },
    "commit": {
      "summary": "A trailer on each commit, read through `git blame`.",
      "gain": "Line by line, so mixed authorship is exact, and churn per rung comes from history.",
      "cost": "Slow to read, since it walks history; rebases and squashes must keep the trailers; the record lives outside the spec.",
      "shapes": [{"level": "summary", "lang": "text", "text": "Spottor-Mode: recommend:human_first   (a commit trailer)"}]
    },
    "notes": {
      "summary": "Line attribution in git notes, written by the agent's harness, as git-ai does.",
      "gain": "Exact for mixed commits, with nothing for anyone to type.",
      "cost": "Needs a hook in every agent and an outside format; notes are not pushed by default; it says agent or human, not the rung.",
      "shapes": [{"level": "detail", "lang": "text", "text": "refs/notes/ai: commit → [{file, lines 12-40, agent session}]"}]
    }
  },
  "ruling": "The code mode is a property of the anchored code, held once for each piece of code.",
  "chosen": {"key": "code", "because": "Two requirements can anchor the same code, so only a record of the code itself gives one answer. It stays in the spec, where it can change over time and be read without walking history."},
  "rejected": {
    "requirement": "Shared code would carry as many modes as requirements, and linking existing code would overwrite how it was written.",
    "link": "It stores the same fact once per requirement and needs a check to keep the copies equal; the mode belongs to the code, not to the link.",
    "commit": "Reading it means walking history, and a trailer grows with each requirement linked to the same code.",
    "notes": "Outside the spec, not pushed by default, and it gives agent or human rather than a rung."
  }
}
```

The revisions above are placeholders. The other fields (`status`, `writes`, `lock_in`, `grounds`,
`on_behalf`) are as before and left out here.

### A requirement (AUTO-R011 as amended)

> **summary:** F45 compares each rung against the rework it later caused, so each piece of
> anchored code needs exactly one mode, however many requirements anchor it.
>
> **overview:** The mode sits on the code's record (AUTO-D009), so a requirement that links
> existing code doesn't change how that code is said to have been written. Checked by tests,
> since the mode is read from files at run time, where the compiler doesn't reach.
>
> **refs:** AUTO-D009, NEED-003

### A need (NEED-003)

> **summary:** nikessel wants to know later what the agent decided, in the spec and the code, and
> at what rung, to tell whether that paid off or caused rework.
>
> **overview:** It is why every write records a mode, and why code records one too (AUTO-D009).
> F45 builds the comparison on it.
>
> **record:** It came from session 1 (2026-11-23).
>
> **refs:** AUTO-D009

### A question from the review pass (RV-RULE-01, a ruling left open)

This becomes **AUTO-Qn "Where a write of unknown mode stands against a ceiling"**. Its levels are
cut from the brief's context and checked against the code. Its options are the brief's three, each
with a summary, a gain, a cost and shapes. There is no answer until nikessel gives one.

## 5. How the work is split

1. **Phase 0 items:** I write them myself (part 3), after you agree.
2. **Code, migration, viewer (Phases 1–4 and 6):** I write them myself, in sequence. They touch
   the same files, so splitting them gives conflicts. The Phase 0 items get their levelled
   context once Phase 1 lands.
3. **Context content (Phase 5), with Opus 5.5 subagents:**
   - **Pilot first.** One agent writes the AUTO area (14 decisions, the requirements, AUTO's
     questions from the review pass). You read it, in the viewer or as a file, and we adjust parts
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
     - the words per level, refs and quotes (by `spottor check` on a scratch copy);
     - the neutrality of the decision options and the blind levels (by script and by reading);
     - facts against the code (by sampling).

     Then I apply it through spottor's own commands, so every change is a recorded write (act
     `context`, `autonomous`, for nikessel, delegated).
4. **Questions from the review pass:** the 13 rulings, 7 format changes and 5 spec rewordings
   become Question items in their areas. They are written by the agent for that area.

## 6. To agree in round 3

1. Yes to the item list in part 3?
2. Yes to the AUTO-D009 sample in part 4: its depth, the four levels, the shapes at their levels,
   and the review entry?
3. **Question:** what are the default maximums for kinds other than decisions and questions?
   - A. Half for every other kind (30, 100, 200, 300). Cost: a need or non-goal that grew from a
     long discussion may hit the limit.
   - B. Half for requirements only; every other kind gets the decision's full numbers. Cost: the
     limit stops signalling an item that does too much.
   - C. Set per kind, from what part 2 expects each kind to hold. Cost: eight sets of numbers to
     tune before any content exists to tune them on.

   **Suggested:** A. The pilot will show where it pinches, and the numbers are configuration.
   **Why you:** it sets how much you'll be shown at each level.
4. **Question:** when the agent changes an item at `autonomous` after you last saw it, how does it
   count?
   - A. The date stays; the item is marked "changed since you last saw it", and the viewer shows
     it from `overview` at least. Cost: one more state for the viewer to show.
   - B. As never seen: blind first, everything shown. Cost: a small fix to an item you know well
     reopens it in full.
   - C. The date stays, with no mark. Cost: you may not notice the change.

   **Suggested:** A.
   **Why you:** it's about what you want to be shown.
5. You didn't comment on the re-review triggers in round 2, so they stand as proposed: the item
   rephrased, its anchored code changed, or a referenced item changed; a warning by default. Are
   they complete? And is it right that spottor's own output stays free of dates (views print every
   level; `show --level` prints what the agent asks for), with the 7, 30 and 90 day depths living
   in the viewer and the guide?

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

## Answers, round 3 (nikessel, 2026-11-26)

"Yes. That looks fine. I agree with everything." So:

1. The item list in part 3 is agreed.
2. The AUTO-D009 sample is agreed as the model for depth and shape.
3. Defaults for kinds other than decisions and questions: **A**, half (30, 100, 200, 300).
4. A change by the agent at `autonomous` after a human last saw an item: **A**, the date stays,
   the item is marked changed since, and the viewer shows it from `overview` at least. Part 3 now
   carries this in REVIEW-Dc and its requirements.
5. The re-review triggers stand, and spottor's own output stays free of dates; the 7, 30 and 90
   day depths live in the viewer and the guide.

Next: Phase 0, the items of part 3 written through spottor.

## Written (Phase 0, 2026-11-26, code/spottor bb3b351)

Written by the agent for nikessel through spottor. A change of chosen key can't be an amendment
(the tool's rule: a change of meaning is a new item), so "amended" items became superseding ones:

- **Decisions (active):** MODEL-D023 (context), D024 (apart), D025 (levels), D026 (bounds), D027
  (shapes), D028 (quotes); REVIEW-D019 (entry), D020 (the agent records), D021 (last seen), D022
  (due); AUTO-D015 (code mode on the code, supersedes AUTO-D009), AUTO-D016 (context autonomy);
  ANCHOR-D010 (code.json); VIEW-D007 (blind first), D008 (depth asked for); STORE-D010 (spec
  around the run, supersedes STORE-D004; STORE-R009 now cites it), STORE-D011 (example
  configuration); CLI-D019 (typed paths); GUIDE-D006 (guide on context).
- **Requirements (proposed until built):** MODEL-R017..R027 (R027 supersedes MODEL-R014 once
  built), REVIEW-R018..R023, AUTO-R020..R026 (R020 supersedes AUTO-R011 once built; R025 is the
  context ceiling, split from the default), ANCHOR-R016..R017, VIEW-R010..R013, STORE-R015..R017,
  CLI-R019, GUIDE-R006.
- **NEED-032** (the documented defaults are the tool's). Terms: context, pin, reference, quote,
  selector, code record ("level" stays a plain word: lint levels and risk levels use it), and 74
  plain words.
- Several statements were narrowed to one act each (L005); the detail moved to the rationale.

## Answers on the AUTO pilot (nikessel, 2026-11-26)

nikessel read the pilot (code/spottor f73a333) and answered the six questions:

1. **Depth:** keep it as it is.
2. **Who decided, in `because`:** remove it. Keep only what no field holds (AUTO-D015: "the agent
   put the link first"). Never repeat what is elsewhere in a better format, quotes from reports
   excepted. Principles 5 and 12 now say so.
3. **Options weighed but missing:** C, both. Every option weighed in the sources becomes an option
   with its own reason for rejection, and AUTO-D008 and AUTO-D014 are split, since each answered
   two questions. Part 2 now says so.
4. **Requirement overviews:** B, only what is particular to the requirement: no generic "checked by
   tests" paragraph, no bare "it rests on X". Part 2 now says so.
5. **Decision titles:** name what is decided, not the answer, since the title is shown blind.
   Principle 6 now says so.
6. **Words the ruling lint rejects:** B. `binding` became a term (the risk binding); `warn`,
   `batch` and `ruled` became plain words.

### Applied (code/spottor 1592b69)

- **Splits:** AUTO-D008 into AUTO-D017 (what carries a mode) and AUTO-D018 (who is recorded beside
  a mode); AUTO-D014 into AUTO-D019 (how the way to disagree is kept) and AUTO-D020 (how check-ins
  are kept). Citers relinked: AUTO-R001 to D017, AUTO-R002 and R003 to D018, AUTO-R018 and R019 to
  D020, GUIDE-R005 to D019. AUTO-D008 and D014 are retired ("split into ...").
- **Mode of the new decisions:** `autonomous`, delegated, for nikessel, keeping the originals'
  `on_behalf`, grades and review date. The rulings were the agent's choices for nikessel; only the
  split was nikessel's. The relinks, retirements and title amendments were written at
  `recommend:agent_first` for nikessel.
- **Added options:** AUTO-D001 (input, telemetry), D002 (limit, flag), D003 (per period, a ref,
  later), D006 (split), D007 (fewer), D012 (flat, by criticality), D013 (export, fuller), D016 (per
  kind).
- **Titles:** every AUTO decision has a neutral title (AUTO-D015: "Where the mode of code is
  recorded").
- **Requirements:** the generic paragraphs are gone; what stays is particular (AUTO-R007 also held
  by construction, R026's weak enforcer, why R014 rests on AUTO-D003).
- The guides on context, decisions, requirements and commands say the same; the term `binding`
  and a few plain words are added. `spottor check`: 0 errors, the warnings all from before.

Open: 151 of 167 requirement enforcers share one generic `why_not_stronger`; asked of nikessel
separately.

## Context of every area (2026-11-26, autonomous)

nikessel's go-ahead after the pilot: "You can start on the other areas. You can make decisions on
your own, and then I will review it afterwards." So every call below was made by the agent, for
nikessel, and is recorded so (`autonomous`, delegated). Nothing here waited for an answer.

### What was done

One agent per area (two each for MODEL and REVIEW, one for the spec-wide kinds) drafted the
context of every item from a frozen copy of the spec. The coordinating agent checked each draft
(words per level, option keys, blind words, the ruling lint), tried it on a scratch copy, applied
it through spottor, and committed per area on code/spottor:

| area | items | new decisions | new questions | commit |
|---|---|---|---|---|
| GUIDE | 12 | 2 (split of D002) | - | e7b6eab |
| spec-wide (needs, groups, reports, ...) | 46 | - | - | 35a06de |
| PARSE | 17 | 4 (splits of D006, D007) | Q001, Q002 | d0c397e |
| LANG | 22 | - | Q001-Q003 | 0d6a5d4 |
| STORE | 27 | - | Q001-Q006 | a490ca8 |
| ANCHOR | 27 | - | Q001-Q004 | 62b1ebc |
| VIEW | 21 | - | Q001 | a09ea89 |
| CLI | 38 | 2 (split of D007) | Q001-Q004 | 69984c6, 6dc6309 |
| MODEL | 55 | - | Q002-Q004 | 911116d |
| REVIEW | 46 | - | Q002-Q006 | 6dc6309 |

Before that: the shared reason for weaker enforcers (ANCHOR-D011, 4a732d7) and a correction of
the mode of 28 AUTO writes (22e5f7f). After REVIEW, `spottor check` reports 0 errors and 0
warnings: every item has its context.
The viewer drew each context reference as a link, and 1,153 of them hung the whole-spec graph;
it now counts them as mentions (dashed, behind the "mentions in prose" box).

The 28 new questions hold the findings of the review pass (RV-RULE, RV-FMT) and a few found while
writing. Each has its options, a **Suggested** and a **Why you**, and they are in the viewer's
attention list:

- ANCHOR-Q001 which files the scan for spec ids reads; Q002 when a listed enforcer class with no
  anchor is reported; Q003 how the reviewed content behind a drift diff is kept (its Suggested,
  `ref`, is the agent's own design); Q004 what ANCHOR-R001 promises an author can anchor.
- CLI-Q001 which commands send long output to a file; Q002 what a move does to an old id in other
  items' prose; Q003 the exit code when a command refuses or finds no spec; Q004 what a check
  against a base commit reads the base with.
- LANG-Q001 which kinds record the terms they use; Q002 which texts the language check reads; Q003
  how a term of another area made of several words is caught.
- MODEL-Q002 whether an area has a lifecycle; Q003 how spottor guards values no requirement names;
  Q004 where the link between a decision and the question it answers is held.
- PARSE-Q001 what a test enforcer is in a language read by a custom parser; Q002 the rustfmt
  rewrites the fixed form of Rust does not undo.
- REVIEW-Q002 whether a delegated decision's grade, or a need's grade, brings citing items back;
  Q003 and Q004 the reason and the reach of the weak-grounds check; Q005 what reports a wait on an
  item that does not exist; Q006 what spottor does when a report's markdown does not read.
- STORE-Q001 which directories the walk for specs skips; Q002 what else may sit in a spec
  directory; Q003 whether a retired item keeps a file; Q004 whether spottor keeps an index of
  content hashes; Q005 when the migration of a spec's format is built; Q006 how spottor treats
  configuration it does not know.
- VIEW-Q001 how an id written inside prose is shown in the views.

### Decisions the agent took, least sure first

1. **A shared reason for weaker enforcers** (ANCHOR-D011, R018-R020). 151 of 167 requirements
   gave the same `why_not_stronger`; they now name `@runtime-files`, held once in spec.json, as a
   wording-only change. guides/requirement.md now allows a shared reason for the common case,
   which softens its "in particular".
2. **PARSE-D009's options** (where a lint must be denied to count). The split of PARSE-D006 left
   this half with no options weighed in any source; `source` and `groups` are the agent's, with
   reasons of its own.
3. **ANCHOR-Q003 suggests `ref`**, one git ref to a commit holding every reviewed object: the
   agent's design, not from a batch. Its cost says so.
4. **The mode of 28 AUTO writes** (title amendments and relinks of the pilot) was corrected by hand
   from `recommend:agent_first` to `autonomous`, delegated: the agent chose them, nikessel only
   asked for the change.
5. **Splits of the agent's own decisions:** GUIDE-D002 into D007 (form) and D008 (where working
   rules are kept); PARSE-D006 into D008 and D009; PARSE-D007 into D010 (how long a parser lives)
   and D011 (whether a user must allow it, lock-in cheap); CLI-D007 into D020 (text and JSON) and
   D021 (long output, with a rejected `full`: print in full, as 0.6.0 did). Citers relinked, the
   old ones retired.
6. **CLI-Q004 sits in CLI**, not REVIEW: it is about `check --base` (CLI-R008, CLI-D011). The false
   `P004` at the base (no custom parser is trusted in the base copy) is left as the question's
   `as-is` option rather than fixed as a bug, since its fix (trust by the program's hash) is a
   design.
7. **Kept whole although they hold several rules:** LANG-D007 (length, modal and vague words: its
   two options answer them together), VIEW-D005 (four answers to one question: what a run's output
   may depend on), VIEW-D002 (carries the deferred views-as-activity question), CLI-D018, STORE-D006.
8. **Added options from other sources:** LANG-D008 `notice` (from RV-FMT-01 option C); every option
   weighed in a batch became an option with its reason, as the pilot ruled.
9. MODEL-Q001 and REVIEW-Q001 were reworded into questions with `amend --text`; MODEL-R004's
   context was marked current after that reword (it does not quote the question).

### For nikessel to decide

1. **Mode of the context-design decisions.** Phase 0 recorded some at `options:human_first`. Part 3
   defined it as "the idea and the ruling are nikessel's, given before any options were shown",
   and your round 3 yes covered those labels. But round 2 is headed "The agent proposed, nikessel
   agreed", and four of them came from it: MODEL-D024 (options apart from the answer), MODEL-D027
   (a shape sits at a level), REVIEW-D019 and REVIEW-D020 (the agent records your reviews).
   MODEL-D023 (`core` among three) and VIEW-D007 (blind first) are unclear. The rest fit
   (AUTO-D016, MODEL-D028, STORE-D010, STORE-D011, CLI-D019, GUIDE-D006: your ideas in round 1 or
   F19). The agent did not change them: spottor has no command to change a write's mode, so it is
   a hand edit of your own approvals.

   **Question:** should the four be recorded as `recommend:agent_first`?
   - A. Yes, the four; D023 and D007 stay. Cost: a hand edit of six writes' records.
   - B. Yes, the four and D023 and D007. Cost: as A, and two that may have been yours.
   - C. Leave all as they are. Cost: "last seen by a human" and F45 count four of the agent's
     proposals as your own ideas.

   **Suggested:** A. **Why you:** it is a record of what you did.

2. **Your decisions that answer two questions.** The rule was to split only the agent's own; these
   are yours, so they are listed, not split: ANCHOR-D001 (what an anchor selects; how anchors
   combine), ANCHOR-D002 (which hash; where the reviewed hash is kept), STORE-D003 (how a spec
   records its format; how it moves forward), PARSE-D001 (also chooses parsers by extension, with no
   options), MODEL-D011, D015, D020, D023, D026, REVIEW-D001 (its target options belong to D014),
   D003, D006, D019, D021, REVIEW-Q001 (three questions of batch 8), CLI-D001 (borderline).

   **Question:** should the agent split them?
   - A. Split all, each half keeping your ruling and mode; relink the citers. Cost: about 16 new
     decisions to read.
   - B. Split as you read them, one by one. Cost: they stay doubled until you do.
   - C. Leave them. Cost: one title and one ruling cover two choices, and a later change to one
     half brings back the citers of both.

   **Suggested:** A. **Why you:** these are your decisions.

3. **Rulings that claim more than the code holds.** In each, the ruling (yours or the agent's)
   says something no code does. Either the ruling narrows or the code grows:
   - GUIDE-D001: each guide section is anchored by its requirement; no section is.
   - CLI-D018: fixtures per diagnostic, insta and proptest; none is built.
   - MODEL-D016: decisions and questions can be spec-wide; the code makes them area-scoped.
   - MODEL-D010: the graph is held with petgraph; it is used for parent cycles only.
   - STORE-D006 and STORE-R012: an index; none exists (STORE-Q004).
   - ANCHOR-D002: hashing with gix, SHA-256, git filters; it is SHA-1 via `sha1`, without filters.
   - PARSE-D003: the guide recommends a formatter; no guide does.
   - REVIEW-D015: a setting that makes a due item an error after a time; none exists.
   - REVIEW-D004: a rise in grade is not a revision; in the code it is (a bug under the ruling).

   **Question:** which way, as a default?
   - A. Narrow each ruling to what is built, and keep the rest as a finding. Cost: some of your
     choices recorded as less than you chose.
   - B. Build what each ruling says. Cost: real work (gix, proptest, an index, a setting).
   - C. Per item; the agent fixes REVIEW-D004 (a bug) and asks the rest one by one.

   **Suggested:** C. **Why you:** each one either drops a choice of yours or adds work.

### Findings, by area

These were not acted on. Each is in the area's draft notes in more detail.

- **Spec-wide:** NEED-024 and NEED-026 were planned as deferred but are active; VIEW-R009 (10,000
  files) does not hold NEED-026's "very large repository"; GROUP-002 is served by no need; EV-005
  is linked from nothing; the reasons `one-user` and `actor-unknown` are unused.
- **GUIDE:** GUIDE-D004 has no requirement; guides/need.md says not to write "The tool SHALL", yet
  every need says "spottor SHALL" and L012 asks for it.
- **PARSE:** PARSE-R004 claims a formatter run is never drift, but five default rustfmt rewrites
  still drift (PARSE-Q002); protocol v1 has no `lints` request, so a custom-parser language has no
  lint enforcers; "lint level" names spottor's diagnostics, but D002 uses it for Rust's.
- **LANG:** "both sides qualified" (F38) and "spec words by default" (batch 9) are built nowhere;
  LANG-R013's "prose text" is wider in the code.
- **STORE:** `.config/spottor.toml` is not read below the root (F19 allows it anywhere); `[compare]`
  is accepted and read by nothing; an older format is read with no warning (STORE-Q005); content
  that does not read is an error with no requirement.
- **ANCHOR:** renames have no decision; ANCHOR-R005 (where a section ends) differs from the code; a
  requirement with only an enforcer anchor is neither warned nor built; anchor re-reviews of
  2026-11-26 were recorded `options:human_first`, so they count as your sightings.
- **VIEW:** VIEW-R004 is not met for ids inside prose (VIEW-Q001: 127 ids in context prose, 13
  retired); the 10,000-file test runs near its 1 s limit in debug.
- **CLI:** CLI-R004's limit holds for `check` and `lint-text` only (CLI-Q001); a wait on an old id
  never fires and `review`/`defer` echo the id as typed (bugs against CLI-R011); `check --due` needs
  a requirement wording; `link --help` speaks of anchors it does not handle.
- **MODEL:** no requirement cites MODEL-D027; MODEL-R022 leaves the rest of a level uncounted after
  an unclosed fence; several requirement wordings are narrower or wider than the code (R007, R012,
  R015, R018, R026).
- **REVIEW:** unfired named events show nowhere (`unfired()` is never called); no diagnostic
  carries the act decide or refine, so deferring them holds nothing back; requirement wordings
  narrower than the code (R015, R017, R018, R021, R022, R023); a delegated decision without
  `on_behalf` in a hand-edited spec is reported by nothing.
- **Unsourced `because` texts**, kept but not traced: CLI-D006 `lists`, D009 `reword`/`revise`,
  part of D013; REVIEW-D012 `two` ("authors mixed the two up"), REVIEW-D009 `named`.
- **Words agents wrote around** (worth adding to the vocabulary): README, draft, doc, trust, budget,
  probability, container, leaf, mistake, fill, traced, re-pin, focused, inform.

## Answers on the area context (nikessel, 2026-11-27)

nikessel answered batch 1 of the queue (the three questions above, and the queue README's first)
by dictation. In the queue's order:

1. **Who settles the 29 low-stakes open questions** (queue README): A, the agent takes each
   Suggested, but only after batches 2 to 5 are answered, and only while each is low risk. "My
   answers for the more fundamental questions should impact what the suggestions are for the low
   stakes questions": the agent re-derives each Suggested from those answers and from answer 2
   below, then records it on nikessel's behalf (medium confidence, review 2027-01-25). One that is
   not low risk stays nikessel's. STORE-Q004 (the index) is settled now by answer 2: `index`.
2. **Rulings that claim more than the code holds** (question 3 above): B, "build what each ruling
   says unless you think that the ruling is incorrect"; the value judgment is the agent's. A
   requirement is always built in full; when it is not, it is flagged as partly built, in a place
   the agent chooses. The agent's judgments:
   - GUIDE-D001, PARSE-D003, CLI-D018, MODEL-D010, STORE-D006 and STORE-R012, ANCHOR-D002 and
     REVIEW-D015: build them. CLI-D018 is built as a fixture per diagnostic code and a test that
     every code has one; insta and proptest are not part of the ruling. ANCHOR-D002 is built
     without gix (VIEW-D006, which allows it, is in batch 5): the repository's own object format
     and git's filters.
   - REVIEW-D004: the code is wrong, not the ruling. A rise in grade is no longer a new revision.
   - MODEL-D016 (spec-wide decisions and questions): waits for batch 3, where MODEL-Q001, STORE-D005
     and MODEL-Q002 ask about the same mechanism.
   - The partly-built mark: `anchors.unbuilt` on a requirement says what of the statement the code
     does not do yet (`spottor anchor ID --unbuilt TEXT`, cleared with `--built`). A new warning,
     `requirement-partly-built`, holds it up until it is finished or deferred (act `build`); the
     built share counts it apart. Recorded as an ANCHOR decision the agent took for nikessel.
3. **Your decisions that answer two questions** (question 2 above): A, split them all. Each half
   keeps nikessel's ruling and the original's mode; the splits and relinks are written at
   `recommend:agent_first`, as for the AUTO pilot.
4. **Mode of the context-design decisions** (question 1 above): B, "if those two were not mine,
   look through the transcripts". They were: the session of 2026-11-26 08:30 has "it should show
   the blind brief first ... so we always start by showing without answers" (VIEW-D007), and 08:50
   has "you might wanna make context a general concept that could be reused" (MODEL-D023), both
   before any options. So MODEL-D023 and VIEW-D007 stay `options:human_first`; MODEL-D024, D027,
   REVIEW-D019 and D020 are now `recommend:agent_first` (code/spottor 86bff8a, a hand edit). The
   requirements under the four (MODEL-R019, R026, R027, REVIEW-R018, R019) were created
   `agent_first` already; their status writes still say `options:human_first`, left as they are.
