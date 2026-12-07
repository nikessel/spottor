# The queue: what to ask nikessel, in what order

After the spec was written autonomously (2026-11-26), about 330 things waited for nikessel across
five lists in the spec viewer: 109 blind briefs, 35 open questions, 3 questions in a report, 73
decisions taken for nikessel and 100 suggestions. Many were the same thing twice. That was too much
(nikessel, 2026-11-27). `queue.json` replaces those lists with one ranked queue, asked in batches.
The viewer shows the next batch on its home page, and the old lists under "Everything else".

## How batches are asked

These rules come from the earlier sessions (docs/drafts/options/, and the session transcripts):

- **Four to six questions to think about in a batch.** The first batch of session 1 had 14 and took
  26 minutes to answer. Quick batches (one line each, "agree" or "object") may hold about ten.
- **Numbered, and answerable in one dictation.** nikessel answers by speech-to-text as they read, so
  every batch also has a single box for answering all of it at once ("1. B, 2. agree, ...").
  Transcription slips are corrected silently.
- **One theme per batch.** Switching between unrelated areas costs nikessel the most (F44).
- **Blind first for decisions.** A decision is shown with its context, question and options; the
  choice is shown after nikessel picks. A question shows its Suggested, as decide items do.
- **Defer is an answer.** "Not now, until <date or event>" is recorded like any other answer.
- **nikessel sets the size.** The right size changes with the day; a remark on a batch changes the
  next ones.

## How the order is chosen

What nikessel asked for on 2026-11-25: the higher the risk, the lower the agent's confidence that
nikessel agrees, and the harder to undo, the sooner it is asked; the rest is automated. Here, an
entry ranks by what an answer is worth per minute of nikessel's time:

- **How much it settles.** A rule that settles many items at once (a policy) comes before any
  single item. Batch 1 is all policies.
- **What a wrong answer costs.** Lock-in (`one_way` > `costly` > `cheap`), and how central the
  subject is: the record of modes and the file format come before command names, because a second
  project will depend on them soon.
- **How likely nikessel disagrees.** Low confidence before medium. Decisions with high or very high
  confidence (32) are not asked; they stay under "Everything else".
- **The minutes it takes.** A batch to think about costs about two minutes an entry; a quick one
  about thirty seconds.

What is left out: REVIEW-Q001 (deferred to 2027-01-25), the 32 high-confidence decisions, the 100
suggestions (the spec now holds what they became). The blind briefs are the same questions and
decisions; the queue shows a decision blind itself.

## Answers

Every pick, "agree", "object", "skip", note and dictation is saved by the viewer as a comment of
kind `answer` or `batch` in `/root/spottor-build/comments/comments.jsonl`
(`curl -s localhost:8180/api/comments`). For an answer, `target` is the item id, or
`<doc>#<heading anchor>/<n>` for a numbered question in a document; `batch` is the batch id.

The agent applies a batch's answers in the spec, then sets `"applied": "<date>"` on the batch in
`queue.json` and may reply in place (POST a comment with `author: "agent"`). It re-ranks the batches
still to come when an answer changes them. A batch with `"settled_by": "agent"` is the agent's to settle once the
batches in its `after` are applied; the viewer shows it as the agent's and does not count it as
waiting for nikessel.
An entry answered in the conversation instead of the viewer carries `"answered": {"date", "text"}`;
the viewer shows it as answered, with that text, and reveals what the agent chose or suggests.

## For nikessel to decide

1. **Who settles the 29 low-stakes open questions.** Batches 6 to 9 hold 29 of the 35 open
   questions in the spec. Each is a gap between a ruling and the code (the code does less, or
   other, than the ruling says), with a Suggested and a cheap fix if it turns out wrong. They were
   left to you because each touches one of your rulings. The other six are in batches 2 to 5.

   **Question:** how should these 29 be settled?
   - A. **The agent takes each Suggested for you.** Each is recorded as decided on your behalf, at
     medium confidence, with a review on 2027-01-25, and joins "Decided for you". Batches 6 to 9
     drop out. Cost: 29 changes to your rulings that you never read.
   - B. **You skim them.** Each shows on one line with its Suggested; you agree or object. Cost:
     about 20 minutes.
   - C. **Each as a full question,** like batches 2 to 5. Cost: about 70 minutes.

   **Suggested:** B. You still see every change to your rulings, at less than a third of the time of
   C. **Why you:** it decides how far the agent may change your rulings without you seeing them.

   **Answer (nikessel, 2026-11-27):** A, after batches 2 to 5. The agent re-derives each Suggested
   from those answers, settles the low-risk ones for nikessel, and asks again about any that is not
   low risk. Batches 6 to 9 are marked the agent's (`"settled_by": "agent"`) and moved to the end.

## Batch 2: what a write records about who decided

nikessel answered in chat on 2026-11-30, after reading the agent's choice or Suggested on each; the
spec records each ruling at `recommend:agent_first` for nikessel. Applied in code/spottor 9464dd0;
AUTO-D007's shape, answered on 2026-12-02, in code/spottor 178b8da. The batch is applied.

1. **AUTO-D007, which rungs a mode is made of.**
   **Answer (nikessel, 2026-11-30):** not a grid of axes: an enum in which only the possible states
   can be written, with nothing stored twice (a review stays the record of "seen after"). It should
   also record whether the human asked for more detail or discussion, and whether they saw the
   recommendation before answering and then took it or chose otherwise. The purpose is
   accountability: tracing an issue back to the decision, who made it, and how it went through.
   The agent puts the enum's shape to nikessel as one decide item before building it: answered
   A on 2026-12-02 (below), built as AUTO-D023, which supersedes AUTO-D007.
   **Ruling on the viewer:** nikessel cannot reveal a recommendation in the viewer on their own;
   asking to see recommendations first is a change of policy, made in the conversation so the
   agent records it.
2. **AUTO-D017, what carries a mode.** **Answer:** each write, agreed. Reviewed for nikessel.
3. **AUTO-D018, who is recorded beside a mode.** **Answer:** the agent's acting-for stays, agreed.
   Reviewed for nikessel.
4. **AUTO-Q001, where a write of unknown mode stands against a ceiling.** **Answer:** a warning by
   default, and a configuration option that makes it an error. Built as A004
   `unknown-mode-under-ceiling`; AUTO-D022 answers it with the new option `setting`, AUTO-R027.
5. **AUTO-D013, whether spottor compares modes by their later cost.** **Answer:** no: spottor
   does not analyse its own history for now; easy to add later. AUTO-D021 (`none`) supersedes it;
   `stats modes` is gone, and AUTO-R010 and AUTO-R023 retire.

### For nikessel to decide: the shape of a mode (AUTO-D007)

Put to nikessel in chat on 2026-11-30 and shown in batch 2 as its sixth entry. Nothing is built
until it is answered.

1. **The shape of a mode.** nikessel's ruling on AUTO-D007 asked for an enum in which only the
   possible states can be written, with nothing stored twice. Working it through showed three
   things. What the human saw before answering is already in the order: `agent_first` means they
   saw the agent's view first. The outcome depends on what they were shown: "took the pick" exists
   only where there was a pick, and "kept my own answer" only if they answered first, so each kind
   of question gets its own outcomes. And delegation on the author (AUTO-D018) is itself a grid
   with values stored twice: `facts_only` with a delegated author can be written today but cannot
   happen, and `autonomous` with `kept` contradicts itself.

   The values a write could record (the arrows read "then"):

   ```
   autonomous                             setup let the agent choose; you had not seen it
   delegated                              you saw it → told the agent "you decide"
   facts_only                             your idea; the agent gave facts only
   options:agent_first:picked|own         saw options, no pick → chose one | answered your own way
   options:human_first:kept|switched      answered first → saw options → kept yours | took one
   recommend:agent_first:took|other|own   saw the agent's pick first → took it | another option | your own
   recommend:human_first:kept|took|other  answered first → saw the pick → kept yours | took it | another
   +discussed                             on any value you saw: you asked for more or argued first
   unknown:WHY
   before:OLD                             old records only (the old ladder value kept); no new write
   ```

   The ceiling still compares the prefix: facts_only < options < recommend < autonomous, with
   delegated counted as autonomous. A "seen after" stays a review.

   **Question:** which shape should a write's mode take?
   - A. **The enum above, with delegation folded in.** The author keeps `acting_for` and loses its
     `delegation` field, which amends AUTO-D018. Cost: 22 values plus unknown and before, so a
     count spreads thin unless rolled up by prefix; a setup default can only be `autonomous`,
     because any write you answered has to name its outcome; every write record migrates to
     `before:OLD`.
   - B. **The same enum, with delegation left on the author** (AUTO-D018 as it is), and a check
     that refuses the impossible pairs. Cost: one fact sits in two places, and the type no longer
     guarantees the constraint.
   - C. **The ladder plus an outcome field** (human, agent or unknown), the agent's proposal from
     earlier on 2026-11-30. Cost: a grid with impossible pairs, such as `facts_only` with outcome
     agent; no record of discussion; "took the pick" cannot be told from "took another option".

   **Suggested:** A. Only A makes the impossible states impossible to write, which is what the
   ruling asked for, and it also removes the contradiction in AUTO-D018.

   **Why you:** every write carries this value, the migration is costly, and A changes AUTO-D018,
   which you confirmed on 2026-11-30.

   Once built, batch 2 is recorded as: AUTO-D017 and AUTO-D018 `recommend:agent_first:took`;
   AUTO-Q001 `recommend:agent_first:own`; AUTO-D013 `recommend:agent_first:other` (the item had
   `report`, nikessel chose `none`); this item at the same prefix.

   **Answer (nikessel, 2026-12-02, in chat):** A. Built in code/spottor 178b8da as AUTO-D023, which
   supersedes AUTO-D007 and amends AUTO-D018's ruling (the author loses `delegation`; `--delegated`
   is gone and `--mode delegated` needs SPOTTOR_AGENT). New rulings: AUTO-R028 (a write names only a
   possible mode), AUTO-R029 (a setup default can only be `autonomous`), AUTO-R030 (no new write
   names `before:OLD`). AUTO-D023 itself is recorded at `recommend:agent_first:took+discussed`.
   Every older write migrated to `before:OLD` (`+delegated` where the agent's author was delegated),
   and batch 2's writes of 2026-11-30 got their outcomes as listed above.

   Found while building it, for nikessel:
   - The count was 25 values (13, and 12 of them again with `+discussed`), not 22.
   - The outcomes also went on the writes that followed from batch 2's answers: `own` on AUTO-D022
     and the link to AUTO-R005 (from AUTO-Q001); `other` on AUTO-D021, AUTO-R010, AUTO-R023 and the
     unlink of AUTO-R017 (from AUTO-D013). The item named only D017, D018, Q001 and D013.
   - An agent's decision at the autonomous rung must now name whom it acts for (`--on-behalf-*`),
     whether `autonomous` or `delegated`; before, only `--delegated` needed it.
   - The agent's own wording writes are recorded at `autonomous`, not `delegated`, since nikessel
     did not see them. Old agent writes stay `before:autonomous+delegated`.
   - `--default-mode` now has one legal value; the setting could be dropped later.
   - Code comments may not name spec ids (check C007 `spec-id-in-content`), so the code says "old
     record" where it would name AUTO-D023.
   - **Answered (nikessel, 2026-12-02, in chat):** a person who writes without `--mode` records
     `autonomous`, the only default, which says the setup let the agent choose. nikessel's answer,
     their own rather than either fix the agent listed: the documentation says spottor is meant to
     be run through an agent, that a write by hand can leave a wrong record (with examples), and
     that a person who writes by hand names the mode with `--mode`. Built in code/spottor a1b61cf:
     the method guide's section "Who runs spottor", the readme's "Run it through an agent",
     GUIDE-D009 (`options:agent_first:own`) and GUIDE-R010.

## Batch 3: the shape of a spec

nikessel answered in chat on 2026-12-02 (the recording of a fuller answer in the viewer was lost).
The decisions were shown blind and the two questions with their Suggested. Entry 4 is still open:
nikessel asked for research and the agent's recommendation, put below as a decide item.

1. **STORE-D005, where each item's file sits.** **Answer:** by kind, "definitely": the agent's
   choice, picked blind (`options:agent_first:picked`).
2. **MODEL-Q001, requirements of the whole spec.** **Answer:** area only, the Suggested
   (`recommend:agent_first:took`). nikessel expects some duplication between areas, small in
   practice, and asked for objections: the agent has none. A requirement about the whole tool,
   such as its speed, sits in the area whose behaviour it bounds, and other areas cite it. It
   confirms MODEL-D016's ruling that requirements always belong to an area.
3. **MODEL-Q002, whether an area has a lifecycle.** **Answer:** a container only, the Suggested
   (`recommend:agent_first:took`). MODEL-D001 is reworded so that an area is not a kind of item.
4. **LANG-D005, the shape of a need.** **Answer:** not decided: nikessel sees pros and cons in
   every option and likes none clearly, and asked for online research, the pros and cons, and the
   agent's recommendation. Put below.
5. **LANG-D004, which subjects a requirement may name.** **Answer:** nikessel's own
   (`options:agent_first:own`), between `declared` and `per-area`: `spec.json` at the root, which
   is required, declares the spec's subjects; each area may declare its own too; a requirement
   names a subject of its own area or of the root. The agent reads "a spec JSON per area" as the
   area's existing `area.json`, and builds no check that the subject fits the requirement's level
   (INCOSE's rule R3 in `per-area`), since the answer did not ask for it.

Entries 1, 2, 3 and 5 are built in code/spottor 6002d0c (spec) and 28195a5 (code), on
2026-12-02. STORE-D005 is reviewed for nikessel. MODEL-D039 answers MODEL-Q001 and MODEL-D040
answers MODEL-Q002, and both questions retire as answered. MODEL-D001's ruling now lists eleven
kinds and says an area is not one. LANG-D010 supersedes LANG-D004 and adds nikessel's option
`spec-and-area`. LANG-R004 is reworded so that a subject must be declared for the whole spec or
for the requirement's own area. LANG-R014 is new: an area's `subjects` in `area.json` hold only for
its own requirements.

Found while building it, for nikessel:
- A dictionary term of kind system still declares a subject, so there are two ways to declare one.
  It was kept, so as not to remove behaviour unasked.
- No check warns when the same subject is declared both for the root and for an area.
- No command adds subjects; `spec.json` and `area.json` are edited by hand, as `spec.json` was
  before.
- MODEL-D001 still counts "finding" as a kind, though a finding has no state either, the same gap
  that MODEL-Q002 closed for areas.
- LANG-D005 got two context writes at `autonomous` that replace its reference to LANG-D004 with
  LANG-D010. The second changed nothing but is still on the record.

### For nikessel to decide: the shape of a need (LANG-D005)

Put to nikessel in chat on 2026-12-02, after batch 3's entry 4.

A need's sentence today has a requirement's shape: `spottor SHALL let <a user> <act>`. The four
options in LANG-D005 were: keep that; the user as subject in the present tense (`An author sees
...`); a user story (`As an author, I want ..., so that ...`); or one free sentence.

What the research adds. INCOSE's Guide to Writing Requirements (v4, 2023) and its Needs and
Requirements Manual give needs a pattern of their own: `The <stakeholders> need the <entity> to
<response>`. A need never says `shall`, so it cannot be taken for a requirement, and it is written
from the stakeholder's side without saying how the need is met (SEBoK, "Stakeholder Needs
Definition"). The guide's rules apply to both, some only recommended for needs and compulsory for
requirements. Hull, Jackson and Dick's `<stakeholder> shall be able to <capability>` is the older
form, but it keeps `shall`. Job stories (`When ..., I want to ..., so I can ...`) and Ulwick's
outcome statements (`Minimize the time it takes to ...`) serve product discovery: the first is
longer than a user story and as much a wish, and the second only fits a need about time or
likelihood (NEED-002, the human sets how far the agent goes, has neither).

Sources: [SEBoK, Stakeholder Needs Definition](https://sebokwiki.org/wiki/Stakeholder_Needs_Definition);
[INCOSE GtWR v3.1](https://moodle.insa-toulouse.fr/pluginfile.php/121422/mod_folder/content/0/INCOSE_RWG_Guide_to_Writing_Requirements_V3.1_041822.pdf)
(the need pattern); [INCOSE webinar on GtWR v4](https://www.incose.org/wp-content/uploads/2026/01/webinar_168_wheatcraft_guide_to_writing_requirements_version_4.pdf)
(rules per need or requirement); [job stories](https://www.scrumexpert.com/knowledge/using-job-stories-instead-of-user-stories/);
[Ulwick's outcome statements](https://strategyn.com/jobs-to-be-done-template/).

1. **The shape of a need's statement.**

   **Question:** in what shape is a need's statement written?
   - A. **Keep the requirement's shape** (LANG-D005 as the agent decided it). `spottor SHALL let an
     author see how much of each item the agent wrote, to judge and compare the parts later.`
     Cost: a need reads as a requirement, so F15's line between why and how rests on the reader;
     "spottor SHALL report drift" stays writable.
   - B. **The user as subject, present tense.** `An author sees how much of each item the agent
     wrote, to judge and compare the parts later.` Cost: it reads as a fact rather than a need, and
     strains where the user does not act: `An author never sees a check pass on a spec file that
     spottor read wrong or only in part.`
   - C. **A user story.** Cost: about a third longer, so the 25-word limit binds; first person; "I
     want" is a wish, harder to judge as met.
   - D. **One free sentence.** Cost: nothing checks that a need names a user or stays about why,
     so mechanism creeps back in (F15).
   - E. **The stakeholder needs the product to (INCOSE).** `An author needs spottor to show how
     much of each item the agent wrote, to judge and compare the parts later.` `An author needs
     spottor never to pass a check on a spec file that it read wrong or only in part.` The
     stakeholder is the subject and is checked against the declared user groups, as entry 5 checks
     a requirement's subject; the product is named; there is no `SHALL`. Cost: one more sentence
     pattern to parse and teach; all 32 needs are reworded with their meaning kept, and the 171
     requirements under them come back for a short review; with one main group, most needs start
     "An author needs spottor to", which repeats as "As a user" does in stories; the users named
     today ("a reader", "a builder", "the human") become a declared group or are reworded.

   **Suggested:** E. It keeps what each other option gets right: the user's side from B and C,
   checks from A, and a short sentence, and it avoids their faults. The need names who needs it, so
   it reads well where the user does not act (NEED-020), and with no `SHALL` it can never be read
   as a requirement, which is the line F15 drew. It is also the form the standard uses, which a
   reader from systems engineering already knows.

   **Why you:** every spec writes needs first, a change later rewords all of them and reviews every
   requirement, and the answer decides how F15, your ruling, is kept.

   **Answer (nikessel, 2026-12-02, in chat):** E, the stakeholder needs the product to
   (`recommend:agent_first:took+discussed`). Built after batch 3's other answers, since both
   change the language checks: code/spottor 91720fd. LANG-D011 supersedes LANG-D005, keeps its
   four options and adds `stakeholder-needs`; its grounds are EV-006 and EV-007, a new report of
   the research above. A need is now the optional EARS clauses, then `<user group> need(s)
   <subject> [never | not] to <response>.`, with no `SHALL`: L016 `not-a-need-pattern` refuses
   another shape, L012 becomes `undeclared-stakeholder` (the group must be one the spec declares),
   and the subject is the product or a declared system (L004). LANG-R015, LANG-R016 and LANG-R017
   are new, each with tests that failed before the change; LANG-R005 now holds needs to one act
   too. The need guide, docs/format.md and the help of `new need` describe the new shape.

   Found while building it, for nikessel:
   - All 32 needs are reworded with their meaning kept. Six named another user (a developer, the
     human twice, a reader twice, a user); they now name the author, and no group was added.
   - 192 requirements whose parent need was reworded came back for review. The agent reviewed them
     by script at `autonomous`, each with a note, not one by one, and marked 174 contexts current.
     Read a sample if you want the check the review stood for.

### For nikessel to decide: the format of an item's file (STORE-D001)

Raised by nikessel in chat on 2026-12-02, on seeing the directory of a spec: the spec should be
readable on GitHub, and markdown would do that. Their idea: markdown files whose structured fields
sit in a JSON block, with ordinary headings and text that spottor also parses.

STORE-D001 (2026-11-25, nikessel at `recommend:agent_first`) made each item a JSON file in
canonical form; it rejected markdown because two formats share one file and a hand edit can break
either. Its lock-in is one-way, but no compatibility on disk is owed before the first release
(WONT-001), so a change now costs only the work.

What already exists: `spottor render` writes markdown views under `docs/spec/spottor/views/` (an
index, the needs, the decisions, the dictionary, a trace, and one document per area, 22,658 lines
for this spec), and the check reports an error when a committed view differs from what spottor
would write (VIEW-R003). The repository's readme links them. So the spec can be read on GitHub
today, one document per area, with links between items and with what only spottor computes (last
seen by a human, the code that implements each requirement). What the views do not fix is the raw
item: its prose is one escaped JSON line, hard to read in a file and in a diff.

1. **The format of an item's file.**

   **Question:** what format is the file of each item written in?
   - A. **JSON, as now, with the views as the way to read the spec.** A pull request also shows
     the view's change as markdown, which GitHub renders as a rich diff. Cost: the raw item stays
     hard to read; each change shows twice in a pull request (the item and the view).
   - B. **Markdown with a JSON block.** One fenced `json` block at the top holds the structured
     fields; each long prose field (summary, overview, detail, record, ...) follows under a fixed
     `##` heading. spottor writes it in one canonical form and refuses an unknown, missing or
     misordered heading. Cost: two parsers in one file, and other programs need a splitter to read
     it (NEED-021); the storage layer, the converter, every fixture and all 458 files change;
     options, rulings and write records stay in the JSON block, so a decision file is still mostly
     JSON; a paragraph moved under the wrong heading is still a valid file.
   - C. **JSON for the fields, and a markdown file beside it for the prose.** Cost: two files per
     item, so an item can be half written or half renamed; a person reading on GitHub opens two
     files.
   - D. **Markdown with YAML front matter,** which GitHub shows as a table. Cost: as B, plus YAML's
     traps (a bare `no` reads as false) and a nested record that renders as an unreadable table.

   **Suggested:** A, with a link at the top of the spec's directory to the views, so that a person
   browsing GitHub lands on them. The views already give what B aims at, and more: a whole area as
   one document with links, and what only spottor computes. B moves its cost onto every read and
   write and still leaves a decision mostly JSON. B is worth it if you mean to read or edit single
   item files by hand, which GUIDE-D009 says a person does not do.

   **Why you:** you raised it, and it reverses a decision of yours whose lock-in is one-way.

   **Remark (nikessel, 2026-12-02, in chat):** reading the spec through the views means committing
   generated files to the repository, which is messy. The agent agrees that it had weighed this too
   lightly. Committed views put every change in a pull request twice, and two branches that touch
   one area conflict in its view, which only a fresh render resolves. Publishing the views from CI
   (GitHub Pages) avoids committing them, but then the spec is read on a separate site, not in the
   repository or in a pull request.

   **Suggested, revised:** B, with the views no longer committed (`spottor render` and the viewer
   still write them on demand; VIEW-R003 retires). To make an item file read well on GitHub, the
   human parts come first and the JSON block last: the id and title as the `#` heading; the
   statement, question or ruling as a quote; the prose fields under fixed `##` headings; then one
   `json` block under `## Record` with every structured field. Cost, beyond B's: a folder on GitHub
   lists files by number (`001.md`), not by title, so nothing lists a whole area at a glance.

   **Answer (nikessel, 2026-12-02, in chat):** keep JSON (`recommend:agent_first:other+discussed`):
   "rendering the markdown is not a perfect solution" either. The spec viewer will be open-sourced,
   and the documentation says that an agent can live-code intuitive ways to visualize a spec. The
   agent records the review of STORE-D001 and writes the passage, without naming the viewer until
   it is published. Built in code/spottor 160fca8: STORE-D001 is reviewed at that mode, noting that
   markdown with a JSON block was weighed and declined; GUIDE-D010 (`options:agent_first:own`)
   says a spec stays JSON, that any program can read it and that an agent can write a viewer on
   request, and GUIDE-R011 puts that in the method guide's "Reading the spec", with a test. The
   readme's "Read it your way" holds a hidden place for the viewer's link, filled once the viewer
   is public.

   **Ruling (nikessel, 2026-12-02, in chat):** "Don't commit generated files in general." The
   views leave the repository (VIEW-R003 retires), and the agent audits it for other generated
   files. The viewer goes into a private repository that nikessel creates, under spottor's licence
   (MIT OR Apache-2.0), made reusable for any spottor spec: no paths of this machine, and the
   drafts and queue pages optional.

   Built in code/spottor bd4b004. VIEW-D009 (`options:agent_first:own`) records the rule and
   supersedes VIEW-D003; its other options were committed views and views in a build directory.
   VIEW-R003 retires, with what only kept committed views fresh: V001 `view-out-of-step`, V002
   `views-not-rendered` and their group, `render --check`, and the rewrite of the views in every
   write. VIEW-R014 is new: `render` writes `views/.gitignore` holding `*`, so git ignores the
   views in any repository, with a test. `docs/spec/spottor/views/` is no longer tracked; the
   readme says how to render the views locally, and the guides, docs/format.md and
   spottor.example.toml no longer say to commit them. The contexts of VIEW-R005, NEED-021,
   CLI-R006, CLI-D013 and VIEW-D005 are reworded.

   The audit for other generated files:
   - `docs/spec/spottor/views/*.md`: written by `render`, so out of git.
   - `docs/spec/spottor/code.json`: hashes recorded at each review, which cannot be derived again,
     so kept.
   - The items, `.retired/*.json`, `words.json` and `dictionary.json`: written by spottor, but they
     are the source of truth, so kept.
   - `tools/convert/data/overnight.json`: written by a script, but from inputs outside the
     repository, and the converter reads it, so kept. Yours to rule on if the converter's input
     should leave too.
   - `Cargo.lock` and `tools/convert/Cargo.lock`: written by cargo, and committed by Rust's
     convention for programs, so kept. Yours to rule on.
   - The reports under `docs/spec/spottor/reports/` and the drafts: written by the agent, not by a
     tool, so kept.
   - spottor's parse cache sits under `.git/spottor`, never in the tree.

   The viewer is made reusable for any spottor spec (no paths of this machine; drafts, queue and
   comments optional; a made-up fixture spec; a readme for outsiders; LICENSE-MIT and
   LICENSE-APACHE) and pushed to nikessel/spotter-viewer as
   [PR #1](https://github.com/nikessel/spotter-viewer/pull/1), joined to the repository's initial
   commit. Its history still holds this machine's paths and the old fixture, which is fine while
   private; squash it before the repository goes public. The repository is spelt "spotter", the
   tool "spottor".

Batch 3 is applied, 2026-12-02.

## Batch 4: risk, the setup and check-ins

nikessel answered in chat on 2026-12-03. Three entries asked for more context, one was ruled in
part, one was answered with a direction to work out; the follow-ups are put below as decide items.

1. **AUTO-D012, what risk changes.** **Answer:** not decided; more context asked for, on strict
   and on the other options, and whether "cheap" is right. nikessel leans to strict, or strict as a
   setting: spottor should not impose one reading of risk, since it depends on the project. Their
   example: in a personal project, nothing is safety-critical, but one area can still be marked as
   able to break everything, relative to the rest, without much churn.
2. **AUTO-D010, what the setup holds.** **Answer:** not decided; pros, cons and examples asked for.
3. **AUTO-Q006, how the setup is changed.** **Answer, in part:** the premise is wrong. spottor is
   not set up for edits by hand and never will be: the documentation says so (people can, but it
   is not what spottor is for), and the CLI changes the setup. nikessel leans to `setup` but asked
   what it adds.
4. **AUTO-D020, how check-ins are kept.** **Answer:** the premise is wrong. More autonomy does not
   call for more check-ins (this replaces F5's "higher autonomy warrants more check-ins"):
   - The documentation says that more autonomy means the author understands less of what is built.
     An author who handed an area to the agent cannot be expected to answer for it in detail
     unless they study it first; they can, and can then be quizzed, but learning after the fact is
     much worse than designing it. Designing it is much slower. The trade is the author's.
   - The author's responsibility is to raise autonomy only where that is responsible, and to know
     the critical areas in detail themselves. Those areas need the check-ins, and ideally a low
     autonomy.
   - spottor's own spec makes that trade: nikessel works on the fundamental decisions that the
     others depend on.
   - Check-ins are not enforced; they are a setting, and which settings exist is to be discussed.
   - A check-in may be an item: a record of what the author understood at the time, which stays
     true after they forget.
5. **AUTO-D019, how the way to disagree is kept.** **Answer:** not decided; more context asked for.

Also asked: replace "human" with "author" across the project, or find a better word, since it can
be several people and spottor may one day serve work that is not code.

### For nikessel to decide: batch 4, with more context

Put to nikessel in chat on 2026-12-03. Two facts found while preparing it change the questions:

- **Risk does nothing in this spec today.** All 10 areas and all 196 requirements are `low`, the
  binding is empty, and the criticality is `low`.
- **Batch 2 emptied half of AUTO-D010.** Since AUTO-D023, the setup's default can only be
  `autonomous`: a write the author answered says what they saw and how they answered, which no
  default can know beforehand. A default with one possible value does nothing.

1. **AUTO-D012, what a level of risk does.** "Cheap" rates how hard a choice is to undo, not what
   it costs to build. It holds: nothing stored depends on it (every risk is `low`, the binding is
   empty, nobody else uses spottor), so any option changes code and the setup, not items.

   spottor already gives every check a level, `allow`, `warn` or `deny`, under `[lints]` in
   `spottor.toml`. Strict by risk means a level of risk raises those levels for the items it
   covers: a requirement no code builds yet (C008) is a warning in most areas and an error in a
   high-risk one.

   One ruling to read beside the answer: MODEL-D021 set MODEL and REVIEW to `low` because "with no
   users yet, a bug costs rework and no data".

   **Question:** what should a level of risk do?
   - A. **Lower the ceiling only** (the ruling now): `"risk_binding": {"high": "options"}`. Cost:
     a high-risk area is checked no harder than any other.
   - B. **Strict, with meanings spottor fixes:** `high` denies every warning, `critical` also
     asks two enforcers per requirement. Cost: one reading of risk imposed on every project.
   - C. **A policy per level, set by each spec.** A level may set a ceiling, lint levels, a least
     number of enforcers, a review interval, and whether check-ins cover it; a level the spec
     says nothing about does nothing. Cost: the most to build, since every check must know the
     risk of what it reports on; one spec reports the same problem as an error in one area and a
     warning in another, on purpose.
   - D. **Flat:** one risk per item, none for areas or the spec. Cost: an area cannot be marked
     as a whole, against F6 and the example in the answer.

   **Suggested:** C. It is strict as a setting: the spec gives the levels their meaning, and with
   nothing set a level is a label for readers. **Why you:** it sets where the agent is held
   hardest.

2. **AUTO-D010, what the setup holds besides a ceiling.** A ceiling makes spottor refuse a write
   whose mode is above it: with STORE at `recommend`, the agent cannot write a decision there at
   `autonomous`. An area or a kind may set its own; the strictest holds.

   **Question:** should the setup also say how the agent works below the ceiling?
   - A. **A ceiling only;** the default goes. Cost: nothing tells the agent which way of asking
     the author prefers, so it guesses or is told in each session.
   - B. **A ceiling and a working mode** per scope (`"work": {"decision": "options:human_first"}`),
     which the guide prints in every session; it is an instruction, not a value written into
     records, and spottor may note a write that departs from it. Cost: two values at up to four
     scopes; the note can be noise.
   - C. **As built:** a default with one possible value. Cost: a field that cannot change.

   **Suggested:** B. F1 asked that the way of working be the first thing settled on a spec, and
   this gives it a place every session reads. **Why you:** it is how you are asked.

3. **AUTO-Q006, the command that changes the setup.** Ruled: no edits by hand. What a command adds:
   a write record (who, when, which mode) for every change of autonomy, as for any decision; the
   dry run with its diff; checks at once rather than at the next run; and a rule only a command
   can hold: the agent cannot loosen its own limits. Raising a ceiling, lowering a risk or
   loosening a policy is refused unless the mode shows the author answered; tightening is allowed
   at any mode.

   **Question a:** which command?
   - A. **`spottor setup`**, one command for the setup: `spottor setup --area STORE --ceiling
     recommend`, `spottor setup --area STORE --risk high`. Cost: one more command against about
     twenty (CLI-D003).
   - B. **`amend` reaches the spec and areas:** `spottor amend STORE --risk high`. Cost: half of
     amend's flags then hold only for areas or the spec, which are not items.

   **Suggested:** A: one place for every change of autonomy.

   **Question b:** some settings that govern the agent sit in `spottor.toml`, which only edits by
   hand change: the way to disagree, the check-in reminder, the lint levels. Where do they go?
   - A. **Into the spec's setup,** changed by the same command and recorded; `spottor.toml` keeps
     the tool's own settings (the output limit, the vocabulary's path) and the lint levels. Cost:
     settings in two places, by what they govern.
   - B. **They stay in `spottor.toml`,** changed by a `spottor config` command; git dates each
     change, with no mode. Cost: one more command, and no record of who decided.

   **Suggested:** A. **Why you:** it decides which settings count as decisions.

4. **AUTO-D020, check-ins, from the answer.** Check-ins follow what the author must know, not
   how much the agent did, so they attach to risk (1C: a level says check-ins cover it).

   **Question a:** where is a check-in kept?
   - A. **An item kind, `check-in`:** what was asked, the author's answer from memory, how it went,
     and the items covered at their revisions. A covered item that changes makes it stale. Cost:
     a new kind with its format, lifecycle and checks; the first kind about the people rather than
     the product.
   - B. **A line in the activity log,** as built (`spottor checkin`), with the items covered and
     the outcome added. Cost: not citable, never reviewed, never stale.

   **Suggested:** A: it is the record of understanding the answer asks for.

   **Question b:** are these the settings? Check-ins on or off; which areas they cover (from a
   level of risk up, or named areas); when one is due (after N changes in a covered area since
   the last check-in on it); what due does (a note, or a warning, which a push under
   `--deny-warnings` cannot pass). **Suggested:** yes, with a note by default.

5. **AUTO-D019, the way to disagree.** In every mode the agent says at once that something is
   wrong (F4). **Direct:** it says what and why, and suggests the fix. **Guided:** it says that
   something is wrong and gives the facts, and the author finds it; obvious errors are named, and
   an answer that is only retrieval is given straight away. This project is guided. Built:
   `[guide] disagree` in `spottor.toml`, printed by `spottor guide method`.

   **Question:** how is the way to disagree kept?
   - A. **A setting the guide prints** (built). Cost: no write says which way held when it was
     made.
   - B. **A, and each write records the way in force.** Cost: a field on every write for a way
     of working nothing can check; the setting's own history dates each change.
   - C. **A, with an area able to override it:** guided where the author must know the detail,
     direct elsewhere. Cost: one more layered value, and the agent checks the area before
     phrasing a remark.
   - D. **One fixed way, no setting.** Cost: the author no longer picks, against F4.

   **Suggested:** C. It matches the answer on check-ins: understanding where it matters, speed
   elsewhere. **Why you:** it is how you learn from the agent.

6. **A word for the person the agent acts for.** "human" is in about 90 items, the guides and the
   messages. "author" is a term ("the person who writes the items of a spec"), the user group in
   every need, and the field on every write that names who wrote it, usually the agent. Modes
   store the word: `options:human_first:kept`. The word names one or more people who make the
   calls and answer for them, not only in code.

   **Question:** which word?
   - A. **owner:** "ask the owner first", `owner_first`, "STORE's owners". Cost: echoes
     CODEOWNERS and "product owner".
   - B. **principal:** the exact counterpart of an agent, which acts for it. Cost: jargon.
   - C. **author,** redefined, with the write's `author` field renamed `by`. Cost: it still says
     "the one who writes", which here is mostly the agent.
   - D. **maintainer.** Cost: tied to code and to open source.

   Any rename reaches the dictionary, the user group and its 32 needs, the mode values on every
   write (a migration like batch 2's), the items, the guides and the messages. It is cheap now,
   with one spec and one user. **Suggested:** A. **Why you:** it is the word every guide uses for
   you.

**Answers (nikessel, 2026-12-03, in chat), to the follow-ups above:**

1. **What a level of risk does: C,** a policy per level set by each spec. Two more points:
   - **"Cheap" was wrong for AUTO-D012.** Anything that puts state on a user's disk is not cheap:
     users and their own tools (front ends, agents) may come to rely on the field. Nor is it
     one-way. A cheap change is one like refactoring a function that does the same afterwards.
     The definitions of lock-in, risk and criticality are to be discussed: they read as mixed up,
     and it is unclear when to use which. Risk should look ahead (it is about what may happen),
     and both depend on the time horizon: changing anything is cheap now, with no users.
   - **Not a number of enforcers.** Two tests on one requirement are odd to require, and a state
     that cannot be represented beats a test, where the enforcement is that it compiles. What a
     high risk can require: a clear audit and reasoning trail, more evidence for decisions, a
     lower autonomy and a deeper understanding.
2. **What the setup holds: B,** a ceiling and a working mode.
3. **The command:**
   - **No hard rule that the agent cannot loosen its own limits.** It is not a security boundary:
     the agent can always edit the files with a script. Loosening warns, or asks the agent to
     confirm, or to check with the author.
   - **Neither `setup` nor a new command.** `amend` is split by what it changes: `spottor amend
     item`, `spottor amend area`, `spottor amend spec`. As in cargo, `spottor init` sets a spec up
     in the current directory, `spottor new spec DIR` in a given one, and `spottor new area`
     creates an area with its first configuration; after that, things are amended.
   - **The configuration is the exception:** `spottor.toml` sits outside the spec and may be
     edited by hand.
4. **Check-ins: A,** an item, for accountability: it shows whether the author understood
   something at the time. Focusing attention and low autonomy on high risk is a suggestion, which
   can optionally be enforced, not a rule: an author may want low autonomy on something that is
   not risky, to understand it in detail.

Still open: the settings of check-ins (4b), the way to disagree (5) and the word (6), asked
again with the follow-ups below.

### For nikessel to decide: batch 4, the rest

Put to nikessel in chat on 2026-12-03, after the answers above.

1. **What lock-in, risk and criticality mean.** Today: lock-in is `cheap` "a setting or policy",
   `costly` "a format or code rewrite", `one_way` "public once released or cited" (the code); the
   dictionary's one-way is "fixed for good as soon as written data relies on it"; the decision
   guide says "a format or a public name is costly or one-way, a setting is cheap". AUTO-D012 was
   rated by what it is, a policy, not by what it fixes, a field on disk: the guide already said
   costly. Risk has no definition; criticality is "what a failure of the product costs, as a spec
   says once". Of 358 ratings, 287 are cheap.

   The proposal: **risk** is about a mistake in a thing, **lock-in** about changing one's mind on
   a choice.
   - **Risk** (area, requirement): how much harm a mistake in it would likely do, relative to the
     rest of its spec or area, over the life the spec is written for.
   - **Lock-in** (decision, requirement), by who has to act to undo it: `cheap`, only spottor's
     code changes; `costly`, the undoing reaches past the code (data on a user's disk to migrate,
     a name, flag or output that users or their tools rely on), and can be done by a migration or
     a deprecation; `one_way`, it cannot be undone once it happens (data deleted, a licence
     granted on a release, a name others have published).
   - **Criticality** (spec): what a failure costs its users, for the use the spec is written for.

   The two are independent: the storage format is high risk and costly; the rule that decides
   which files are hashed again is high risk (silent wrong answers) and cheap; the licence is low
   risk and one-way.

   **Question:** do these hold, and as of when is lock-in rated?
   - A. **As if released,** the same horizon as risk. That nothing is owed before the first
     release (WONT-001) is one fact of the spec, not repeated on each item. Cost: the rating
     overstates what a change costs today.
   - B. **As of today,** rated again at the first release. Cost: everything is cheap until then,
     so the rating ranks nothing now, and every rating is redone at release.
   - C. **Both values.** Cost: two ratings on every item.

   **Suggested:** A. Then the agent re-rates the 358 lock-ins, and proposes risks for the ten
   areas, relative and looking ahead, for nikessel to check; MODEL-D021 is superseded.

2. **What a level of risk may require (1C).** An enforcer is what keeps a requirement true, in
   four classes: construction (the type or the build: it compiles), analysis (a lint or other
   static analysis), test, inspection (a person reads it). A requirement names the strongest
   class that can hold it, or says why a stronger cannot. A lint is an enforcer of class analysis;
   a "guard" in spottor is a sentence of a non-goal. The count of enforcers is dropped.

   **Question a:** what may a level set? Proposed: a ceiling; a working mode; check levels
   (`warn` raised to `deny`); evidence for decisions (grounds of at least some confidence, none
   taken on the author's behalf, full context); that check-ins cover it; a review interval.
   **Suggested:** all six, and no floor on the enforcer class, since the rule of the strongest
   class already asks for it.

   **Question b:** where does the policy live?
   - A. **In the spec,** changed by `amend spec`, each change a write. Cost: none beyond the
     format.
   - B. **In `spottor.toml`,** edited by hand. Cost: no record of who changed how far the agent
     goes, and a configuration shared by several specs in one repository gives them one policy.

   **Suggested:** A: it decides how far the agent goes in this spec.

3. **How spottor meets an agent that loosens its own limits.**
   - A. **A warning:** the write goes through, and the warning says what loosened and to check
     with the author. Cost: easy to miss in a long run.
   - B. **Refused without a flag** (`--loosen`), with a message to check with the author first.
     Cost: one flag; an agent can still pass it unasked.
   - C. **B, and a warning when the loosening write's mode is `autonomous`.** Cost: both.

   **Suggested:** B: it stops the agent once, where it matters, and the write's mode still shows
   whether the author answered.

4. **The settings of check-ins.** From the answer: an item, a suggestion to focus on high risk,
   optionally enforced. Proposed: which areas they cover (named areas, and the levels of risk
   whose policy says so); when one is due (after a number of changes in a covered area since its
   last check-in); what due does (nothing, a note, or a warning, which a push that denies warnings
   cannot pass); the author can ask for one on anything at any time. **Question:** are these the
   settings? **Suggested:** yes, a note by default.

5. **The way to disagree** (AUTO-D019, asked again): A, a setting the guide prints, as built; B,
   A and every write records it; C, A and an area may override it; D, one fixed way.
   **Suggested:** C, kept in `spottor.toml` with the rest of the configuration.

6. **A word to replace "human"** (asked again): A, owner; B, principal; C, author, redefined, with
   the write's `author` field renamed `by`; D, maintainer. **Suggested:** A.

**Answers (nikessel, 2026-12-03, in chat), to "the rest":**

1. **Lock-in:** not decided. Lock-in needs a point of reference: changes that are cheap now stop
   being cheap when spottor gets its first users (an event, rather than the release). Between
   major releases it differs again: a choice made while a major release with breaking changes and
   one migration is coming anyway is cheap for that release. Cheap relative to what: the next
   patch, or the next major? Bring semantic versioning into it. Put below.
2. **a:** all six. **b:** A, in the spec, changed by `amend spec`.
3. **B:** refused unless `--loosen` is given; spottor logs each use, without telling the agent.
4. **Agreed:** the settings as proposed, a note by default.
5. **C:** a setting the guide prints, which an area may override; in `spottor.toml`.
6. **A:** "owner" replaces "human".

### For nikessel to decide: lock-in, against releases

Put to nikessel in chat on 2026-12-03.

spottor is 0.1.0. WONT-001 owes no compatibility on disk before spottor is first published.
Named events, fired by hand (`spottor fire`), already exist. The spec's files carry their own
format version, MAJOR.MINOR, apart from the tool's.

1. **Question:** what does a lock-in rating say?
   - A. **The release that can undo it:** `patch` (users see no difference), `minor` (undone by
     adding, with the old way kept and deprecated), `major` (users' files, scripts or tools must
     change, with a migration), `never` (cannot be undone). The rating stays put; what moves is
     the price of each kind of release, which the spec states once: before the first user every
     kind is free (semver's 0.x), and while a major release is planned, `major` is cheap until it
     ships. Cost: four values instead of three, and a stage in the spec to keep true.
   - B. **Three levels, each with the event after which it rises:**
     `"lock_in": {"now": "cheap", "after": {"event": "first-user", "level": "costly"}}`. Cost: two
     values on every item, and a re-rating at every event; it does not cover the window before a
     major release.
   - C. **Three levels, rated as if released** (the earlier proposal). Cost: it ignores that a
     planned major release makes breaking changes cheap for a while.

   **Suggested:** A. The rating answers one fixed question, which release can undo this, and the
   time and the events live in one place, the spec's stage. The queue then ranks by the price of
   that release now. **Why you:** every decision's cost is weighed by it.

**Answer (nikessel, 2026-12-03, in chat):** A. Also: spottor tracks release cycles (patch, minor,
major), through the CLI, so that CI can drive it. Release cycles set the price of each lock-in
rating, and also tell whether a lock-in has happened at all: today the spec records what a
lock-in would cost, but not whether it has happened, which can follow from an event or a release.
Put below.

### For nikessel to decide: tracking releases

Put to nikessel in chat on 2026-12-03. spottor has named events fired by hand (`spottor fire`)
and a JSON output for every command; it knows nothing of releases or git tags.

1. **How a release is recorded.**
   - A. **`spottor release VERSION`,** run by CI when it tags: it records the version, the date
     and the commit in the spec, and refuses a version that is not the next patch, minor or major.
     It also compares the items changed since the last release with their ratings, and refuses a
     patch when an item rated `minor` or higher changed (`--format json` for CI). Cost: one more
     command; CI must run it.
   - B. **Read from git tags** (`v1.2.0`), nothing written. Cost: tag conventions differ, several
     specs in one repository share tags, and nothing checks the kind of a release.

   **Suggested:** A: the spec then tells which kind of release its changes need.
2. **When a lock-in has happened.** Proposed: an item is locked in once a release ships it after
   the stage with users begins; views show "locked since 1.2.0".
   - A. **The stage begins at a named event, `first-user`,** fired by hand or by CI. Cost: someone
     has to fire it.
   - B. **It begins at 1.0.0,** semver's promise of a stable interface. Cost: users often come
     before 1.0, and their files are then not protected.

   **Suggested:** A, as the answer named the first user, not a release.
3. **A planned major release.** Proposed: the spec states the kind of the next release
   (`amend spec --next major`); amending a locked item whose rating is above it warns that the
   change needs a bigger release. A planned major makes `major` items cheap to change until it
   ships. **Question:** agree? **Suggested:** yes.

**Answers (nikessel, 2026-12-03, in chat):**

1. **A,** `spottor release VERSION`. The version is parsed by the `semver` crate, and its type,
   `semver::Version`, is used everywhere spottor handles a version.
2. **Neither.** Nothing is named `first-user`, and 1.0.0 marks nothing either. A release is when
   the spec is reviewed for what it has locked into; after a major release, the review may well
   find that no lock-in rating and no risk needs to change. An existing code base also needs a way
   to say that a decision is locked already: keeping it is a constraint of working on that code.
3. **Agreed, with two changes.** Whether amending a locked item beyond the planned release warns
   or refuses is a setting. Several releases can be planned at once, a patch, a minor and a major,
   and each is marked done on its own: the patch can ship while the major is still being worked on.
   Put below.

### For nikessel to decide: releases, the rest

Put to nikessel in chat on 2026-12-03.

**Proposed, not asked** (say if any is wrong):

- An item is *locked* once the owner records it so, at a release's review or by hand. Changing a
  locked item needs a release of the kind its rating names; changing an unlocked one needs no
  particular release. A planned release makes the items rated its kind or lower cheap to change
  until it ships.
- Warn or refuse is a check like the others: `[lints]` in `spottor.toml` sets it to `allow`,
  `warn` (the default) or `deny`, and a level of risk can raise it, as batch 4 settled.
- The review a release starts is a check-in item (batch 4 made check-ins items). It lists the
  items the release ships, each answered locked, not locked, or re-rated (lock-in or risk). One
  write, "nothing changes", settles it.
- `release` records the version, the date and the commit in the spec, and has `--format json`
  for CI.
- Before 1.0.0, the kind of a release follows cargo's rule: the first number that is not zero
  counts as the major. So 0.1.0 → 0.2.0 is a major release, and 0.1.0 → 0.1.1 is the only other
  kind, a minor and a patch in one.

1. **Which releases start a review.** A minor release ships new things that users can rely on at
   once, such as a new command or a new field they write to disk. A patch only fixes.
   - A. **Only a major release.** Cost: a field added in 1.3.0 stays unlocked until 2.0.0, so
     changing it in between warns of nothing.
   - B. **Every release,** over the items it ships that are not locked yet. Cost: more reviews,
     each short; a patch that changed two items asks about two.
   - C. **A setting in the spec,** B by default. Cost: one more setting.

   **Suggested:** B. **Why you:** it decides when you are asked about lock-in.
2. **What planning a release records.** spottor reads one working tree. If 1.0.1 and 2.0.0 are
   both planned and the tree already holds 2.0.0's breaking changes, a 1.0.1 made from that tree
   ships them. As in git, the patch has to be made from a branch without them: spottor can check
   this, not separate the changes.
   - A. **The version only:** `spottor release plan 2.0.0`. The planned releases set what is cheap
     to change; `release X` checks that every change in the tree since the last release fits X's
     kind. Cost: nothing records which change was meant for which release; that is left to git.
   - B. **The version, and the changes aimed at it:** a change to a locked item goes in the
     smallest planned release that can carry it, or names one (`--for 2.0.0`), and the views list
     each planned release's changes. `release 1.0.1` refuses while the tree holds a change aimed
     at 2.0.0. Cost: one more field on every write to a locked item.

   **Suggested:** B. It catches a breaking change about to ship in a patch, and each planned
   release keeps a running list of what it changes. **Why you:** it shapes how you plan releases.
3. **An existing code base, locked already.**
   - A. **By hand, per item:** `amend item ID --locked "why"`; the views show "locked before
     spottor: why". Cost: one write per item, which for a large existing code base is many.
   - B. **A first release that records the past:** `spottor release 3.4.1 --existing` records the
     version the product is already at, locks every item the spec holds, and starts the review,
     where the owner unlocks what nobody relies on. Cost: everything starts locked, so the first
     review is long.
   - C. **Both:** B to set up an existing code base, A for single items after (with `--unlocked`
     to undo it).

   **Suggested:** C. **Why you:** it is how spottor meets code it did not see being written.
4. **The format version.** spottor's files carry a format version, MAJOR.MINOR, without a patch
   number on purpose: a format change that older builds read the same way needs no new version.
   - A. **`semver::Version` everywhere but the format version,** which keeps its two-part type.
     Cost: two version types in the code.
   - B. **The format version becomes a `semver::Version` too,** with a patch number that is always
     0. Cost: a number that never moves.

   **Suggested:** A. **Why you:** you asked for one type everywhere; this is the one exception.

**Answers (nikessel, 2026-12-03, in chat):**

1. **B, every release,** and when and how a review is done is configurable. Major releases only
   is wrong: 1.3.0 adds a field and ships it, then a later change breaks that field, and that
   change needs a review, whatever kind of release carries it. A review can be done in a very
   automated way, and whether and how to review can follow the level of risk: automated reviews
   at some levels, a review by the owner every time for high risk. That is up to each spec.
2. **B.** A planned release records the changes aimed at it.
3. **Neither as proposed.** An existing code base notes down the version its software is at now;
   nothing is locked wholesale. The spec then grows, perhaps high-risk areas first. spottor only
   checks the code that requirements are written and anchored for, so a review only covers what
   the spec holds, which keeps it short. A large code base can be split into several specs, taken
   one at a time; how much of the review is automated follows the automation and risk levels.
   The aim: with a good spec, linked correctly, spottor tells the owner exactly what a major
   release gets them into. **Later, not now:** a `coverage` subcommand that shows how much of the
   code base the spec covers.
4. **B.** The format version is a `semver::Version` too, with a patch number of 0.

All of batch 4 is now answered. Next: build it in code/spottor.

### After batch 4: the re-rating, area risks and the format version

Put to nikessel in chat on 2026-12-03: the reading of the lock-in scale (dropping a check or
renaming a command is minor, as deprecated lint names and aliases stay accepted), the one `never`
(CLI-D002), the nine old `one_way` ratings now `major`, the rest of the re-rating, a risk for each
area, and whether a change older builds cannot read moves the format version up before publication.

**Answers (nikessel, 2026-12-04, in chat):**

1. **A,** but the promise starts only once spottor has a user besides its owner, at the earliest
   once it is published. Until then no backward-compatibility code is written, and spottor's own
   spec may not need to record releases at all. Recorded in MODEL-D041.
2. **Agreed:** CLI-D002 stays `never`.
3. **Agreed:** the nine old `one_way` ratings are `major`.
4. **Agreed** with the rest of the ratings.
5. **Area risks applied as proposed:** STORE, ANCHOR and REVIEW high; MODEL, AUTO, CLI, PARSE and
   REL medium; LANG, VIEW and GUIDE low (code/spottor 76ec4a3).
6. **The format version:** yes, a change older builds cannot read moves the version up
   (`0.1.0` to `0.2.0`). Recorded in STORE-D015.

The 17 questions of the issue triage (`/root/spottor-build/triage/report.md`) were put again.

## Batch 5: ids in code, the commands and the exit codes

nikessel answered in the viewer's batch 5 view, in a chat message, on 2026-12-07.

1. **ANCHOR-D007, ids in content files.** **Answer:** ban, as ruled. An id in a content file goes
   stale: a requirement is reworded or replaced, or code stops applying to it, and the id stays.
   A check of ids cannot see that, because the text around the id is outside the spec's control.
   The decision's confidence moves from medium to nikessel's own.
2. **ANCHOR-Q001, which files the scan reads.** **Answer:** neither `code` nor `every`: spottor
   reads only the files it needs, never every file and note of a repository. A rule over every file
   belongs to a lint, but a lint cannot read comments, where ids mostly appear. So spottor reads the
   comments of the files the spec anchors, and nothing else. Whether a governed directory's
   unanchored files are still read is open (they are today); the agent reads "only the files it
   needs" as "anchored files only".
3. **CLI-D003, how the commands are cut.** **Answer:** groups, against the ruling of about twenty
   commands, with subgroups where a group holds many commands. The groups follow the general
   concepts and abstractions of the model, and the modules of `src/cli` follow the same tree. The
   agent proposes the tree before building it.
4. **CLI-Q003, exit codes.** **Answer:** `fourth-code`. A write the rules turn down is a different
   kind of failure, so it gets 3 (nothing was written); 0, 1 and 2 keep their meaning, and no spec
   gives 2 for every command.
5. **VIEW-D006, which crates spottor may use.** **Answer:** "three", with the reason that spottor
   should take a dependency whenever it helps. The viewer's third option is `fewest`, which says the
   opposite; the reason matches `free` (any crate that does the job well, with licences and
   advisories checked). Put back to nikessel, who confirmed `free` the same day.

**Applied** to the spec on 2026-12-07 (code/spottor 9a5837d to 7cb22b9); code is deferred, so
every new requirement waits to be built:
- item 1: ANCHOR-D007 reviewed, confidence nikessel's own. Gap left: no command drops `on_behalf`
  from a decision or rewords its why when its owner confirms it; the item still reads as taken for
  them.
- item 2: ANCHOR-D017 (the scan reads the comments of anchored files only) answers ANCHOR-Q001;
  ANCHOR-R009 reworded to match. A file whose language spottor does not parse is read whole: the
  agent's reading, open to correction.
- item 3: put to nikessel as a tree, batch 15.
- item 4: CLI-D025 (`fourth-code`) supersedes CLI-D008 and answers CLI-Q003; CLI-R006 and R007
  relinked; new CLI-R025 (a refused write exits 3) and CLI-R026 (no spec exits 2).
- item 5: VIEW-D010 (`free`) supersedes VIEW-D006, with VIEW-R018 and R019.
- from batch 13: ANCHOR-D018, the term "held requirement" and ANCHOR-R031/R032 (requirements held
  by enforcers alone are counted apart); REVIEW-D033 and REVIEW-R027 (a first anchor marks a
  context current).

## For nikessel to decide: the DEV area (batch 13)

Three things the DEV area and its lint fixes (code/spottor 7db328c to 325c2a7, 2026-12-05) left
open. Each is cheap to change; the first is here because the code moved ahead of an open question
of yours.

1. **MODEL-Q003, values no requirement names: the code took part of an answer.**
   MODEL-Q003 asks whether a value with no meaning (a malformed option key, an empty unknown reason,
   a key both chosen and rejected, a period renewed before it starts) stops its file loading, is
   reported by a check, or is read as written. Nothing was decided. But the lint fixes made option
   keys, term names, reason keys and selectors types that refuse a bad value when a file is read
   (7db328c, DEV-D004 "parse, don't validate"), and an empty unknown reason is refused since modes
   became one word (AUTO-D023). A key both chosen and rejected, and a period renewed before it
   starts, still load and pass `check`.

   **Question:** which way do these values go?
   - A. **Load, for all of them:** keep 7db328c, and make chosen-and-rejected and the period order
     refuse on read too. Cost: one bad key or line drops a whole item (its citers show broken links)
     or the whole activity log, until fixed.
   - B. **Load for names, check for the rest:** keep 7db328c for single values with a grammar; a
     rule across two fields (chosen vs rejected, start vs renewal) is a check under its own code.
     Cost: two new codes and requirements; those two bad states stay representable.
   - C. **As written:** undo the refusals of 7db328c. Cost: undoes a lint fix; DEV-D004 then needs
     an exception for spec files.

   **Suggested:** B. A name with a grammar is the case a type holds cleanly, and it is already
   built; a rule across fields reported by a check keeps one slip from hiding a whole item.
   **Why you:** it sets how far spottor guards what no requirement asks for, and the code already
   chose part of it without you.

2. **When a prohibition held only by lints counts as built.**
   Each of the 36 DEV requirements says what the code SHALL NOT do, and is held by a lint. A
   prohibition has no code that implements it, so each holds only enforcer anchors (the crate-root
   deny line, the dylint.toml row, the lint's fixture). `check` counts them as planned (249 of 286
   built, 36 planned), though every lint run proves them. No warning fires. A guard of a non-goal has
   the same shape (MODEL-D045). It bears on ANCHOR-Q002, what "done" means.

   **Question:** how should spottor count a requirement held by enforcers alone?
   - A. **Leave it planned.** Cost: the count of built understates the spec by 36, and a reader
     cannot tell "held by a lint" from "not started".
   - B. **Anchor the implementation at the deny line or the config row.** Cost: no change to
     spottor, but an anchor that says "implemented here" points at a config line, which bends what
     an implementation anchor means.
   - C. **A third state, "held":** a requirement whose statement is a prohibition and whose anchors
     are all enforcers is counted apart from built and planned. Cost: a rule in the anchor checks,
     a word in the dictionary, and the views and counts learn a third state.

   **Suggested:** C. It says what is true: nothing is built, and the rule holds. **Why you:** it is
   part of what "done" means for a requirement, which is yours (ANCHOR-Q002).

3. **Whether a first anchor makes a context due for review.**
   R005 (context-due) fires when a requirement's anchored code changes after its context was
   written. It also fired on all 36 DEV requirements when they were first anchored, though no code
   changed: the anchors were new. The agent marked each context reviewed by hand.

   **Question:** should a first anchor count as "anchored code changed"?
   - A. **Yes, as now.** Cost: every requirement written before its code is anchored asks for one
     review it rarely needs.
   - B. **No:** a context is due only when code it was already anchored to changes. Cost: a context
     written before the code is never compared with that code unless someone reads it.

   **Suggested:** A. The first anchor is when a context written ahead of the code meets the code,
   which is when it most often turns out wrong; one review per requirement is cheap.
   **Why you:** it sets how much review a spec written before its code costs you.

**Answers (nikessel, 2026-12-07, in chat):**

1. Not answered yet.
2. **C:** a third state, "held".
3. **B:** no. When code is first anchored, the person anchoring it has just read it against the
   requirement, so the anchor itself is the review. The first anchor marks the context current;
   later changes to the anchored code make it due as before.

## For nikessel to decide: principles (batch 14)

nikessel's proposal (2026-12-07, in chat): the development practices behind the lints, and the ways
spottor phrases needs and requirements, are held as decisions, but they are not really decisions.
They are principles, which requirements, guards and decisions cite, and which are grounded in
research. The agent agrees, and puts the shape to nikessel here.

**What tells them apart.** A decision answers one question once: it weighs options, turns some
down, and its reason is the trade-off. A principle is a rule followed again and again: it turns
nothing particular down, and its reason is its grounding (research, sources, experience).
DEV-D004 "parse, don't validate" is a principle written as a decision. Its option `validate` is
there only to fill the decision's shape. Many rules have no item at all: why a need is phrased as
it is (LANG-D011 holds the shape spottor checks, not why it is a good shape), why a requirement
names one response to one trigger, and "state what the product does, not what it avoids" (triage
T18).

**How the items would link** (arrows read as the label says):

```text
report / assumption --grounds--> principle
principle --is cited by--> requirement --is anchored at--> lint row, fixture
principle --is a reason for--> decision            (e.g. a LANG decision on what spottor checks)
principle --is cited by--> guard of a non-goal
```

A principle cites only its grounds (reports, assumptions and terms), never the items that apply it.
The chain DEV uses becomes: a practice is a principle; each rule a lint checks under it is a
requirement that cites the principle. This replaces MODEL-D044 ("a practice is a decision").

1. **Whether a principle is a kind of item.**

   **Question:** how does the spec hold a rule followed again and again?
   - A. **A new kind, principle** (ids like `DEV-P004`): a statement, a context, and grounds; no
     options and no ruling. Cost: a format change (0.2.0 to 0.3.0); the model, `new`/`amend`, the
     link checks, a dictionary word and the views learn a thirteenth kind (MODEL-D001 is amended).
   - B. **A decision marked standing:** a flag on a decision, and the views show it apart. Cost:
     little to build, but the shape stays wrong: options nobody weighed, and a ruling where grounds
     belong.
   - C. **As today** (MODEL-D044). Cost: the rules behind how a spec is written stay unnamed and
     cannot be cited; the DEV decisions keep their filler options.

   **Suggested:** A. **Why you:** it adds a kind of item to the model every spec author learns.

2. **Who may cite a principle.**

   **Question:** which kinds may cite a principle?
   - A. **Requirements, guards and decisions.** Cost: a need that follows a principle (say, "needs
     name a group of users") cannot say so; the guide rule says it instead.
   - B. **Those, and needs.** Cost: a need comes from a stakeholder, not from a principle; a
     citation there mixes why the need exists with how it is written.

   **Suggested:** A. How a need is written is a rule of the guide, which a principle grounds; what
   the need asks comes from its users. **Why you:** it sets what a citation on a need means.

3. **Where a principle sits, and what it applies to.**

   **Question:** how does a principle say whether it is about writing specs or writing code?
   - A. **By its area:** code principles in DEV, spec-writing principles in LANG or GUIDE, and
     principles for both in the spec as a whole (as decisions may, MODEL-D016). Cost: none new;
     a reader learns the scope from the area.
   - B. **A scope field** (`spec`, `code`, or both). Cost: a field and its check; it says again
     what the area already says.

   **Suggested:** A. **Why you:** it sets where your principles live.

4. **What moves now.**

   **Question:** which items become principles when the kind is built?
   - A. **The DEV practices only:** DEV-D004 to D015 retire into DEV-P principles and their
     requirements cite those instead. DEV-D001 to D003 (where lints live, where they run, how one is
     set aside) stay decisions. Cost: the authoring principles stay unnamed for now.
   - B. **The DEV practices, and the authoring principles:** as A, plus new principles drawn from
     the research reports (how a need is phrased, how a requirement is phrased, saying what the
     product does). The LANG and GUIDE decisions stay, and cite them as reasons. Cost: about 8 to
     12 new items to write and ground, which needs the reports read again.
   - C. **A full sweep** of all decisions for any that are really principles. Cost: the most
     work, and every decision of yours moved needs your review.

   **Suggested:** B. It names the principles that prompted the idea, and leaves the other
   decisions alone until one is found to be a principle. **Why you:** it decides which of your
   rulings change shape.

## For nikessel to decide: the command tree (batch 15)

Batch 5 answered CLI-D003 with groups: the groups follow the concepts of the model, subgroups where
a group holds many commands, and the modules of `src/cli` follow the same tree. The agent proposes
the tree here before building it. This is a proposal, not a decision.

**Today** (code/spottor 7cb22b9): 27 top-level commands, flat. Five take subcommands already:
`new` (13 kinds), `amend` (`item`, `area`, `spec`), `term`, `word` and `release`.

**Proposed tree** (left: the command as typed; right: the command it replaces today):

```text
spottor init                                 init
spottor check                                check
spottor show ID...                           show
spottor which PATH[:LINE]                    which
spottor guide [NAME]                         guide

spottor spec   new DIR                       new spec
               amend                         amend spec
               fmt                           fmt
               render                        render
spottor area   new CODE                      new area
               amend CODE                    amend area
spottor item   new KIND                      new requirement, new decision, ... (11 kinds)
               amend ID                      amend item
               status ID STATE               status
               review ID                     review
               move ID TO                    move
               link     add | remove         link, unlink
               context  write | current      context
                        options              options
spottor anchor add ID                        anchor (without --reviewed)
               review ID                     anchor --reviewed
               parser allow EXT              allow-parser
spottor words  term add | ...                term
               word add | remove             word
               lint TEXT                     lint-text
spottor point  defer ID                      defer
               fire EVENT                    fire
spottor release record | plan | unplan | answer      release
spottor activity on | off                    active
                 stats on-behalf | active    stats
```

`new need`, `new group`, `new non-goal`, `new dimension` and `new check-in` are spec-wide kinds;
they go under `item new` with the rest (the area flag is refused for them, as today). The module
tree follows: `src/cli/commands/item/{new,amend,status,...}.rs`, `src/cli/commands/anchor/...`.

1. **What stays at the top.**

   **Question:** which commands sit outside every group?
   - A. **None:** every command is in a group (`spottor spec check`, `spottor item show`). Cost:
     the commands run most often, by agents and hooks, get one word longer; `check` in a hook
     reads `spottor spec check`.
   - B. **The daily ones that read:** `init`, `check`, `show`, `which` and `guide` stay at the
     top, everything that writes sits in a group. Cost: five exceptions to the tree to learn; the
     rule for them is "reads, and is used every day".
   - C. **Groups only in `--help`:** keep the 27 flat commands and print them under group
     headings. Cost: the modules cannot follow a tree the commands do not have; `--help` stays
     long.

   **Suggested:** B. Hooks and agents call `check`, `show` and `which` most, and none of them
   belongs to one concept more than another. **Why you:** it is the first thing anyone types.

2. **How the items are cut.**

   **Question:** what does the group for items look like?
   - A. **One `item` group** with the acts as commands (`item new requirement`, `item status`),
     and two subgroups for links and context. Cost: `item` holds 8 entries, the biggest group.
   - B. **A group per kind** (`spottor requirement new`, `spottor decision status`), as `gh pr
     create`. Cost: 13 groups that repeat the same acts; an act that works on any kind (`status`,
     `link`) is written 13 times or picks one group arbitrarily.
   - C. **Split by what the act does:** `item` (new, amend, move), `lifecycle` (status, review),
     `link`, `context`. Cost: four groups where an author thinks of one thing, the item.

   **Suggested:** A. An act is the same for every kind, and the model names the thing it acts on
   an item. **Why you:** it sets the shape of the commands used most.

3. **Where deferring and events go.**

   **Question:** where do `defer` (an act waits until a point) and `fire` (a named event, a kind
   of point, happened) sit?
   - A. **A `point` group** holding both, as above. Cost: a group of two.
   - B. **`item defer`, and `fire` under `release`**, since a release is the other point that
     brings deferred acts back. Cost: `fire` names an event, not a release, so it reads oddly
     there; `defer` also defers an area's act, which `item` does not cover.
   - C. **`item defer` and `area defer`, and `fire` at the top.** Cost: `fire` is a sixth
     exception to the rule of question 1.

   **Suggested:** A. The two are the two ends of one concept, and a reader looking for when
   something comes back finds both. **Why you:** it names a group after a word of the model.

4. **The name of the language group.**

   **Question:** what is the group for the dictionary, the plain vocabulary and the lint of a
   text called?
   - A. **`words`.** Cost: "words" is also the name of the plain vocabulary's own entries
     (`words word add` reads twice).
   - B. **`language`**, the name of the area (LANG). Cost: longer to type.
   - C. **`lang`.** Cost: an abbreviation, which the commands avoid elsewhere.

   **Suggested:** B, so the command reads `spottor language word add`. **Why you:** it is a
   name you will type.
