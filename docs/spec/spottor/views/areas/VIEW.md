# VIEW: Views

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

The markdown views of a spec that a person reads, and how soon and how stable the output is.

- **Risk:** low
- **May depend on:** [ANCHOR](../areas/ANCHOR.md) Governed content, [AUTO](../areas/AUTO.md) Automation, [LANG](../areas/LANG.md) Controlled language, [MODEL](../areas/MODEL.md) Item model, [PARSE](../areas/PARSE.md) Parsers, [REVIEW](../areas/REVIEW.md) Review, [STORE](../areas/STORE.md) Storage
- **Autonomy:** default autonomous, ceiling autonomous

## Conditions

| dimension | answer |
|---|---|
| [DIM-001](../needs.md#dim-001) Runs cut short | excluded: The area STORE handles this dimension for this area. |
| [DIM-002](../needs.md#dim-002) Concurrent runs | excluded: The area STORE handles this dimension for this area. |
| [DIM-003](../needs.md#dim-003) Malformed files | excluded: The area STORE handles this dimension for this area. |

## Requirements

### <a id="view-r001"></a>VIEW-R001 A view of each area

> spottor SHALL write a markdown view of each area.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-029](../needs.md#need-029) A person reads the whole spec
- **Cites:** [VIEW-D002](../areas/VIEW.md#view-d002) In what form a person reads a spec; [VIEW-D004](../areas/VIEW.md#view-d004) Which pages the views are made of
- **Terms:** `spottor`, `view`
- **Implemented in:** `src/view/pages.rs::area` (before:autonomous)
- **Enforced in:** test: `tests/view.rs::a_page_is_written_for_each_area` (before:autonomous)

**Summary.**

A person reads a spec one area at a time, so each area gets a page holding its items in full (NEED-029).

**Overview.**

`views/areas/CODE.md` holds the area's purpose, risk, dependencies and conditions, then its requirements, decisions, questions, assumptions, spikes and reports, each with its links both ways and every level of its context (VIEW-R013), and a list of its retired items. The spec-wide kinds (groups, needs, non-goals, dimensions, reports of no area) go on `views/needs.md` instead.

- **Refers to:** [NEED-029](../needs.md#need-029) A person reads the whole spec; [VIEW-R013](../areas/VIEW.md#view-r013) Every level in the views

### <a id="view-r002"></a>VIEW-R002 An index of each spec

> spottor SHALL write a markdown index of each spec with its counts.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-029](../needs.md#need-029) A person reads the whole spec
- **Cites:** [VIEW-D004](../areas/VIEW.md#view-d004) Which pages the views are made of
- **Terms:** `spec`, `spottor`
- **Implemented in:** `src/view/pages.rs::index` (before:autonomous)
- **Enforced in:** test: `tests/view.rs::the_index_counts_each_kind_by_state` (before:autonomous)

**Summary.**

A reader needs a way in: what the spec holds, how far along it is, and what needs attention.

**Overview.**

`views/index.md` opens with what needs attention (decisions taken for a human, least sure first, and what comes back when), then a table counting each kind by state (proposed, active, later, retired), the areas with their purpose and counts, and links to the other views. The counts are what the statement names; the rest the requirement leaves to the page.

### <a id="view-r003"></a>VIEW-R003 Views in step

> IF a committed view differs from the view that spottor writes for the same spec, THEN spottor SHALL report an error.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-021](../needs.md#need-021) A spec is usable without the tool
- **Cites:** [VIEW-D003](../areas/VIEW.md#view-d003) Whether the rendered views are kept in git
- **Terms:** `spec`, `spottor`, `view`
- **Implemented in:** `src/view/step.rs::in_step` (before:autonomous), `src/cli/commands/check.rs::run` (before:autonomous), `src/write/mod.rs::<Transaction<'a,Changed>>::check` (before:autonomous)
- **Enforced in:** test: `tests/view.rs::a_committed_view_that_differs_is_an_error` (before:autonomous), test: `tests/view.rs::a_missing_view_and_a_view_of_no_area_are_errors` (before:autonomous), test: `tests/view.rs::a_write_keeps_the_views_in_step` (before:autonomous), test: `tests/view.rs::views_in_step_are_no_error` (before:autonomous)

**Summary.**

Committed views that differ from the spec mislead a reader who has no spottor, so a view out of step is an error (NEED-021).

**Overview.**

`check` reports V001 `view-out-of-step` for a page that differs from a fresh render, is missing, or names no area of the spec; `render --check` lists them. A write through spottor rewrites the pages it changes in the same transaction. A spec with no `views/` directory keeps no views at all: V002 `views-not-rendered` reports it, at `allow` by default, so committing views is a choice per spec.

**Detail.**

A hand edit to an item's JSON leaves its page behind until `spottor render` runs; the next `check` catches it. Two branches that changed one area conflict in its page; rendering after the merge resolves it.

- **Refers to:** [NEED-021](../needs.md#need-021) A spec is usable without the tool

### <a id="view-r004"></a>VIEW-R004 An id with its title

> spottor SHALL show each id in a view with the title of its item.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-029](../needs.md#need-029) A person reads the whole spec
- **Cites:** [VIEW-D004](../areas/VIEW.md#view-d004) Which pages the views are made of
- **Terms:** `id`, `spottor`, `view`
- **Implemented in:** `src/view/pages.rs::<Page<'a>>::label` (before:autonomous)
- **Enforced in:** test: `tests/view.rs::each_id_in_a_view_is_shown_with_its_title` (before:autonomous)

**Summary.**

An id alone says nothing to a reader (F32), so a view shows the title beside every id it prints.

**Overview.**

Every link field (parents, citations, grounds, a context's references) is shown as a link with the item's title, or with what became of the id: retired, moved to another id, erased, or missing. An id written inside prose (a context, a ruling, a reason, a note) is printed as written, without its title, which falls short of the statement; an open question asks how it should be shown. The test passes because its sample spec has no ids in prose.

**Detail.**

```markdown
- **Refines:** [NEED-003](../needs.md#need-003) Later, one can tell what the agent wrote
- **Rejected:** `dated`. Because: The views would change with the date, against VIEW-D005.
```

### <a id="view-r005"></a>VIEW-R005 The same views each time

> spottor SHALL write the same views from the same spec.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-029](../needs.md#need-029) A person reads the whole spec
- **Cites:** [VIEW-D005](../areas/VIEW.md#view-d005) What the output of a run may depend on
- **Terms:** `spec`, `spottor`, `view`
- **Implemented in:** `src/view/mod.rs::<Views>::of` (before:autonomous)
- **Enforced in:** test: `tests/view.rs::the_same_spec_gives_the_same_views` (before:autonomous)

**Summary.**

Committed views are checked against a fresh render (VIEW-R003), which only works if the same spec always renders to the same bytes.

**Overview.**

The views depend on the spec alone: items are listed in id order, and nothing in a page depends on the date, although VIEW-D005 would allow it as an input. The test renders twice through the library and compares the bytes, then renders through the binary and checks the result again with a date five years later.

- **Refers to:** [VIEW-R003](../areas/VIEW.md#view-r003) Views in step; [VIEW-D005](../areas/VIEW.md#view-d005) What the output of a run may depend on

### <a id="view-r006"></a>VIEW-R006 A view of the dictionary

> spottor SHALL write a view of the dictionary of each spec.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-017](../needs.md#need-017) Each statement reads one way
- **Cites:** [VIEW-D004](../areas/VIEW.md#view-d004) Which pages the views are made of
- **Terms:** `dictionary`, `spec`, `spottor`, `view`
- **Implemented in:** `src/view/pages.rs::dictionary` (before:autonomous)
- **Enforced in:** test: `tests/view.rs::the_dictionary_view_lists_the_terms_of_the_spec_and_of_each_area` (before:autonomous)

**Summary.**

A statement reads one way only if a reader can look up each term it uses (NEED-017), so the dictionary gets a page.

**Overview.**

`views/dictionary.md` lists the terms of the spec and then those of each area, each with its kind (noun, verb with its forms, ...) and its definition.

### <a id="view-r007"></a>VIEW-R007 A trace table

> spottor SHALL write a table of each requirement with its anchors.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-007](../needs.md#need-007) A reader can tell built from planned
- **Cites:** [VIEW-D004](../areas/VIEW.md#view-d004) Which pages the views are made of
- **Terms:** `anchor`, `spottor`
- **Implemented in:** `src/view/pages.rs::trace` (before:autonomous)
- **Enforced in:** test: `tests/view.rs::the_trace_table_lists_each_requirement_with_its_anchors` (before:autonomous), test: `tests/view.rs::the_trace_table_names_a_stale_link` (before:autonomous), test: `src/view/text.rs::tests::a_code_span_keeps_its_angle_brackets_and_a_lone_backtick_opens_none` (before:autonomous)

**Summary.**

A reader tells built from planned by seeing, for each requirement, what implements it and what enforces it (NEED-007).

**Overview.**

`views/trace.md` has one row per live requirement: status, enforcer classes, implementation anchors, enforcer anchors, the code mode of its anchored code, and its stale links (links whose target changed since the link was reviewed). A requirement built in part has `; not built yet: TEXT` after its implementation anchors (ANCHOR-R024). Retired requirements are left out. A code span in a cell keeps its angle brackets, which the fidelity review found escaped.

**Record.**

The code mode column came with the code records on 2026-11-26 (AUTO-D015).

- **Refers to:** [AUTO-D015](../areas/AUTO.md#auto-d015) Where the mode of code is recorded; [ANCHOR-R024](../areas/ANCHOR.md#anchor-r024) What is not built is shown

### <a id="view-r008"></a>VIEW-R008 A warm check within a second

> WHEN a warm check runs on a spec of five hundred items, spottor SHALL finish within one second.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-025](../needs.md#need-025) It is fast enough to run on every edit
- **Cites:** [VIEW-D001](../areas/VIEW.md#view-d001) How fast a check has to be
- **Terms:** `spec`, `spottor`
- **Implemented in:** `src/cli/commands/check.rs::run` (before:autonomous)
- **Enforced in:** test: `tests/speed.rs::a_warm_check_of_a_spec_of_500_items_takes_under_a_second` (before:autonomous)

**Summary.**

A check has to be fast enough to run after every write (NEED-025); VIEW-D001 sets one second for a warm check of 500 items.

**Overview.**

The test measures CPU time, spottor's and that of the git it runs, not the time on a clock: on a shared build machine, other builds pushed a 0.6 s check past the limit. A run that waits on a slow disk is not caught. It takes the best of three warm runs of `check --deny-warnings`, in whatever build the tests run, on 5 groups, 45 needs, 300 requirements and 150 decisions in ten areas. VIEW-D001's ten seconds cold has no requirement.

- **Refers to:** [VIEW-D001](../areas/VIEW.md#view-d001) How fast a check has to be

### <a id="view-r009"></a>VIEW-R009 One second on a repository of ten thousand files

> WHEN a warm check runs in a repository of ten thousand files, spottor SHALL finish within one second.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** costly
- **Enforced by:** test (A speed is a property of a run, where the compiler does not reach.)
- **Refines:** [NEED-026](../needs.md#need-026) It stays fast on a very large repository
- **Cites:** [VIEW-D001](../areas/VIEW.md#view-d001) How fast a check has to be; [VIEW-D006](../areas/VIEW.md#view-d006) Which crates spottor may depend on
- **Terms:** `spottor`
- **Implemented in:** `src/cli/commands/check.rs::run` (before:autonomous)
- **Enforced in:** test: `tests/speed.rs::a_warm_check_in_a_repository_of_10000_files_takes_under_a_second` (before:autonomous)

**Summary.**

NEED-026 asks that spottor stay fast on a repository with very many files; this sets a first bar at ten thousand.

**Overview.**

The test governs 10,000 files with git, anchors a requirement to each of 100 directories and another to one function in each, and times a warm check in CPU time. It is ignored in a normal test run and run only by name, since its time sits near the limit: 0.72 to 0.75 s in a debug build on 2026-11-27 with the index of content hashes (STORE-R018), 0.77 to 0.94 s before it. 10,000 files is the scale of VIEW-D001's ruling, not of a very large repository; nothing measures more.

**Detail.**

Draft SG-VIEW-04 set the same bar for a repository of 1,000,000 files with 2,000 anchors, and a second for write commands; neither became a requirement. VIEW-D006 limits the levers: there is no parallel hashing, and spottor reads git through the `git` program.

**Record.**

The agent wrote it overnight on 2026-11-25, since NEED-026 had no requirement. The tests review found that its test never read the 10,000 files; it was fixed to govern them, then made to run on demand on 2026-11-26.

- **Refers to:** [NEED-026](../needs.md#need-026) It stays fast on a very large repository; [VIEW-D001](../areas/VIEW.md#view-d001) How fast a check has to be; [VIEW-D006](../areas/VIEW.md#view-d006) Which crates spottor may depend on; [STORE-R018](../areas/STORE.md#store-r018) An index of content hashes

### <a id="view-r010"></a>VIEW-R010 The choice after the options

> WHILE no human has seen a decision, spottor SHALL fold its answer after its options.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-001](../needs.md#need-001) A developer can explain the product and defend it
- **Cites:** [VIEW-D007](../areas/VIEW.md#view-d007) What a decision shows first
- **Terms:** `spottor`
- **Implemented in:** `src/view/pages.rs::decision` (before:autonomous)
- **Enforced in:** test: `tests/context.rs::a_decision_no_human_saw_shows_its_answer_after_its_options` (before:autonomous)

**Summary.**

A reader of a decision nobody checked weighs its options before meeting its choice (VIEW-D007).

**Overview.**

The answer is the ruling, the chosen option and why, the rejected options and why, the grade of a decision taken for a human, and the reviews. On an area page it sits in a closed `<details>` block after the options; `show` prints it after the options under "The choice, which no human has seen yet". Outside the decision's own entry the answer still shows: `views/decisions.md` lists every ruling and chosen option in a table.

### <a id="view-r011"></a>VIEW-R011 A decision shown blind

> WHEN asked to show a decision blind, spottor SHALL leave out its choice.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-001](../needs.md#need-001) A developer can explain the product and defend it
- **Cites:** [VIEW-D007](../areas/VIEW.md#view-d007) What a decision shows first
- **Terms:** `spottor`
- **Implemented in:** `src/view/show.rs::show` (before:autonomous), `src/view/show.rs::cut` (before:autonomous)
- **Enforced in:** test: `tests/context.rs::a_decision_shown_blind_leaves_out_its_choice` (before:autonomous)

**Summary.**

An agent bringing a decision to a person, or a viewer, asks for it without the answer, so the person judges the options first.

**Overview.**

`spottor show ID --blind` leaves out the ruling, the chosen option, the rejected reasons and the reviews, and in JSON also `on_behalf`. The title, the context, the question, the options, the writes and when it comes back stay. On any other kind `--blind` changes nothing.

### <a id="view-r012"></a>VIEW-R012 Shown to a level

> WHEN asked to show an item to a level, spottor SHALL print its context up to that level.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-027](../needs.md#need-027) It does not flood its caller
- **Cites:** [VIEW-D008](../areas/VIEW.md#view-d008) How deep a context is shown, and who picks
- **Terms:** `context`, `spottor`
- **Implemented in:** `src/view/show.rs::context_to` (before:autonomous), `src/view/show.rs::options_to` (before:autonomous)
- **Enforced in:** test: `tests/context.rs::an_item_is_shown_to_the_level_asked_for` (before:autonomous)

**Summary.**

An agent brings up only the depth a person needs (NEED-027), so `show` takes a level.

**Overview.**

`show --level LEVEL` prints the context up to that level, and the shapes of options placed at that level or a shallower one; with no level, it prints all. References and their quotes are always printed, since they belong to no level.

### <a id="view-r013"></a>VIEW-R013 Every level in the views

> spottor SHALL print every level of the context of an item in its view.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Risk:** low; **lock-in:** cheap
- **Enforced by:** test (The behaviour depends on files read at run time, where the compiler does not reach.)
- **Refines:** [NEED-029](../needs.md#need-029) A person reads the whole spec
- **Cites:** [VIEW-D008](../areas/VIEW.md#view-d008) How deep a context is shown, and who picks
- **Terms:** `context`, `spottor`, `view`
- **Implemented in:** `src/view/pages.rs::<Page<'a>>::context` (before:autonomous)
- **Enforced in:** test: `tests/context.rs::the_views_print_every_level_of_a_context` (before:autonomous)

**Summary.**

The committed views are read without spottor, where nobody can ask for more, so they print every level (VIEW-D008).

**Overview.**

Each item's entry prints its levels in order under their names, then its references with titles and any quotes. Every shape of every option is printed, whatever its level.

## Decisions

### <a id="view-d001"></a>VIEW-D001 How fast a check has to be

> A check of a spec of 500 items in a repository of 10,000 files finishes within one second warm and within ten when cold.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25; an agent changed it alone since
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `spec`

**Summary.**

How fast `spottor check` has to finish, as numbers a test can hold it to. The agent runs a check after almost every write and a hook runs one on every commit, so its speed sets whether it is run at all (NEED-025, NEED-026).

**Overview.**

A **warm** run finds the file system cache and spottor's own index already filled by the run before it; a **cold** run finds neither, as after a fresh clone. The two can differ by ten times or more.

F12: toulmin 0.6.0 claimed about 150 ms per check on about 300 items in a release build, yet in nikessel's use it was slow to load its files. The slow case was never found or measured.

It touches:
- how much caching is built: the cache keyed by content hash (STORE-D007) and the index in the git directory (STORE-D006);
- which crates may be used for speed, such as parallel hashing or a git library (VIEW-D006);
- the requirements that measure it (VIEW-R008, VIEW-R009).

**Detail.**

**Scenario.** In one session the agent writes 40 items. Each write checks the spec before it commits, and the agent runs `check` again after each. At one second a call, that is over a minute of waiting; at 100 ms, a few seconds. A person at a commit hook feels the difference between the two at once.

**Hard cases.**
- **A very large repository.** With 1,000,000 files, a check that reads every file is slow whatever the cache. Git stays fast by reading the sizes and times in its index and rereading only files that look changed; spottor can do the same and hash only anchored files.
- **Cold runs.** The first run after a clone has no cache. A bar for it bounds how much the cache may hide.
- **Writes.** Every write command runs the checks of the whole spec before it commits, so a write is never faster than a check.
- **How it is measured.** Wall-clock time on a shared machine varies with other work; a benchmark needs a fixed build, a fixed machine class and a spec of known size.

**A rule of thumb.** About 100 ms is where a command stops feeling instant to a person; an agent waiting on a tool call does not notice that line.

**Record.**

nikessel raised speed in session 1 (2026-11-23, F12): speed is a need, not a non-goal, since the old tool was slow at loading its files. The old need "answer at once" was kept, with a number left to session 12 of the plan.

The question came up overnight in the draft spec of 2026-11-25 (EV-006), as SG-VIEW-04, with three options: tight targets (100 ms warm; under 1 s on 1,000,000 files with 2,000 anchors; a cold run at most ten times the warm one; a write under 100 ms on top of its check), looser targets to tighten once measured (500 ms warm, 5 s on the very large repository), or no numbers until F12's slow case and a first build were measured. The draft argued for the tight targets, since they decide early how much caching to build.

- **Refers to:** [NEED-025](../needs.md#need-025) It is fast enough to run on every edit; [NEED-026](../needs.md#need-026) It stays fast on a very large repository; [STORE-D006](../areas/STORE.md#store-d006) Where spottor keeps its lock and caches; [STORE-D007](../areas/STORE.md#store-d007) How a run avoids repeating work on unchanged files; [VIEW-D006](../areas/VIEW.md#view-d006) Which crates spottor may depend on; [VIEW-R008](../areas/VIEW.md#view-r008) A warm check within a second; [VIEW-R009](../areas/VIEW.md#view-r009) One second on a repository of ten thousand files; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings

**Question.** How soon should a check of a spec finish?

- **Option** `loose`: One second warm and ten seconds cold, for a check of 500 items in a repository of 10,000 files.
  - **Gains:** Reachable with a simple cache and calls to git, with no resident process; an agent waits a second without harm.
  - **Costs:** A person at a commit hook notices a second; forty checks in a session add up; the very large repository and writes get no number of their own.
  - **Shape** (summary):

    ```text
    check, 500 items, 10,000 files:  warm < 1 s,  cold < 10 s
    ```

- **Option** `measure`: No numbers yet: find and measure F12's slow case and a first build, then set targets from what was measured.
  - **Gains:** Targets rest on data; nothing is built for speed that is not needed.
  - **Costs:** The first build has no bar, so its design may fix a slow shape before anyone measures it; F12's slow case had not been found.
- **Option** `middle`: Looser targets, tightened once measured: a warm check under 500 ms, and under 5 s on the very large repository.
  - **Gains:** Reachable without heavy caching, while still close to instant for a person; the numbers tighten as data comes in.
  - **Costs:** A target that is meant to move gives a builder little to plan against; it still asks for work on speed before any case is measured.
  - **Shape** (summary):

    ```text
    check, 500 items, 10,000 files:  warm < 500 ms;  1,000,000 files: < 5 s
    ```

- **Option** `tight`: Tight targets: a warm check under 100 ms; under 1 s on a repository of 1,000,000 files with 2,000 anchors; a cold run at most ten times a warm one; a write under 100 ms on top of its check.
  - **Gains:** A check feels instant to a person at a hook; the bar sets how much caching to build before the code takes its shape.
  - **Costs:** Caching, and maybe parallel work, from the first build, against a short list of crates; numbers set before anything was measured.
  - **Shape** (summary):

    ```text
    check, 500 items, 10,000 files:  warm < 100 ms,  cold < 1 s
    ```


- **Chosen:** `loose`. Because: The agent is the main user, and it waits a little for a call at no cost. The agent put `tight` first.
- **Rejected:** `measure`. Because: With no number, the first build has no limit, and how much caching it needs would be left open.
- **Rejected:** `middle`. Because: Half a second is worth little more than one to an agent that waits on each call.
- **Rejected:** `tight`. Because: It costs more caching than the agent needs.

### <a id="view-d002"></a>VIEW-D002 In what form a person reads a spec

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `tool`, `view`

**Summary.**

How a person reads a spec through spottor: as markdown pages, as HTML pages with a server, or through a viewer kept apart from the tool. toulmin 0.6.0 grew a web server and plugins that took a large part of its scope, so this sets how much of spottor is about reading rather than checking (NEED-029).

**Overview.**

A **view** is a page spottor writes from the spec's files for a person to read. The files are JSON, one per item, which read poorly end to end.

toulmin 0.6.0 had three ways to read a spec besides its markdown pages:
- `html`: static HTML pages;
- `serve`: a web server for those pages, with passwords for a public domain;
- **lenses**: TypeScript plugins that render a spec in a way of their own, which needed Node and npm at run time.

Briefing 1 (EV-001) found these to be the main strain of the old tool.

It touches:
- NEED-029 (a person reads the whole spec) and NEED-021 (other programs read a spec without spottor);
- WONT-002 (no network access), since a server listens on a port;
- which crates spottor may use (VIEW-D006): a server needs an async runtime;
- whether the pages are committed (VIEW-D003) and what they hold (VIEW-D004).

**Detail.**

**Scenario.** nikessel reviews 60 decisions the agent took overnight. Wanted: each decision blind first, folding, search, depth by how long ago a human last saw the item, and the date a page was opened as a sign of activity.

- **Markdown** shows on GitHub and in any editor with no tool, but holds no state: it can fold a block with `<details>`, and nothing more interactive. It cannot tell when a page was opened.
- **HTML with a server** can do all of it, and can record when the human opens a page. It needs a runtime, a port and its own tests, and it is a second product inside the first.
- **A separate viewer** reads the spec files, whose format is public (NEED-021), so it can use any stack. It can drift from the format unless something holds it to it, and it is either specced as part of the project or left outside the spec.

**Comparable tools.** rustdoc writes static HTML with no server. mdBook turns markdown into a static site. GitHub renders markdown in place, which needs nothing from the tool.

**Record.**

Session 1, batch 1, question 2 (2026-11-23) listed the browser parts of 0.6.0 (server, lenses, HTML) with three choices: keep them in the tool; move them to a separate crate or tool that reads the files; or drop them, keeping only markdown views. In the review of the old needs the same day, the agent proposed to reshape "read a spec in a browser" into "a person reads the whole spec as documents" (NEED-029), with a browser left as a later choice, and to drop the needs to serve a spec, add a lens and set a password.

In the batch 11 follow-up (2026-11-25), nikessel deferred the rendered views (`serve` and the generated pages), noting that opening a view could count as the human's activity, or be refused while the human is not active. It comes back with the views topic, at the latest on 2027-01-25.

The question was taken up the same night as SG-VIEW-01 in the draft spec (EV-006). A browser viewer written for this project, `/root/spec-viewer`, already read the spec files from outside the tool at the time.

- **Refers to:** [NEED-029](../needs.md#need-029) A person reads the whole spec; [NEED-021](../needs.md#need-021) A spec is usable without the tool; [WONT-002](../needs.md#wont-002) No network access; [VIEW-D003](../areas/VIEW.md#view-d003) Whether the rendered views are kept in git; [VIEW-D004](../areas/VIEW.md#view-d004) Which pages the views are made of; [VIEW-D006](../areas/VIEW.md#view-d006) Which crates spottor may depend on; [EV-001](../needs.md#ev-001) Briefing 1: needs, users, non-goals, systems; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Quotes** [EV-001](../needs.md#ev-001) Briefing 1: needs, users, non-goals, systems: "The scope grew a web server and TypeScript lenses that need Node and npm at run time and a private git dependency: 51 requirements and 10 of the 17 non-goals."

**Question.** In what form does spottor show a spec to a person who reads it?

- **Option** `html`: HTML pages and a web server in the tool, as 0.6.0 had them, possibly without the lenses.
  - **Gains:** Interactive reading: blind first, folding, search, and a record of when a page was opened; one install gives everything.
  - **Costs:** A server, an async runtime and their tests inside the tool; a port to guard; in 0.6.0 this part held about a fifth of the requirements.
  - **Shape** (summary):

    ```text
    spottor serve --port 8180     # pages at http://localhost:8180
    ```

- **Option** `markdown`: spottor writes markdown pages and nothing else; any viewer in a browser lives outside the tool and its spec.
  - **Gains:** The smallest tool; pages read on GitHub and in any editor; no runtime, port or second language.
  - **Costs:** Nothing interactive in spottor itself: folding is the most markdown gives, and opening a page cannot count as activity.
  - **Shape** (summary):

    ```text
    spottor render    # writes <spec>/views/*.md
    ```

- **Option** `separate`: A viewer as a separate crate or tool of the project, specced, that reads the spec files.
  - **Gains:** Interactive reading without a server in the checker; the viewer can use any stack and ship on its own schedule.
  - **Costs:** A second product to spec, build and keep in step with the file format; two installs for a reader who wants it.
  - **Shape** (summary):

    ```text
    spottor        # checks, writes, renders markdown
    spottor-view   # reads docs/spec/**, serves pages
    ```


<details><summary>The choice, which no human has seen yet</summary>

> The tool writes markdown views and nothing else, and a viewer in a browser is outside it.

- **Chosen:** `markdown`. Because: The old pages, server and lenses took a fifth of its requirements and needed a second runtime.
- **Rejected:** `html`. Because: They cost much and few used them.
- **Rejected:** `separate`. Because: A viewer can read the spec files from outside with no spec of its own, so a specified viewer would add a second product.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="view-d003"></a>VIEW-D003 Whether the rendered views are kept in git

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `spec`, `view`

**Summary.**

Whether the rendered views are committed beside the spec, or written only when someone asks. Committed views read on GitHub and in a pull request without spottor (NEED-021), but every write then changes them too.

**Overview.**

The views are derived: everything in them comes from the spec's files. Committing a derived file has two known costs:
- it can fall out of step with its source, after a hand edit to an item (STORE-D008) or a write by a tool that does not render;
- two branches that change the same area both change its page, and merge with a conflict there.

Written on demand, the views go to a build directory such as `target/` and are never committed.

It touches NEED-021 and NEED-029, merges between branches, and VIEW-D005: a committed view can only be checked against a fresh render if the same spec always gives the same bytes.

**Detail.**

**Scenario.** Two branches each add a requirement to the area AUTO. Both change `views/areas/AUTO.md` and the counts on the index. The merge conflicts in both pages. Since the views are derived, rendering again after the merge resolves it.

**A pull request.** With committed views, a reviewer sees the item's JSON and, beside it, the change to the page as prose. Without them, the reviewer reads JSON or checks out the branch and renders.

**Keeping them in step.** A check can compare each committed page with a fresh render and report any that differ, and a write can render the pages it changes in the same transaction.

```text
docs/spec/spottor/
  spec.json  areas/  needs/ ...
  views/index.md  views/areas/AUTO.md ...
```

**Comparable tools.** toulmin 0.6.0 rendered markdown into `generated/`, which this project committed while its spec was kept with 0.6.0. Lockfiles are derived and usually committed; rustdoc's HTML usually is not.

**Record.**

SG-VIEW-02 in the draft spec of 2026-11-25 (EV-006) named both options: commit `generated/` and keep it in step with `render --check`, or render on demand into `target/`. The draft named the costs of committing: every write touches the views, and two branches conflict there.

- **Refers to:** [NEED-021](../needs.md#need-021) A spec is usable without the tool; [NEED-029](../needs.md#need-029) A person reads the whole spec; [STORE-D008](../areas/STORE.md#store-d008) Whether spec files may be edited by hand; [VIEW-D005](../areas/VIEW.md#view-d005) What the output of a run may depend on; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings

**Question.** Are the views committed beside the spec, or written only when someone asks for them?

- **Option** `committed`: Commit the views beside the spec, and have a check report any page that differs from a fresh render.
  - **Gains:** Reads on GitHub and in any editor without spottor; a pull request shows each change as prose next to the JSON.
  - **Costs:** Every write touches the views too; branches that change one area conflict in its page; a hand edit leaves the pages behind until they are rendered.
  - **Shape** (summary):

    ```text
    git add docs/spec/spottor/views/     # beside the items
    ```

- **Option** `on-demand`: `spottor render` writes the views into a build directory such as `target/`, never committed.
  - **Gains:** No derived files in git: no conflicts in pages, nothing to keep in step, smaller diffs.
  - **Costs:** A reader needs spottor and a render first; GitHub and a pull request show only JSON.
  - **Shape** (summary):

    ```text
    spottor render --out target/views     # ignored by git
    ```


<details><summary>The choice, which no human has seen yet</summary>

> The views are committed beside the spec, and a check reports a view that is out of step.

- **Chosen:** `committed`. Because: The spec then reads on GitHub without the tool.
- **Rejected:** `on-demand`. Because: A reader would need the tool.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="view-d004"></a>VIEW-D004 Which pages the views are made of

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `dictionary`, `id`, `view`

**Summary.**

How the rendered views of a spec are cut into pages, and what each page lists. The cut decides whether a person can read the spec end to end (NEED-029), and how quickly they get from an item to an item it names.

**Overview.**

A spec holds items of many kinds: needs, non-goals, groups, dimensions and reports for the whole spec, and requirements, decisions, questions, assumptions and spikes in each **area**, a part of the spec with its own code such as `AUTO`. Beside them are the dictionary of terms, and the links between items, read both ways.

Views of a spec have to serve several readings:
- end to end, area by area (NEED-029);
- built against planned: which requirement has code and tests (NEED-007);
- the words a statement may use (NEED-017);
- what needs attention: items due, decisions taken for a human.

F32 (nikessel): an id alone says nothing to a reader.

It touches VIEW-D002 (views are markdown), VIEW-D003 (whether they are committed) and the open question on ids written inside prose.

**Detail.**

**Size.** This spec held about 360 items on 2026-11-26; rendered with every item in full, that is about 9,100 lines of markdown.

**One page.** One file, so search finds everything and each item has one anchor (`#auto-d007`). At thousands of lines it is slow to scroll, and every write changes the same file, so branches conflict there.

**Pages.** A page per area, with the items in full, and pages for the spec-wide parts:

```text
views/index.md         counts, what needs attention, the areas
views/needs.md         groups, needs, non-goals, dimensions, reports
views/decisions.md     every decision in one table
views/dictionary.md    the terms
views/trace.md         each requirement with its anchors
views/areas/AUTO.md    the items of AUTO in full
```

A link from one page to an item on another is a relative link, such as `../areas/MODEL.md#model-d015`.

**Hard cases.** A retired item, or an id that moved: it needs a place to be shown, or a note of where it went. A long area page grows with its area.

**Comparable tools.** toulmin 0.6.0 wrote 15 pages and one per area, including assumptions, conditions, crates, measurements, refinement and waivers. rustdoc writes a page per item.

**Record.**

SG-VIEW-03 in the draft spec of 2026-11-25 (EV-006), triaged for the agent to write alone, listed an index (counts, what is due), a page per area with its items in full, the needs, non-goals, decisions and questions, the dictionary, the refinement tree, the trace table, and modes and time once the AUTO area existed. F32 (2026-11-24) came from nikessel being asked about "N12".

- **Refers to:** [NEED-029](../needs.md#need-029) A person reads the whole spec; [NEED-007](../needs.md#need-007) A reader can tell built from planned; [NEED-017](../needs.md#need-017) Each statement reads one way; [VIEW-D002](../areas/VIEW.md#view-d002) In what form a person reads a spec; [VIEW-D003](../areas/VIEW.md#view-d003) Whether the rendered views are kept in git; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings

**Question.** How does spottor split its views of a spec into pages?

- **Option** `one`: One long page holding every item, the dictionary and the trace table.
  - **Gains:** Search finds everything in one place; one file to open, link to and print.
  - **Costs:** Thousands of lines for a spec this size; every write changes the same file, so branches conflict there; no page to read one area alone.
  - **Shape** (summary):

    ```text
    views/spec.md     # everything, in order
    ```

- **Option** `pages`: An index, a page per area, and pages for the needs, the decisions, the dictionary and a trace table.
  - **Gains:** Each area reads as one document; a write changes few pages; the index points to what needs attention.
  - **Costs:** A reader follows links across pages; search spans files; a spec-wide item and an area item sit on different pages.
  - **Shape** (summary):

    ```text
    views/index.md  views/areas/AUTO.md  views/needs.md  views/decisions.md ...
    ```


<details><summary>The choice, which no human has seen yet</summary>

> The views are an index, a page for each area, the needs, the decisions, the dictionary and a trace table, each id with its title.

- **Chosen:** `pages`. Because: A reader can then read the spec end to end.
- **Rejected:** `one`. Because: A large spec would be hard to read.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="view-d005"></a>VIEW-D005 What the output of a run may depend on

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `content`, `diagnostic`, `spec`, `view`

**Summary.**

What spottor's views and diagnostics may depend on besides the spec, and how the date enters. Committed views are compared with a fresh render (VIEW-D003), while a review date falls due by the calendar, so the two pull against each other.

**Overview.**

A **diagnostic** is a finding of `check`, with a code and a level. A run reads the spec, its configuration, the anchored content and git. Other things can leak into its output: the clock, the order in which a directory lists its files, the order of a hash map, the environment.

The date matters on its own. A **review point** brings an item back for review on a date (REVIEW), so a check's diagnostics change from one day to the next with no change to the files.

It touches:
- VIEW-D003: a committed view can be compared with a fresh render only if the same spec gives the same bytes;
- WONT-002: no network access;
- tests, which need runs they can repeat;
- every review point set by date.

**Detail.**

**Scenario.** A decision's review point is 2027-01-25. `check` passes in CI on 2027-01-24 and warns on 2027-01-25, with no commit in between; with warnings denied, the pipeline fails on a date.

**Hard cases.**
- A page that says when it was rendered changes on every render, so it is never in step.
- A repository nobody commits to: if the date came from git, a review point there would never fall due, which is when a claim goes stale unnoticed.
- Time zones: the same moment is two dates in two places, so a date has to be taken in one zone.
- Maps and directory listings: their order differs between runs or machines unless sorted.

**Shapes.** A date given on the command line, the only outside input:

```text
spottor check --date 2026-11-25
```

**Comparable tools.** Reproducible builds read the time from `SOURCE_DATE_EPOCH` so the same source gives the same bytes.

**Record.**

Session 1, batch 8, question 1 (2026-11-24) set the non-goal "nothing that is not deterministic" against claims that fall due, with three options: the date of the run as an input like the files, read from the clock and settable so a run can be repeated; the date of the last commit; or due claims left out of `check`, in a command of their own. Question 2 asked whether determinism belongs in the non-goal or in a requirement. The same day, nikessel narrowed the non-goal (F33) from "nothing that is not deterministic" to "nothing potentially unreliable", and it became WONT-002, no network access.

SG-VIEW-05 in the draft spec of 2026-11-25 (EV-006), triaged for the agent to write alone, took up the views and diagnostics.

- **Refers to:** [VIEW-D003](../areas/VIEW.md#view-d003) Whether the rendered views are kept in git; [WONT-002](../needs.md#wont-002) No network access; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings

**Question.** What may the views and the diagnostics of a run depend on?

- **Option** `deterministic`: The same spec and content give the same views and diagnostics, byte for byte; the only outside input is the date, read from the clock or given with `--date`.
  - **Gains:** A committed view can be compared byte for byte; any run can be repeated by giving its date; review points still fall due.
  - **Costs:** Every source of order has to be sorted; diagnostics change from one day to the next without a commit, so CI can fail on a date.
  - **Shape** (summary):

    ```text
    output = f(spec, content, configuration, date)
    ```

- **Option** `free`: No promise: output may follow directory order, map order or the time of the run.
  - **Gains:** Nothing to sort or pass through; a page may say when it was rendered.
  - **Costs:** A committed view changes with no change to the spec, so no check can hold views in step; a run cannot be repeated to find a bug.
- **Option** `git-date`: The date is that of the last commit, so output depends on the repository alone.
  - **Gains:** The same commit gives the same output anywhere, at any time, with no flag.
  - **Costs:** In a repository nobody commits to, no review point ever falls due; the date jumps with each commit.
  - **Shape** (summary):

    ```text
    date = git log -1 --format=%cs
    ```

- **Option** `no-date`: `check` reads no date at all; items that fall due are listed by a command of their own.
  - **Gains:** `check` depends on the files alone, so CI never fails on a date.
  - **Costs:** Due items drop out of the one command everyone runs, so only those who ask see them.
  - **Shape** (summary):

    ```text
    spottor check     # files only
    spottor due       # what the calendar brings back
    ```


<details><summary>The choice, which no human has seen yet</summary>

> The same spec and content give the same views and diagnostics, and the only outside input is the date.

- **Chosen:** `deterministic`. Because: A committed view is then only changed by a change to the spec, and the date is an input like the files, which tests set.
- **Rejected:** `free`. Because: Views would change with no change to the spec.
- **Rejected:** `git-date`. Because: A claim would never fall due in a repository where nobody makes a commit, which is when it goes stale unseen.
- **Rejected:** `no-date`. Because: It hides items that are due from the one command that everyone runs.
- **Taken on behalf of:** nikessel (high/likely, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with high confidence that nikessel agrees (F47).

</details>

### <a id="view-d006"></a>VIEW-D006 Which crates spottor may depend on

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 amended at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** costly
- **Grounds:** [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Terms:** `code`

**Summary.**

What rule governs the crates spottor is built from. Each crate is code its author neither wrote nor reviewed, while too strict a rule makes spottor write hard things itself, with bugs of its own; speed pulls toward more crates.

**Overview.**

A **crate** is a Rust library, usually from crates.io. A crate spottor names in `Cargo.toml` is a direct dependency; the crates those pull in make the dependency tree, all compiled into the binary.

Each crate adds build time, binary size, licences to check, upgrades to follow, and supply-chain risk: a compromised release reaches every user.

Already set by other items:
- no network access (WONT-002);
- markdown views with no server (VIEW-D002), so nothing needs an async runtime;
- Rust read with syn; tree-sitter was set aside because it needs a dependency written in another language (PARSE-D005);
- petgraph for the graph of items (MODEL-D010), accepted with the note that a dependency rule would count it.

It touches the speed requirements (VIEW-R009), how spottor reads git, and every later feature that a crate would make cheap.

**Detail.**

**Scenario.** A builder wants a faster cold check and adds rayon, for parallel hashing, and gix, to read git's index in the process rather than run the `git` program. Does that need a decision, a review, or nothing?

**Reading git.** Anchors use git's hashes (F28). spottor can get them from a git library, from the `git` program (one `git cat-file --batch` serves many objects, but git must be installed), or by computing them itself from SHA-1. Each choice moves crates in or out.

**toulmin 0.6.0** used gix (a full git library), rayon, tokio and hyper for its server, and a crate from a private git repository for its lenses. Its lockfile lists 263 packages.

**Enforcing a list.** cargo-deny can fail a build when a crate outside a list, or with a known advisory, enters the tree. Crates deep in the tree change on routine updates, so a list of every crate needs edits at each upgrade; a list of direct crates does not.

**Record.**

SG-VIEW-06 in the draft spec of 2026-11-25 (EV-006) listed serde and serde_json, toml, clap, petgraph, low-level gix crates (gix-hash, gix-object, gix-index, gix-status), syn, blake3 for revisions and thiserror; no async runtime, no network crates, no C dependencies; a new dependency is a decision.

Earlier facts: F28 (nikessel, 2026-11-23 and 24) asked for git's hashes through "gix, low-level crates only", not the whole gix set. Session 2, batch 2, question 5 (2026-11-24) accepted petgraph, with the final call left to the dependency rule of plan session 12. The overnight run reached the topic first. The blind brief RV-VIEW-D006 laid out the four rules below.

- **Refers to:** [WONT-002](../needs.md#wont-002) No network access; [VIEW-D002](../areas/VIEW.md#view-d002) In what form a person reads a spec; [PARSE-D005](../areas/PARSE.md#parse-d005) What reads Rust files; [MODEL-D010](../areas/MODEL.md#model-d010) What code holds the graph of items and links; [VIEW-R009](../areas/VIEW.md#view-r009) One second on a repository of ten thousand files; [EV-006](../needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings

**Question.** What rule governs which crates spottor depends on?

- **Option** `allowlist`: A written list of allowed crates, enforced: a check over `Cargo.lock`, or cargo-deny's list, fails when any other crate appears, even deep in the tree.
  - **Gains:** The rule cannot drift unseen; each new crate is a visible choice.
  - **Costs:** Crates deep in the tree change on routine updates and have to be listed each time; friction on every upgrade; one more file to keep.
  - **Shape** (summary):

    ```toml
    # deny.toml
    [bans]
    allow = [{ name = "serde" }, { name = "clap" }, ...]
    ```

- **Option** `budget`: A short list of direct crates and three bans (no async runtime, no network crate, no code in another language); a new crate is a decision, judged in review.
  - **Gains:** Light: the bans catch the costly cases and leave room inside them; each new direct crate gets a reason on the record.
  - **Costs:** No check enforces it, so drift shows only when someone looks; "short" is not defined.
  - **Shape** (summary):

    ```toml
    [dependencies]   # each line a decision
    blake3 = { version = "1.8", default-features = false, features = ["std", "pure"] }
    ```

- **Option** `fewest`: The fewest possible: serde, serde_json and clap, with the rest written by hand (a TOML subset, git's hashes, dates).
  - **Gains:** The smallest tree, easy to audit, and a fast build.
  - **Costs:** A hand-written TOML or date parser is a source of bugs; syn cannot be avoided for Rust; time goes to plumbing instead of the product.
  - **Shape** (summary):

    ```toml
    [dependencies]
    serde = "1"
    serde_json = "1"
    clap = "4"
    ```

- **Option** `free`: Any crate that does the job well, with only licences and security advisories checked, for example by cargo-deny.
  - **Gains:** Features come fastest; the best tools (rayon, gix, a diff crate, a file walker) are at hand.
  - **Costs:** The tree grows (0.6.0 reached 263 packages); builds slow; more code nobody on the project knows; C code can arrive through a crate's own dependencies.
  - **Shape** (summary):

    ```toml
    # deny.toml: licences and advisories only
    [advisories]
    yanked = "deny"
    ```


<details><summary>The choice, which no human has seen yet</summary>

> The product depends on a short list of crates, with no async runtime, no network crate and no code in another language.

- **Chosen:** `budget`. Because: Each crate is code that the author does not know.
- **Rejected:** `allowlist`. Because: Crates lower in the tree change with each new version, so an enforced list would need edits at each upgrade.
- **Rejected:** `fewest`. Because: Parsers of TOML and dates written by hand would be a source of bugs, and time would go to small parts rather than the product.
- **Rejected:** `free`. Because: The build would grow and slow down.
- **Taken on behalf of:** nikessel (medium, review 2027-01-25): The agent took this decision for nikessel on the night of 2026-11-25, with medium confidence that nikessel agrees (F47).

</details>

### <a id="view-d007"></a>VIEW-D007 What a decision shows first

> A decision no human has seen shows its context, question and options first, with its choice, reasons and reviews folded after them.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Terms:** `context`, `review`

**Summary.**

Whether a reader meets a decision's answer first, or its question and options first with the answer folded behind them. A reader who sees the answer first tends to judge the options by it; a reader who already knows the answer has to dig for it (NEED-001).

**Overview.**

A decision holds its **context**, its **question** and its **options** apart from its **answer**: the ruling, the chosen option and why, why each other option was rejected, and the reviews (MODEL-D024). Reading a decision **blind** means reading the first part without the second.

A human has **seen** an item when a person wrote it, an agent wrote it at a rung below `autonomous` (with the human taking part), or a person's review was recorded (REVIEW-D031). On 2026-11-25 the agent took 67 decisions for nikessel alone.

It touches:
- the views (VIEW-D004) and `show`, which has `--blind` to leave the answer out;
- the viewer kept outside spottor;
- the neutral title of a decision, shown with the blind part.

**Detail.**

**Scenario.** AUTO-D009, which the agent took alone, held a one-line context and one rejected option. Read with the answer first, it looked settled; read blind, it showed how little it gave a reviewer to judge by.

**Second scenario.** nikessel ruled VIEW-D001 in a session. Shown blind, a reader would unfold a ruling they gave themselves.

**Hard cases.**
- An agent changes a decision at `autonomous` after a human saw it: the human saw an earlier version (REVIEW-D032 marks it changed since).
- "A human has seen it" says nothing about whether this reader has.
- A table of every decision on one page shows each ruling in a row, which no fold can hide.

**Shape.** Markdown folds only with HTML, which GitHub renders as a closed block:

```markdown
**Question.** Where does spottor record the mode ...
- **Option** `code`: ...
<details><summary>The answer</summary>
> The ruling.
- **Chosen:** `code`. Because: ...
</details>
```

**Record.**

On 2026-11-26 nikessel read the blind brief RV-AUTO-D009 and asked that a decision taken without a human carry enough context to bring the human up to speed, in the spec itself (decision context, batch 1). At that point the 33 blind briefs in `docs/drafts/review/` put the answer last, while the viewer showed a decision's answer first with a link to its brief. Question 5 of the batch asked whether a decision keeps its question and options apart from its answer, so that `show`, the views and the viewer can present it blind; MODEL-D024 records that answer. Question 1 asked what "decided without a human" means.

The design of context was then agreed in three rounds on the same day (`docs/drafts/context-writing.md`).

- **Refers to:** [NEED-001](../needs.md#need-001) A developer can explain the product and defend it; [MODEL-D024](../areas/MODEL.md#model-d024) How a decision holds its options against its answer; [REVIEW-D031](../areas/REVIEW.md#review-d031) What counts as a human having seen an item; [REVIEW-D032](../areas/REVIEW.md#review-d032) How a change by the agent alone after a human saw an item counts; [VIEW-D004](../areas/VIEW.md#view-d004) Which pages the views are made of; [AUTO-D009](../areas/AUTO.md#auto-d009) Code carries its mode for each requirement (retired); [VIEW-D001](../areas/VIEW.md#view-d001) How fast a check has to be

**Question.** When a person reads a decision, is its answer shown before or after its question and options?

- **Option** `answer`: Always the answer first: the ruling, then the context, the question and the options.
  - **Gains:** A reader sees at once what was decided; one layout for every decision, with nothing folded.
  - **Costs:** Where nobody checked the choice, the reader meets it before the options and tends to agree with it; a thin list of options is easy to miss.
  - **Shape** (summary):

    ```text
    ruling > context > question > options > chosen, rejected, reviews
    ```

- **Option** `blind`: Always blind first: the context, the question and the options, with the answer folded after them.
  - **Gains:** Every reader weighs the options before the choice; one layout, which nothing in the history changes.
  - **Costs:** A reader who gave the answer unfolds it every time; a quick look at what was decided takes a click.
  - **Shape** (summary):

    ```text
    context > question > options > [folded: ruling, chosen, rejected, reviews]
    ```

- **Option** `follow`: Blind first while no human has seen the decision; the answer first once a human has.
  - **Gains:** The reader weighs the options where nobody checked the choice, and reads the answer at once where someone did.
  - **Costs:** Two layouts, and the layout changes when a human reviews; it follows whether any human saw it, not whether this reader did.
  - **Shape** (summary):

    ```text
    never seen: blind first        seen: ruling first
    ```


- **Chosen:** `follow`. Because: The reader weighs the options before the choice where nobody checked it, and reads the answer first where someone did. A decision counts as taken without a human until a human reviews it.
- **Rejected:** `answer`. Because: A choice nobody checked would steer the reader before they weigh the options.
- **Rejected:** `blind`. Because: A decision the reader took part in would hide an answer they already know.

### <a id="view-d008"></a>VIEW-D008 How deep a context is shown, and who picks

> The views print every level, and show prints up to the level asked for, so the reader chooses the depth.

- **Status:** active since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Lock-in:** cheap
- **Grounds:** [VIEW-D005](../areas/VIEW.md#view-d005) What the output of a run may depend on
- **Terms:** `view`

**Summary.**

A context has four levels, from a short summary to the full record (MODEL-D025). This decides how many of them spottor prints, and who picks the depth: spottor, from how long ago a human saw the item, or the reader. It sets what the committed views hold and what an agent is given (NEED-027).

**Overview.**

The **levels** are `summary`, `overview`, `detail` and `record`, each adding to the one before. An option's shapes also sit at a level (MODEL-D027).

The rule by date: the longer since a human last saw an item (REVIEW-D031), the more of its context a reader needs. `summary` within 7 days, `overview` within 30, `detail` within 90, everything after that or if never.

Three readers:
- a person reading the committed views on GitHub;
- the agent, running `show` to bring an item up;
- the viewer kept outside spottor.

It touches VIEW-D005 (what the output may depend on), VIEW-D003 (committed views), the guide on context (GUIDE-D006), and NEED-027.

**Detail.**

**Scenario.** VIEW-D001 was last seen by a human on 2026-11-25; AUTO-D007 never. By the rule, VIEW-D001 shows its summary until 2026-12-02, its overview until 2026-12-25, and so on; AUTO-D007 shows everything.

If the views applied the rule, `views/areas/VIEW.md` would change on 2026-12-02 with no commit, and a check comparing committed views with a fresh render would fail that morning.

**The agent's case.** Bringing an item up for nikessel, the agent wants the depth nikessel needs, which can differ from what fits an unknown reader. A command that takes a level lets it ask:

```text
spottor show AUTO-D007 --level overview
```

**Hard cases.** JSON output for agents; option shapes at levels deeper than the one asked; references and quotes, which belong to no level.

**Comparable tools.** `git log --oneline` against `git log`; `--help` against `-h` in clap: the reader asks for the depth.

**Record.**

In decision context batch 1, question 4 (2026-11-26), nikessel said the interface "shows less context by default when the human was there from the start, more the more autonomous the work was; all of it stays viewable." In round 1 of the design of context the same day, nikessel set the viewer's default depth by one measure, the time since a human last looked, with never as the longest time. Round 2 agreed the 7, 30 and 90 day depths for the viewer. Round 3, question 5, asked where the rule applies: in spottor's own output, or in the viewer and the guide.

- **Refers to:** [MODEL-D025](../areas/MODEL.md#model-d025) How the text of a context is divided; [MODEL-D027](../areas/MODEL.md#model-d027) At which level a shape is shown; [REVIEW-D031](../areas/REVIEW.md#review-d031) What counts as a human having seen an item; [VIEW-D005](../areas/VIEW.md#view-d005) What the output of a run may depend on; [VIEW-D003](../areas/VIEW.md#view-d003) Whether the rendered views are kept in git; [GUIDE-D006](../areas/GUIDE.md#guide-d006) Where the rules for writing context are given; [NEED-027](../needs.md#need-027) It does not flood its caller

**Question.** How much of the context of an item does spottor print, and who picks the depth?

- **Option** `asked`: The views print every level; `show` prints up to the level it is given, every level by default; the reader, or the agent by the guide, picks.
  - **Gains:** The views stay the same for the same spec; an agent asks for what it needs; the rule by date sits in the guide and the viewer.
  - **Costs:** Nothing in spottor applies the rule: a reader of the views gets everything, and an agent that skips the guide floods its caller.
  - **Shape** (summary):

    ```text
    spottor show ID --level overview      # views: every level
    ```

- **Option** `dated`: spottor picks the depth from when a human last saw the item, in the views and in `show`.
  - **Gains:** Every reader, the views included, gets the depth the rule gives, with nothing to remember.
  - **Costs:** The views change with the date alone, so a committed page goes out of step on a day with no commit; asking for more needs a flag.
  - **Shape** (summary):

    ```text
    depth = by_days_since(last_seen, today)   # 7 / 30 / 90
    ```

- **Option** `summary`: The views and `show` print the summary only; the rest on request.
  - **Gains:** Short output everywhere, and the views stay the same for the same spec.
  - **Costs:** A reader of the committed views can never see the rest; deep context written for a decision taken alone stays hidden where it matters most.
  - **Shape** (summary):

    ```text
    spottor show ID              # summary
    spottor show ID --level record
    ```


- **Chosen:** `asked`. Because: The views stay the same for the same spec, and the agent picks the depth by the guide. The agent runs the commands and decides what to bring up.
- **Rejected:** `dated`. Because: The views would change with the date, against VIEW-D005.
- **Rejected:** `summary`. Because: A reader of the committed views would never see the rest.

## Questions

### <a id="view-q001"></a>VIEW-Q001 How an id written inside prose is shown in the views

> How should the views show an id that is written inside prose?

- **Status:** proposed since 2026-11-26
- **Last seen by a human:** never
- **Last write:** 2026-11-26 created at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel

**Summary.**

The views show an id in a link field as a link with its item's title, but an id written inside prose as bare text. VIEW-R004 says every id in a view has its title, so the code and the spec disagree, and a reader of the views looks such ids up by hand (F32).

**Overview.**

Ids appear in two places:
- **Link fields** (parents, citations, grounds, a context's references): a view writes a link and the title, or what became of the id (retired, moved, erased, missing).
- **Prose** (the levels of a context, a ruling, a reason, a review note): a view only makes the text safe for markdown. Ids stay bare.

Since contexts gained references (2026-11-26), the guide asks a writer to list each id a context mentions as a reference, and the view prints those with titles under "Refers to". On 2026-11-26 the contexts of this spec held 127 ids in prose: 13 named retired items, and 24 named live items missing from the references. Rulings and reasons have no references at all. Nothing checks a prose id: `spottor lint-text --as prose "It follows NEED-999."` reports nothing.

**Suggested:** checked. It meets F32 wherever an id is written, and every prose id in this spec resolves, so the check costs no edits here.

**Why you:** it decides how far the views may differ from the files you wrote, and whether a mention in prose becomes something spottor holds you to.

**Detail.**

**Scenario.** VIEW-D008 rejects an option "against VIEW-D005". The views print that reason with the id bare; the reader has to open VIEW-D005 to learn it is the decision on what output may depend on.

**Hard cases.**
- **Code spans.** Ids in examples, such as `spottor show AUTO-D007`, are not mentions and are skipped.
- **Ids inside other names.** The brief name `RV-AUTO-D009` holds a valid id; a scanner that matches whole words still sees `AUTO-D009` in it.
- **Old ids.** `move` leaves other items' prose as written (a separate open ruling), so a prose id may lead through a tombstone, the record of what became of an id.
- **Title changes.** A view that prints titles in prose changes when a mentioned item's title does. Every write already renders the pages it changes, so the cost is diff noise, not work.

**Comparable tools.** rustdoc links `[Foo]` in doc prose and warns when it resolves to nothing. GitHub links `#123` and leaves it plain when there is no such issue. toulmin 0.6.0 printed prose as written, but its check reported an id mentioned in a checked text that the spec lacked, as an error.

**Effort.** `linked` needs an id scanner in the view's text code, which already tracks code spans and fences, and a render of this spec. `checked` adds a diagnostic code with a level in `[lints]`. `refs` adds a check over contexts only.

**Record.**

Found by the fidelity review after the build (2026-11-25, finding 39, low): ids in prose are shown bare in the views. The reviewers left it to nikessel as RV-RULE-09 (`docs/drafts/review/04-rulings-b.md`), since linking them needs a ruling on prose ids that resolve to nothing, or a narrower decision on the views. F32 (nikessel, 2026-11-24): an id alone says nothing to a reader; it was about the agent's messages, and is why the views show titles. Checked against the code on 2026-11-26: the finding holds, and contexts with references now carry most prose ids.

- **Refers to:** [VIEW-R004](../areas/VIEW.md#view-r004) An id with its title; [VIEW-D004](../areas/VIEW.md#view-d004) Which pages the views are made of; [VIEW-D008](../areas/VIEW.md#view-d008) How deep a context is shown, and who picks; [VIEW-D005](../areas/VIEW.md#view-d005) What the output of a run may depend on

- **Option** `as-written`: Prose is printed as written; only link fields carry links and titles. VIEW-R004 is narrowed to link fields.
  - **Gains:** A view reads exactly as the file; no false links; a page does not change when a mentioned item's title does.
  - **Costs:** A reader of "against VIEW-D005" looks it up, against F32; a prose id that names nothing goes unnoticed.
  - **Shape** (summary):

    ```text
    spottor SHALL show each id in a link field of a view with the title of its item.
    ```

- **Option** `checked`: As `linked`, and `check` reports a prose id that names no item, as 0.6.0 did, at a level set in the configuration.
  - **Gains:** Every reader gets titles, and no prose id dangles: a typo is caught when it is written.
  - **Costs:** A new diagnostic code; text that looks like an id but is not needs a code span to escape; prose of other specs may need edits before it checks clean.
  - **Shape** (summary):

    ```text
    error: VIEW-D008 mentions VIEW-D099, which names no item
    ```

  - **Shape** (detail):

    ```toml
    [lints]
    prose-id-unknown = "deny"   # warn | allow
    ```

- **Option** `linked`: The view finds ids in prose, outside code, and links each one that names an item, with its title; an id that names nothing stays plain.
  - **Gains:** Meets F32 for every reader; an old id leads to the moved item.
  - **Costs:** The view's prose differs from the file, and its sentences grow; a title change renders every page that mentions the item; an id that names nothing passes silently.
  - **Shape** (summary):

    ```markdown
    against [VIEW-D005](#view-d005) (What the output of a run may depend on).
    ```

- **Option** `refs`: Prose is printed as written, and `check` reports an id in a context's prose that its references lack, so its title shows under "Refers to".
  - **Gains:** The text stays as written, and every id a context mentions gets its title one line down; it holds the guide's own rule.
  - **Costs:** Rulings, reasons and notes have no references, so their ids stay bare; the title is under the text, not beside the id; a new diagnostic.
  - **Shape** (summary):

    ```text
    warning: MODEL-D022 mentions MODEL-D015 in its context but does not refer to it
    ```


- **Answer:** open
