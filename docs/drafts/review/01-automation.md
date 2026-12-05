# Automation: the decisions the agent was least sure of

These six briefs cover how spottor records how much the agent decided: how code carries its mode,
how risk is structured, the way to disagree and check-ins, the rungs of the mode ladder, what
carries a mode, and the report on what each mode later cost. nikessel handed the automation session
(session 8) to the agent on the evening of 2026-11-25, before answering it, and the agent took all
six that night. The least sure come first.

## RV-AUTO-D009. How code records the mode it was written at
- about: AUTO-D009, AUTO-R011
- group: decision
- confidence: low
- lock-in: costly
- risk: high

### Context
A **mode** says how much the agent decided in a piece of work. It is a **rung** on a ladder:
`facts_only` (every idea is the human's), `options` (the agent lays out options, the human picks),
`recommend` (the same, with the agent's pick), `autonomous` (the agent decides), or `unknown:WHY`.
Spec items carry modes (another brief decides the grain). This brief asks how the *code* carries
one.

An **anchor** links a requirement to the code that implements or enforces it: a selector such as
`src/cli/check.rs::run` with a hash of that code, stored in the requirement's file. A requirement
is **built** once it has an implementation anchor. Spec ids may not be written in source files
(ANCHOR-D007), so any mode record lives in the spec or in git, not in comments.

Why it matters: F45 asks for "an honest record of how much of each item and each piece of code the
agent decided", so the rungs can later be compared by what they cost: how much code written at
`autonomous` was rewritten, against code written with the human closer. The comparison is only as
fine as the record. A coarse record blurs the numbers; a fine one has to be kept right on every
change.

The hard case is mixed authorship. Say the agent alone builds requirement CLI-R005 in
`src/cli/check.rs::run`. A week later nikessel rewrites its error message by hand and fixes an
off-by-one in a line the same anchor covers. What mode does that code have now? When the function
is rewritten next month, whose work caused the rewrite?

Git's author field does not answer it. In spottor's repository, 148 of the last 200 commits name
`nikessel` as author and carry a `Co-Authored-By: Claude Opus 5.5` trailer that Claude Code adds:
the trailer says an agent took part, not at which rung.

toulmin 0.6.0 held one `code_mode` per requirement, required when a requirement was marked
implemented, under a separate code ceiling per area. The outside tool git-ai records, per line,
which lines an agent wrote, in git notes, and offers an agent-aware `blame`.

### Question
At what grain should spottor record the mode that a requirement's code was written at?

### Options
- **A. One mode per requirement.** Anchoring the code records one code mode on the requirement:
  the write's mode, unless `--code-mode` names another. The developer types
  `spottor anchor CLI-R005 --impl src/cli/check.rs::run --code-mode autonomous`; the reviewer sees
  "code mode: autonomous" on the requirement's page. In the mixed case, whoever anchors last picks
  one value (the higher rung, or `unknown:mixed`). **Gain:** one field and one flag; no git
  machinery; easy to show in a view and to total per rung. **Cost:** coarse: mixed code gets one
  label, a later hand edit changes nothing unless someone anchors again, and churn can only be
  measured per requirement (its anchors drifting), not per line.
- **B. One mode per anchor.** Each anchor holds its own mode beside its selector and hash; each
  `--impl` takes its own mode, so `run` can be `autonomous` and a helper `facts_only`. The
  requirement's mode is computed from its anchors (the highest, or a share). The reviewer sees a
  mode next to each anchored function, and when an anchor drifts and is reviewed, its mode is
  stated again. **Gain:** finer than A with no git machinery; it rides on the anchor's hash, so a
  change to that code is already noticed. **Cost:** more to type on every anchor; one function
  anchored by two requirements can get two modes; edits inside one function still share one label;
  every requirement file changes shape.
- **C. A trailer on each commit, read through blame.** Each commit carries a line such as
  `Spottor-Mode: recommend:human_first` (a commit hook can fill in the default). spottor runs
  `git blame` over the lines each anchor covers and shows the requirement's mix ("70% autonomous,
  30% facts_only"); the reviewer sees the mode of each line. **Gain:** follows code as git does,
  line by line; the mixed case is exact; churn per rung comes from git history, which is what F45
  asks for. **Cost:** costly to build and slow on big histories; squash merges and rebases must
  keep the trailers; a commit that mixes rungs must be split; commits made without the hook have
  no mode.
- **D. Line attribution from the agent's own hooks.** As git-ai does: after each edit, a hook in
  the agent's harness marks the lines the agent wrote; at commit, a git note maps line ranges to
  the agent and its session; spottor reads the notes, and the rung from the session's setting.
  Lines no note claims are the human's. The developer types nothing. **Gain:** a commit that mixes
  human and agent lines is split correctly, with no discipline needed. **Cost:** needs a hook in
  every agent and an outside format; git does not push or fetch notes unless configured, and
  history rewrites must carry them; a note says agent or human, so the rung must still come from
  elsewhere.

### Chosen
- chosen: A
spottor records one `code_mode` per requirement. `spottor anchor` sets it whenever an
implementation anchor is added: the mode `--code-mode` names, else the write's `--mode`, else the
setup's default for requirements. It is refused above the requirement's own ceiling; unlike 0.6.0
there is no separate code ceiling. A requirement not yet built holds `unknown: not built yet`; all
138 requirements of this spec hold `autonomous`. In session 8 the agent answered C, with low
confidence, because it follows F45 best; during the build it switched to A on the coordinator's
advice, since C was costly to build and the least sure answer. Two facts to weigh: the cost report
(`stats modes`) does not read the code mode at all, so F45's code side is not measured yet under
any option; and the review pass found that removing a requirement's last implementation anchor
keeps its old mode. Moving to B means a new field on every anchor in 138 requirement files and in
the anchor command; C or D means a new module that reads git, a trailer or notes format, and a
check against the speed requirement (VIEW-R009).
- code: `src/auto/code_mode.rs::record_code_mode`, `src/auto/code_mode.rs::CodeModeArg`, `src/cli/commands/anchor.rs`
- tests: `tests/auto.rs::the_code_mode_is_recorded_and_held_to_the_ceiling`, `tests/anchor.rs::anchoring_an_implementation_records_the_code_mode`

## RV-AUTO-D012. How risk is layered and what it changes
- about: AUTO-D012, AUTO-R006
- group: decision
- confidence: low
- lock-in: cheap
- risk: medium

### Context
**Risk** says what a mistake in a part costs, in four words: `low`, `medium`, `high`, `critical`.
A **ceiling** is the highest rung a write may take, that is, how much the agent may decide on its
own; the autonomy setup sets ceilings for the spec, an area and a kind of item, and the strictest
one holds. A **risk binding** maps risk words to ceilings, for example
`{"high": "recommend", "critical": "options"}`: a write to a high-risk item may go no higher than
`recommend`.

nikessel asked in F6 that risk nest: "A spec has a criticality set by its industry: avionics
against a browser's styling. An area's risk is relative to its spec. A requirement's risk is
relative to its area." And: "Even a low-risk part of an avionics spec weighs more than the
highest-risk part of a browser app." In session 2 (batch 10) nikessel set MODEL and REVIEW to `low`
because "a development tool's risk is relative to its use".

The tension: if the words are relative, a `low` requirement in an avionics spec and a `low` one in
a to-do app look the same to the tool. Something has to carry the difference: the spec's
**criticality** (a level and one sentence on what a failure costs), a binding the human writes per
spec, or nothing.

Scenario: a team starts a spec for brake-controller firmware with criticality `critical`, and sets
its areas to `medium` relative to that. Under one design the agent may still write autonomously
wherever the setup allows, until someone also writes a strict binding; under another, the
criticality alone lowers every ceiling.

What it touches: the autonomy setup and its ceilings, the report of items written above a ceiling
that was lowered later, and F35 (robustness at git's bar, "weighed by risk"). Risk sits on the
spec, on each area and on each requirement; other kinds carry none.

toulmin 0.6.0 had absolute words ("high" meant a mistake costs users or data), risk on areas and
requirements (a requirement could take its area's), a binding that was off by default, and no
criticality. Safety standards fix levels across projects instead: DO-178C's levels A to E and
ISO 26262's ASILs mean the same everywhere, and each level sets which activities are required.

### Question
How should risk be layered across spec, area and item, and what should it change by itself?

### Options
- **A. One flat risk per item.** Absolute words, as in 0.6.0 ("high: a mistake costs users or
  data"), on areas and requirements, a requirement taking its area's unless it names its own; no
  criticality; the binding maps words to ceilings. **Gain:** one scale to learn; a word means the
  same in every spec, so numbers compare across projects. **Cost:** drops F6's nesting: the brake
  team marks nearly everything `high` or `critical`, and the words stop telling the parts of one
  spec apart.
- **B. Nested; risk sets ceilings only.** The spec states its criticality; area risk is relative
  to the spec, item risk to its area. Area and item risk lower ceilings through the binding. The
  criticality is recorded and shown, and changes nothing by itself: a critical spec gets strict
  ceilings only if someone writes a strict binding. **Gain:** matches F6; the tool acts only where
  it can act precisely (the ceiling); easy to change later. **Cost:** the criticality is words only;
  the brake team that forgets the binding gets the same freedom as a to-do app.
- **C. Nested, and the criticality acts too.** As B, but the criticality shifts the binding: each
  level of criticality lowers every risk-based ceiling by one rung, or picks a stricter default
  binding. **Gain:** F6's "weighs more" becomes mechanical, and a forgotten binding is no longer
  silent. **Cost:** a rule for combining two relative scales must be invented and learned; the
  agent's limit depends on a setting far from the item, so a refusal is harder to predict.
- **D. Nested, and risk also sets how strict other checks are.** As B or C, and higher risk also
  tightens the rest: diagnostics that warn at low risk refuse at high, reviews come back sooner,
  stronger enforcers are required, as the safety standards tie activities to levels. **Gain:**
  effort follows the stakes across the whole tool, not only the agent's freedom. **Cost:** a check
  that is right is right at any risk, so per-risk levels invite turning real errors into warnings;
  overlaps F42's per-check levels; much more to specify and test.

### Chosen
- chosen: B
`spec.json` holds `criticality` (a level and a sentence on cost) and an optional `risk_binding`
from risk to rung; areas and requirements carry a risk. A write's ceiling is the strictest of the
setup's layers and of the binding applied to the area's risk and to the requirement's own risk.
The criticality changes nothing mechanically. The agent rejected D because a check is either right
or wrong at any risk. It was least sure whether the criticality should act by itself (C), and
whether three levels are more than nikessel wants (A). The draft (SG-AUTO-05) also had higher risk
bring agent-written items back for review sooner; the decision dropped that, and nothing builds
it. No command sets `risk_binding` (it is a hand edit in `spec.json`), and this spec sets none, so
risk caps nothing here. Changing is cheap: the ceiling is one function and the fields are optional.
- code: `src/auto/ceiling.rs::limits`, `src/model/setup.rs`
- tests: `tests/auto.rs::the_risk_of_the_item_and_of_its_area_lower_the_ceiling`, `src/model/setup.rs::tests::the_strictest_ceiling_and_the_nearest_default_hold`

## RV-AUTO-D014. How the way to disagree and check-ins are held
- about: AUTO-D014, AUTO-R018, AUTO-R019, GUIDE-R005
- group: decision
- confidence: low
- lock-in: cheap
- risk: low

### Context
Two of nikessel's wishes from session 0 about how the agent works with the human.

**The way to disagree** (F4). In every mode, the agent raises a suspected error at once. What
varies is how: **direct** (the agent says what is wrong and why) or **guided** (it says something
is wrong, gives the facts, and lets the human find it), with an exception where finding it alone
"would teach little". nikessel set this project to guided and left open "whether the tool records
the setting in its types".

**Check-ins** (F5). A **check-in** is a session in which the human says from memory what was built
and why, and the agent gives facts but not answers. F5: how often is a setting; "higher autonomy
warrants more check-ins"; "possibly enforced, as a setting. The tool could warn or remind the agent
how much work has been done at a given level since the last check-in." For this project, the agent
picks when, "after a substantial amount of work".

This project has run both by hand. After session 2's batch 7, nikessel answered five questions on
the item model from memory; on one wrong reason the agent gave facts, not the answer, and nikessel
got it right on the second try. The only record is an options file the agent wrote.

F7 sets the test for where a rule lives: in the tool "when it can be enforced, or when the audit
trail is wanted"; otherwise in the guide, as prose.

What it touches: the method guide (the text an agent reads before working), the activity log (a
file in the spec that records when the human was active), and F42's levels per check (allow, warn
or deny). A strict push gate (`check --deny-warnings`) fails on any warning, so anything that
warns can block a push.

Scenario: the agent writes 60 items at `autonomous` overnight. Next morning, should spottor say a
check-in is due, warn and fail the push gate, or say nothing and leave it to the guide?

toulmin 0.6.0 had neither.

### Question
How should spottor hold the way the agent disagrees and the check-ins on what was built?

### Options
- **A. Guide only.** Both are prose in the method guide and the agent's instructions: the human
  tells the agent "guided" and "check in after big chunks of work". spottor records nothing and
  reminds of nothing. **Gain:** no code and no settings; fits F7 for things the human tunes by the
  hour; nothing can block a push. **Cost:** no trail of when check-ins happened; the cadence rests
  on the agent's memory, which a cleared context loses; F45 cannot relate check-ins to later
  changes.
- **B. A setting, a log, and a lint.** `[guide] disagree = "guided"` in `spottor.toml` picks the
  text the guide prints; `spottor checkin` logs each check-in; a check-in that is due is a
  diagnostic whose level the configuration sets, as F42 asks: warn by default, deny to make the
  gate refuse, allow to silence it. **Gain:** one scheme for every "warn or refuse" rule; a team
  that wants check-ins enforced can have it. **Cost:** at warn, a night of autonomous work fails a
  strict push gate until a check-in is held or logged, and logging one without holding it is easy.
- **C. A setting, a log, and a note.** As B for the setting and the log, but the reminder is a
  plain note, never a diagnostic: once the writes above `recommend` since the last check-in reach a
  number in the configuration (off unless set), each write prints a line suggesting one.
  **Gain:** the trail is kept and the reminder never blocks work. **Cost:** easy to ignore; a
  project gets no reminder until it sets the number; a count of writes is a rough measure of
  "substantial work".
- **D. A check-in as a spec item.** The way to disagree is a setting as in B; each check-in is a
  report in the spec holding the questions, the human's answers and what they missed, linked to
  the items it covered, so a reminder can name the items no check-in has covered. **Gain:** the
  trail shows what the human understood, not only when; F45 can relate it to later changes.
  **Cost:** heaviest to write each time; more items; it fixes the shape of a conversation that F7
  treats as a judgement of the moment.

### Chosen
- chosen: C
`[guide] disagree` (`direct` or `guided`, default `direct`) picks which text `spottor guide method`
prints; it is not recorded on writes. `spottor checkin` logs a check-in in the activity log with
its author, its time and the number of writes above `recommend` so far. If `[activity]
checkin_after` is set, each write prints a note once the writes above `recommend` since the last
check-in reach it. The agent's reasons: a check-in leaves a trail worth keeping, and the way to
disagree is a way of working, not a fact about a write. It rejected a warning because a warning
blocks a push under a strict gate. It was least sure whether nikessel wants a reminder at all, and
the count was a guess. This repository's `spottor.toml` sets neither key, so its guide prints
`direct` although F4 set this project to guided, and no reminder fires. Changing is cheap: two
configuration keys and one note.
- code: `src/auto/activity.rs::checkin`, `src/cli/commands/checkin.rs::run`, `src/auto/mod.rs::<TxState>::checked`, `src/auto/activity.rs::since_checkin`, `src/guide/mod.rs::disagree_of`, `src/guide/mod.rs::method`
- tests: `tests/auto_cli.rs::a_checkin_is_recorded_in_the_log`, `tests/auto_cli.rs::a_reminder_comes_after_the_configured_writes_above_recommend`, `tests/guide.rs::the_method_guide_prints_the_way_to_disagree_the_configuration_sets`

## RV-AUTO-D007. The rungs of the mode ladder
- about: AUTO-D007, AUTO-R004, AUTO-R005
- group: decision
- confidence: medium
- lock-in: costly
- risk: high

### Context
A **mode** records how much the agent decided in a piece of work. The **rungs** are its possible
values, ordered from least to most agent decision. A **ceiling** is the highest rung allowed, set
for the spec, an area or a kind of item; a write above it is refused. The set of rungs is the
vocabulary every later count uses: the comparison of what each rung later cost (F45), the count of
agent-led work that prompts a check-in, and the rule that work below full autonomy needs the human
present (F46).

toulmin 0.6.0 had five rungs: `facts_only`, `options:ORDER`, `recommend:ORDER`, `autonomous` and
`unknown:WHY`, where ORDER is `agent_first` or `human_first` (who gives a view first). nikessel
worked on this ladder for two sessions and changed the meaning of one rung (F3): at `facts_only`
every idea with an effect is the human's, but the agent may clean up the wording and still raises a
suspected error (F4). Where `options` stops paying off is settled as guidance (F25), not a rung.

The open part is what the ladder leaves out. This project already has kinds of authorship the five
rungs blur: answers nikessel gave first (sessions 1 and 2), drafts the agent wrote and nikessel
ruled, items triaged for the agent to write alone, targets nikessel asked the agent to decide
(SG-VIEW-04), and a whole night handed over (2026-11-25). "The human handed this one over" is not
"the setup allowed the agent, and the human never saw it", and F45 may want the two apart. Session
1 named the worry the middle rungs exist for: developers who "click the recommended option without
thinking it through".

Changing the rungs later means rewriting the mode of every recorded piece of work, or living with
two vocabularies in the history.

Comparable schemes: Sheridan and Verplank's ten levels of automation (1978) are one ladder;
Parasuraman, Sheridan and Wickens (2000) give each of four stages (gathering information, analysing
it, choosing, acting) its own level, which is the idea behind two axes; the SAE levels of driving
automation, 0 to 5, are a short ladder.

Where `unknown` ranks against a ceiling is a separate question.

### Question
Which rungs should a mode be made of?

### Options
- **A. 0.6.0's five rungs and two orders, with F3's `facts_only`.** `facts_only`,
  `options:agent_first|human_first`, `recommend:agent_first|human_first`, `autonomous`,
  `unknown:WHY`. That a human handed a choice over is not a rung; it belongs with attribution (who
  wrote and for whom), if that is recorded. **Gain:** known, and tested over two sessions; few,
  stable categories keep F45's counts large enough to compare. **Cost:** a handed-over choice and
  an unseen autonomous one share `autonomous` in every count and ceiling unless attribution splits
  them; the orders double two rungs.
- **B. A, plus a `delegated` rung between `recommend` and `autonomous`.** The human saw the
  question and asked the agent to decide it. **Gain:** the overnight work and SG-VIEW-04 read
  apart from autonomy the setup merely allowed, in every count; a ceiling can allow `delegated` and
  refuse `autonomous`. **Cost:** one more rung to learn; "delegated" says who asked, not how much
  the agent decided, so it mixes two questions on one scale; the counts split thinner.
- **C. Two axes instead of a ladder.** One axis: whose idea it was (the human, the agent offering,
  the agent choosing). The other: when the human saw it (before it was written, after, not yet).
  The 0.6.0 names become points on the grid. **Gain:** honest about two different things;
  delegation and review after the fact both fit without new rungs. **Cost:** a ceiling on a grid
  is harder to state and check ("at most the agent offering, and only if seen before"); nine cells
  thin F45's counts; every piece of work needs two values.
- **D. Three values: decided by the human, by the agent, or unknown.** How the human was asked
  (facts, options, a recommendation, who went first) is the guide's business and is not recorded.
  **Gain:** simplest to record and count; the counts are largest. **Cost:** F45 cannot tell
  `options` from `recommend`, which is the "clicked the recommended option" question itself;
  ceilings lose their middle steps.

### Chosen
- chosen: A
A mode in spottor is a rung (`facts_only`, `options`, `recommend`, `autonomous`) with its order
where it has one, or `unknown:WHY`. Delegation is recorded on the author of each write
(`delegation: delegated` or `kept`), not as a rung. The agent's reasons: the ladder carried two
sessions without strain, a study of cost needs few stable rungs, two axes are more to learn with no
case yet needing them, and who asked belongs to the author. It was medium sure, least sure that
nikessel wants no `delegated` rung, since the whole night was delegated. The review pass left a
ruling open here: an `unknown` mode ranks above every ceiling below `autonomous`, so it is refused
wherever a ceiling applies; the alternative is to refuse `unknown` for new writes and keep it only
for history. Changing the rungs is costly: every write in every item file (about 300 items here)
stores a mode, and the parser, the ceilings, the check-in count and the cost report all read it.
- code: `src/model/history.rs`, `src/auto/ceiling.rs::<Limits>::mode_of`, `src/model/setup.rs::<AutonomySetup>::resolve`, `src/auto/ceiling.rs::<Limits>::is_above`, `src/model/history.rs::<Mode>::is_above`, `src/write/mod.rs::record`
- tests: `tests/auto_cli.rs::a_write_above_the_ceiling_is_refused_and_nothing_is_written`, `tests/auto_cli.rs::a_write_of_unknown_mode_under_a_lower_ceiling_is_a_warning_the_levels_can_refuse`, `tests/auto.rs::a_write_naming_no_mode_records_the_default_of_its_kind`

## RV-AUTO-D008. What carries a mode, and who is recorded beside it
- about: AUTO-D008, AUTO-R001, AUTO-R002, AUTO-R003
- group: decision
- confidence: medium
- lock-in: costly
- risk: high

### Context
A **mode** is the rung of agent decision a piece of work was done at, from `facts_only` to
`autonomous`. A **write** is one change spottor makes to a spec: creating an item, amending its
wording, a status change, a link, a review, a deferral, a change to the autonomy setup.

The question is where the mode is stored, and what is stored beside it. Two findings press on it.

F45: compare the rungs "by what they cost later: how much of what was written at a higher level had
to be revised or deleted". That needs the mode an item was first written at, even after a later
edit at another mode. And some acts are choices of their own: a review that says "still holds", or
a deferral, can be done by the agent alone on an item the human wrote.

F47: every kind of item carries a mode, and "attribution (who wrote it) is wanted too, or the mode
alone". One human will run several agents and models over time, and a choice the human handed over
is not one the setup merely allowed.

Scenario: nikessel writes a need at `options:human_first`. A month later an agent (claude, model
claude-opus-5-5) rewords it at `autonomous` while nikessel is away, and later reviews it. With one
mode per item, the need now reads `autonomous` and its origin is gone. With a record per write, it
holds three entries.

This spec has about 300 items so far: 83 created by nikessel at `options:human_first`, 23 by the
agent at `recommend:agent_first` with nikessel keeping the choice, and 196 by the agent at
`autonomous` on choices nikessel handed over.

toulmin 0.6.0 put a `spec_mode` and a `code_mode` on requirements only, each the latest
declaration; git kept older versions without their modes. For comparison, git records an author
and a committer per commit, Claude Code adds a `Co-Authored-By` trailer, and git-ai records per
line the agent, its model and the human it ran for.

How code carries its mode is a separate brief.

### Question
What should carry a mode, and who should be recorded beside it?

### Options
- **A. One mode per item.** Each item holds the mode of its latest declaration, as 0.6.0 did for
  requirements, now on every kind; who wrote it is read from git. **Gain:** one field per item;
  easy to read and filter; small files. **Cost:** the next edit erases the mode the earlier version
  was written at, so F45 has nothing to compare against; a review or a deferral has no mode of its
  own.
- **B. One mode per part of an item.** The statement, the rationale, the options of a decision and
  each link carry their own mode, since the human may write the statement and the agent the
  rationale. **Gain:** says exactly who shaped which part of the item as it stands. **Cost:** many
  fields; still only the latest state of each part, so history is lost as in A; acts like a review
  have no home.
- **C. Each write records its mode; the author comes from git.** Every write appends a date, an
  act and a mode to the item's history; who made it is read from the commit. **Gain:** the full
  history of modes, so the mode of any version, and of any part (its last write), can be computed;
  small records. **Cost:** an agent's commit usually carries the human's git name (in this
  repository, nikessel's, with a trailer), so agents and models cannot be told apart, and nothing
  says whether the human handed the choice over.
- **D. Each write records its mode and its author in full.** As C, plus the author: a person by
  name, or an agent by name and model, the human it acted for, and whether that human handed this
  choice over. spottor fills in the person from git and the agent from the environment.
  **Gain:** F45 can separate agents, models, and handed-over choices from ones the setup allowed.
  **Cost:** the agent must name itself and its human on every write or be refused; the history
  grows with every link and review; a hand edit of the files records nothing.

### Chosen
- chosen: D
Each item, each area and the spec's setup hold a `writes` list; each entry has `date`, `act`
(created, amended, status, linked, unlinked, reviewed, deferred, moved, setup), `mode` and
`author`. A person comes from `--author` or git's `user.name`; an agent from
`SPOTTOR_AGENT=name/model`, with `--for HUMAN` required and `--delegated` marking a handed-over
choice. The mode comes from `--mode`, else the setup's default. The agent's reasons: the cost of
each mode can only be compared when each version holds the mode it was written at, and acts such as
a review hold choices of their own. In session 8 it was medium-high sure of the per-write record and
highly sure of the attribution; the decision as a whole is graded medium. The review pass left one
gap: `word add` and `word remove` change the shared vocabulary with no mode, author or ceiling.
Changing it is costly: the history in every item file and the write path of every command.
- code: `src/write/mod.rs::record`, `src/cli/env.rs::<Env>::writer`, `src/model/history.rs::Author::Agent`, `src/auto/ceiling.rs::<Limits>::mode_of`
- tests: `tests/auto_cli.rs::a_write_records_its_mode_and_its_author`, `tests/transaction.rs::a_write_records_date_act_mode_and_author`, `tests/auto_cli.rs::an_agent_write_records_the_human_it_wrote_for`

## RV-AUTO-D013. How spottor reports what each mode later cost
- about: AUTO-D013, AUTO-R010, AUTO-R017
- group: decision
- confidence: medium
- lock-in: costly
- risk: medium

### Context
F45 is why spottor records modes at all: "over time, one can compare the levels of autonomy by
what they cost later: how much of what was written at a higher level had to be revised or deleted,
against what was written with more human oversight." F46 adds time: spottor measures how long work
takes from the **activity log**, where the human toggles "active" on and off, not from estimates.
This project is the first test: sessions 1 and 2 had close oversight, the rest was written
autonomously and is reviewed after.

The question is how the comparison gets made. Take as given a record of the mode each item was
written at (another brief sets its grain), each item's lifecycle (retired, and why: superseded,
deleted, refuted, ...) and the activity log.

Scenario: this spec has about 300 items: 83 created at `options:human_first`, 23 at
`recommend:agent_first`, 196 at `autonomous`. None has been amended or retired yet. After
nikessel's review, the share of each group that changed is the first number F45 asks for.

What makes it hard:

- **Fairness.** The autonomous items here are later, more numerous and less reviewed so far; a raw
  share mixes the rung with age and review.
- **What counts as cost.** A rewording, a change of meaning, a retirement as superseded and one as
  refuted are different costs. Time is a cost too, but an active period is not tied to the items
  written in it.
- **Code.** F45 names "each piece of code" too, which needs the mode code was written at (another
  brief).
- **Lock-in of a definition.** A built-in report fixes what "cost" means, and people then quote its
  number; leaving it to scripts keeps it open but makes every question a small project.

toulmin 0.6.0 had `causes`, which totalled retirements by cause but tied none to a mode. git-ai's
`stats` gives the share of code an AI wrote and how much humans overrode, by tool and model. DORA's
change failure rate is a comparable "share that later needed fixing".

### Question
How should spottor turn the record of modes into a comparison of what each mode later cost?

### Options
- **A. No report.** The record sits in the item files; a question is answered by a script or `jq`
  over them when it comes up. **Gain:** no definition of cost is fixed before there is data;
  nothing to maintain. **Cost:** each question is a small project; nobody runs it routinely, so
  F45's comparison may never be looked at.
- **B. An export.** One command prints one line per write and per item's fate (item, kind, area,
  act, mode, author, date, retire cause) as JSON; the analysis happens in a notebook or a
  spreadsheet. **Gain:** spottor fixes no definition, and any question is one query away; small to
  build. **Cost:** someone still writes the analysis; there is no shared number to glance at after
  a session.
- **C. A built-in report by rung.** One command prints, per mode, the items created at it, how many
  were later amended, how many retired and by which cause, and the share changed, beside each
  human's active time. **Gain:** one command gives F45's first answer, the same way every time.
  **Cost:** a crude definition: an item counts under the mode it was created at, any amendment
  counts as a change, and active time is not split by mode.
- **D. A fuller built-in report.** As C, plus active time shared out to the rungs written in each
  period, changes weighed by kind (meaning against wording), time to first change, and code churn
  by the code's mode. **Gain:** closer to the comparison F45 and F46 describe. **Cost:** each added
  measure is a design choice made before any data exist; sharing a period among the items written
  in it is a guess; much more to build and test.

### Chosen
- chosen: C
`spottor stats modes` groups items by the mode of the write that created them and prints items,
amended, retired (by cause) and the share changed per mode; items with no creation write are
counted apart. Any later `amended` write counts, a wording-only amendment included. Below the table
it prints each human's total active time from the activity log, for the whole spec, not per rung,
though the decision's ruling says per rung (the review pass flagged AUTO-R017's "per human" as
claiming more than the decision). `stats on-behalf` and `stats active` sit beside it. The draft
(SG-AUTO-06) also wanted active time per rung and code lines per rung through commit trailers; the
build has neither, and the report does not read code modes. The agent's reasons: only a record of
each write lets the modes be compared by cost, and without a report each comparison needs a script.
It was medium sure. The report itself is one function (`costs`); the lock-in is recorded as costly
because it rests on the history of writes.
- code: `src/auto/stats.rs::costs`, `src/auto/activity.rs::active_time`, `src/cli/commands/stats.rs::run`
- tests: `tests/auto.rs::the_cost_report_totals_items_per_mode_with_the_share_changed`, `tests/auto_cli.rs::the_reports_list_on_behalf_decisions_modes_and_active_time`, `tests/auto.rs::active_time_is_totalled_per_human`
