# Context

## What it is

Every item holds a context: what it is, why it exists, what was weighed and what it touches,
written for a developer who was not there, or was there and forgot. It is the explanation you would
give a colleague reviewing your work. A context is no part of what the item means, so writing it
changes no revision and brings nothing back for review. Write it with `spottor context ID`, and the
question and options of a decision or a question with `spottor options ID`.

## Principles

1. **Write for a developer who wasn't there, or was there and forgot.** The reader is a capable
   developer who has not seen this work, or saw it a month ago and no longer remembers it. Tell
   them what they need to judge the item.
2. **Always write in full.** Every item gets its whole context, whoever took part in it. A
   decision taken with the owner is explained as fully as one taken without, so that months later
   a reader can see why it was decided and, if it was wrong, how it went wrong. How much an item
   needs is your judgment: a small item may stop after its summary.
3. **Write in levels of detail.** A context has four levels. Each adds to the one before and reads
   on from it, so a reader can stop after any of them:
   - `summary`: what it is and why it exists, in two or three sentences;
   - `overview`: the terms, the problem, and what it touches;
   - `detail`: scenarios, hard cases, trade-offs, shapes, what comparable tools do;
   - `record`: where it came from and when: sessions, findings, what was said.

   Each level has a maximum number of words, set per kind in `[context]` of the configuration
   (`M016 context-length`). A level that needs more is a sign that the item does too much and
   should be split. Code blocks don't count toward it.
4. **How much is shown depends on the reader, not on how it was written.** The longer since a
   owner last saw an item, the more of its context to show; never counts as the longest time. Show
   `summary` within 7 days, `overview` within 30, `detail` within 90, and everything after that or
   if never. `spottor show ID --level LEVEL` prints the depth you ask for; the views print every
   level.
5. **Reference, don't repeat.** Never repeat what the spec already holds in a better form: the
   item's own fields (title, statement, ruling, enforcers and why a stronger one wasn't possible,
   `on_behalf`, the writes with their dates, modes and authors, the links), another item, a report
   or a finding. Point to it instead: give its id (`--ref ID`) and say in one sentence what it
   shows. The one exception is a quote: when one sentence of a report is what matters, quote it
   (`--quote ID=TEXT`); `check` makes sure the report still says it (`M018 quote-not-found`).
6. **For a decision, the context and the options are the blind part.** The levels, the question
   and the options are shown before the answer while no owner has seen the decision, and
   `spottor show ID --blind` leaves the answer out. They must not reveal or hint at the choice:
   - argue every option at its best, at a similar length, with its real gain and its real cost;
   - no "currently", "today" or "the code does";
   - the `record` tells the history up to the question. How it was answered, and who suggested
     what, goes into the reason of the choice, the reasons of the rejected options and the review
     entries, which sit behind the answer;
   - the title is shown with the blind part, so a decision's title names what is decided, not the
     answer: "Where the mode of code is recorded", not "A record per piece of code holds its
     mode". The ruling states the answer.

   Other kinds have no hidden answer, so their context may explain directly.
7. **Show the shape.** Where an option or an item changes data, a file, a command or code, show
   it: real or pseudo code, JSON, TOML, a command line; anything a markdown code block can hold. In
   a context, a shape is a code block in the level where it helps. An option holds a list of
   shapes, each at the level you judge: a one-line shape can sit at `summary`, an elaborate one at
   `detail`. Abstract prose about data structures is not enough.
8. **Keep it current.** A context explains an item at a given revision, its anchored code and the
   items it refers to. When any of them changes, the context is due for another look
   (`R005 context-due`). Revise it, and remove what no longer applies: git keeps the old text, so
   the context doesn't grow without bound. A context write, or `spottor context ID --reviewed` when
   nothing needed changing, makes it current again.
9. **Record the reviews the owner gives.** When the person you act for gives feedback on an item, in
   a viewer or in a conversation, record it for them:
   `spottor review ID --outcome agreed|changed --note "what was said"`. If you then change the
   item, the new version is not reviewed until that person agrees to the change; then record that
   too. You may record a review only for the person you act for.
10. **Define terms on first use.** Define spottor's own words (mode, rung, ceiling, anchor,
    enforcer, pin, revision) in a clause the first time a context uses them, or point to the
    dictionary term.
11. **Plain English and the house style.** Short sentences, active voice, lists where they help.
    No undefined jargon, no marketing words, no emoji. Inline code for commands, files and fields.
    Describe other tools and their documents in your own words; don't copy their text.
12. **Honest about the record.** Who decided, when, at which mode and how sure the agent was are
    in the writes and `on_behalf`; don't restate them. Say what those fields cannot hold, where it
    matters: who suggested which option, what the owner said. Say what is unverified ("not run",
    "from memory") rather than implying it was checked.

## What each level holds, by kind

Every item needs a `summary` (`M015 missing-context`). How far past it an item goes is your
judgment, within the maximum per level.

- **Decision:**
  - `summary`: the question in plain words and why it matters;
  - `overview`: the terms, the problem, and what it touches (needs, findings, other decisions);
  - `detail`: one concrete scenario at least, the hard cases, what comparable tools do, shapes;
  - `record`: where the question came from (session, batch, finding, draft), and what the owner
    said before that bears on it, quoted briefly with where they said it.

  Besides the levels, the question, and 2 to 5 options, each with a summary, a gain, a cost and
  shapes where they apply. Every option that was weighed (in a session, a draft, a report) is an
  option of the decision, so the options are the record of what was weighed. A decision that
  needs more than five, or whose options answer only part of its question, asks two questions:
  split it. The choice says why; each rejected option gets a reason of one or two sentences,
  specific to that option.
- **Question:** like a decision, with no answer yet. The options must be complete enough for the
  owner to pick one.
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

  A report's own markdown holds the content; the context only places it.
