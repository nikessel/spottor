# spottor's on-disk format (format version 0.2.0)

This is the format the converter writes and spottor reads. The types in `src/model/` are the
reference; this page says how they look on disk.

## Rules for every JSON file

- **Canonical form:** fields in the order of the type (the order below), two-space indent, a
  final newline. Maps keyed by ids or names are sorted by key. Empty optional fields are left out
  (an empty list, an empty map, an absent option). `spottor fmt` rewrites; `spottor check` warns
  of a file not in this form (`S002 non-canonical`).
- **Malformed files never load in part.** Invalid JSON, a value of the wrong shape, or an unknown
  field makes the whole file unread (`S001 malformed-file`, always an error); the rest of the spec
  still loads, and the file's id is never given out again while the file exists.
- **Enums** are `snake_case`. A unit variant is a string (`"patch"`); a variant with data is an
  object with one key (`{"proposed": {"since": "2026-11-25"}}`).
- **Dates** are `YYYY-MM-DD`.
- **Ids:** spec-wide `NEED-NNN` (need), `WONT-NNN` (non-goal), `DIM-NNN` (dimension),
  `GROUP-NNN` (user group), `EV-NNN` (spec-wide report); in an area `AREA-RNNN` (requirement),
  `-DNNN` (decision), `-QNNN` (question), `-ANNN` (assumption), `-SNNN` (spike), `-ENNN` (report).
  At least three digits, no extra leading zeros. An area code is 1 to 6 capital letters or digits,
  starting with a letter, and not `NEED`, `WONT`, `DIM`, `GROUP` or `EV`. The next number of a kind
  is the highest ever given (live, retired, tombstoned, moved to, unreadable) plus one; it is never
  stored.
- **Revisions** are the first 12 hex digits of a blake3 hash over the compact JSON of an item's
  meaning-bearing fields (sorted keys). Title, context, history and layout are not part of it.
  Per kind: need, non-goal `statement`; group `description`; dimension `kind`, `meaning`,
  `degrees`; report `content`; requirement `statement`, `enforcers`; decision `ruling`, chosen
  key; question `question`, `answer`; assumption `statement`, `verdict`; spike `aim`. The grade of
  a report or assumption is not part of its revision: a link pins it apart, so a fall brings the
  citing item back and a rise does not.

## Layout

```
<spec>/spec.json                 the setup (below); a directory holding it is a spec
<spec>/dictionary.json           spec terms (always present, `{}` when empty)
<spec>/findings.md               loose findings, no ids (optional)
<spec>/code.json                 the records of anchored code, by selector (once any code is anchored)
<spec>/needs/NNN.json            needs
<spec>/non-goals/NNN.json        non-goals
<spec>/groups/NNN.json           user groups
<spec>/dimensions/NNN.json       dimensions
<spec>/reports/NNN.json          spec-wide report sidecars; the markdown beside it, named in `file`
<spec>/check-ins/NNN.json        check-ins
<spec>/areas/CODE/area.json      an area (required for each area directory)
<spec>/areas/CODE/dictionary.json   the area's terms (always present)
<spec>/areas/CODE/findings.md    the area's findings (optional)
<spec>/areas/CODE/{requirements,decisions,questions,assumptions,spikes,reports}/NNN.json
<spec>/activity.log              the activity log (optional; below)
<spec>/.gitattributes            `activity.log merge=union`, written by `init`
<spec>/.retired/<kind>.json      retired items and tombstones of one kind:
                                 need, non-goal, group, dimension, report, requirement,
                                 decision, question, assumption, spike, check-in
<spec>/views/*.md                the markdown views, rendered on request and never committed
                                 (see below)
```

A live item is in its own file, named by its number. A retired item (status `retired`) lives only
in `.retired/<kind>.json`. Any other file in these directories is reported (`S005 stray-file`).

A repository may hold several specs. A run uses the spec `--spec DIR` names; else, with `--repo`,
every spec in the repository; else the spec whose directory holds the directory where it runs,
else each spec below that directory, else the repository's only spec. The root is the repository's
wherever spottor runs: the nearest `.git` above, else the nearest `spottor.toml`.

## Shared shapes

**Core** (flattened at the top of every item file):

```json
"title": "No cycle of parents",
"status": {"proposed": {"since": "2026-11-25"}},
"context": {"summary": "What it is and why it exists.", "overview": "…", "detail": "…", "record": "…",
            "refs": [{"item": "EV-006", "revision": "3fa7119e2203", "quote": "A sentence of the report."}],
            "reviews": [{"date": "2026-11-26", "by": "nikessel", "outcome": "agreed", "note": "…"}],
            "as_of": {"revision": "50041340fae2", "code": "0123456789ab"}},
"deferrals": [{"act": "build", "until": {"date": "2027-01-25"}, "reason": "One sentence."}],
"review": {"rephrases": [{"from": "0123456789ab", "to": "ba9876543210"}],
           "notes": [{"date": "2026-11-25", "note": "The new ruling still holds."}],
           "weak_grounds": {"CORE-A001": "One sentence on why the item goes ahead."}},
"writes": [{"date": "2026-11-25", "act": "created", "mode": "options:owner_first:kept",
            "author": {"person": {"name": "nikessel"}}}]
```

- `status`: `{"proposed": {"since"}}`, `{"active": {"since"}}`, `{"later": {"since"}}`,
  `{"retired": {"since", "cause"}}`. `cause`: `{"superseded_by": "ID"}`, `"deleted"`,
  `"answered"`, `"finished"`, `"abandoned"`, `"refuted"`, `{"other": "free text"}`; the free
  text is not empty.
- `deferrals`: at most one per act (`decide`, `build`, `review`, `refine`); `defer` replaces the
  deferral of the same act. A deferral whose `reason` is empty or blank does not load (`S001`). A deferral of `review` is a snooze of a due review.
  A write that does the act drops a deferral of it that came back: `status`, or an amended
  decision or question, decides; a requirement left built in full is built, and so is its area's
  deferral once every requirement in force there is; a requirement created or linked under a parent
  refines that parent. A review drops every deferral that came back.
- `review` (left out when empty): `rephrases` are revision changes the author marked as wording
  only (a citation whose pin leads to the current revision through them is due, marked
  "rephrased"); `notes` are the notes of `spottor review`; `weak_grounds` holds, per cited
  assumption or report graded below `[review] weak_below`, why the item goes ahead without
  waiting for it (`R003 weak-grounds` otherwise).
- `context` (left out when empty; every key optional): four levels of markdown, each adding to the
  one before: `summary`, `overview`, `detail`, `record`. A missing summary is
  `M015 missing-context`; a level longer than `[context]` allows is `M016 context-length` (fenced
  code and tokens with no letter or digit are not counted). `refs` are the items it refers to, each
  pinned at its revision when the context was written; an unknown item is `M017
  context-ref-unknown`, and a `quote` (of a report only) that its markdown no longer holds, spaces
  squeezed, is `M018 quote-not-found`. `reviews` are the reviews a person gave (`spottor review
  --outcome`), outcome `agreed` or `changed`. `as_of` is what the context explained when last
  written or checked: the item's revision and, for a requirement with anchors, a hash over the
  reviewed hashes of its anchors; when either, or the revision of a ref, changed since, the context
  is `R005 context-due`. None of it is part of the revision.
- `writes[].act`: `created`, `amended`, `status`, `linked`, `unlinked`, `reviewed`, `deferred`,
  `moved`, `setup`, `context` (a write of the context or of the options alone), `loosened` (a
  write that loosened a limit on the agent with `--loosen`, recorded beside its own act on what it
  loosened), `locked` and `unlocked` (a lock put on or taken off a decision or a requirement),
  `released` (a release recorded, in the setup and on each locked item whose change it shipped).
  `writes[].why` (optional) is the reason a lock or an unlock by hand gave. `writes[].release`
  (optional) is the planned release a write that changed a locked item aimed the change at: the
  one `--release VERSION` named, else the smallest planned release that can carry the item's
  rating.
- **Mode:** one string, naming what the owner saw and how they answered:
  `"autonomous"` (the setup let the agent choose), `"delegated"` (the owner told the agent to
  decide), `"facts_only"`, `"options:agent_first:picked|own"`,
  `"options:owner_first:kept|switched"`, `"recommend:agent_first:took|other|own"`,
  `"recommend:owner_first:kept|took|other"`, each but `autonomous` with `+discussed` where the
  owner asked for more or argued first (`"recommend:agent_first:took+discussed"`);
  `"unknown:why"`; and `"before:OLD"` for a record written before, which no new write may name
  (`OLD` a working mode: `facts_only`, `options:ORDER`, `recommend:ORDER` or
  `autonomous`, `ORDER` being `owner_first` or `agent_first`, with `+delegated` where the agent's author recorded the choice as delegated). Any
  other string does not load (`S001`). A **rung** (a ceiling) is `facts_only`, `options`,
  `recommend` or `autonomous`; a mode's rung is its prefix, `delegated` counting as `autonomous`
  and `before:OLD` as `OLD`'s. A **working mode** is `facts_only`, `options:owner_first`,
  `options:agent_first`, `recommend:owner_first`, `recommend:agent_first` or `autonomous`, in that
  order from the strictest.
- **Author:** `{"person": {"name"}}` or `{"agent": {"name", "model", "acting_for"}}`.
- **Grade:** `{"confidence": C, "likelihood": L, "review": POINT}`; `likelihood` only when C is
  `high` or `very_high` (else the file does not load: `M003 likelihood-below-high`). C:
  `very_low`, `low`, `medium`, `high`, `very_high`. L: `exceptionally_unlikely`, `very_unlikely`,
  `unlikely`, `about_as_likely_as_not`, `likely`, `very_likely`, `virtually_certain`.
- **Point:** `{"date": "2027-01-25"}` or `{"event": EVENT}`. EVENT is one of
  `{"reaches": {"item": ID, "state": "active"|"retired"|"answered"|"finished"|"confirmed"|"refuted"}}`,
  `{"report_written": {"report": ID}}`, `{"grade_reaches": {"item": ID, "confidence": C}}`,
  `{"area_built": {"area": CODE}}`,
  `{"deferral_back": {"target": {"item": ID}|{"area": CODE}, "act": ACT}}`,
  `{"named": {"name": "second-user"}}`. ACT: `decide`, `build`, `review`, `refine`.
- **Pin** (what a link holds of its target): `{"revision": "50041340fae2", "grade": {"confidence", "likelihood"}}`;
  `grade` only for a graded target (assumption, report), as it was when the link was reviewed.
- **Citations** (`cites` of a requirement, `grounds` of a decision):
  `{"decisions": {ID: PIN}, "assumptions": {ID: PIN}, "reports": {ID: PIN}, "terms": {TERM: REVISION}}`.

## Item files

**Need** (`needs/NNN.json`): core, `statement`, `serves` (each group with its graded link; a link
with no grade does not load: `M008`):

```json
{
  "title": "An author can explain the product",
  "status": {"active": {"since": "2026-11-25"}},
  "statement": "An author needs spottor to let them explain, from the spec, what the product does and why.",
  "serves": {
    "GROUP-001": {"revision": "e457b1899dee",
                  "grade": {"confidence": "high", "likelihood": "likely", "review": {"date": "2027-01-25"}}}
  }
}
```

**Non-goal**: core, `statement`, `guards` (a list of sentences, each naming what a builder would
likely add unasked, which the non-goal blocks; 0.6.0's `inference` becomes the first; not part of
the revision; an empty list is a warning, `M013 non-goal-without-guard`). A guard with no anchor is
written as its sentence; a guard anchored to what enforces it (format 0.2.0) as an object,
`{"text": "A builder adds a server.", "enforcer": [{"class": "analysis", "selector": "src/main.rs::lints::dev_lints::no_server"}]}`,
whose enforcer anchors are read, checked and reviewed as a requirement's are. A guard is named
`WONT-NNN/gN`, `N` counting from 1 in the list. **Group**: core, `description`. **Dimension**: core, `kind`
(`load`|`fault`), `meaning`, `degrees` (list, mildest first).

**Report** sidecar (`reports/NNN.json`): core, `file` (the markdown's name in the same directory,
such as `briefing-02-item-model.md`), `grade`, `content` (12-hex blake3 of the markdown when last
reviewed).

**Requirement** (`areas/CODE/requirements/NNN.json`): core, `statement`, `parents`, `risk`
(`low`|`medium`|`high`|`critical`), `lock_in` (`patch`|`minor`|`major`|`never`: the kind of release that can undo it), `enforcers`,
`anchors`, `cites`, `locked` (optional; see below).

```json
  "parents": [
    {"parent": "NEED-016", "revision": "fcd46c7bb94b"},
    {"parent": "CORE-R002", "revision": "0123456789ab", "reason": "It also covers this part."}
  ],
  "risk": "low",
  "lock_in": "patch",
  "enforcers": ["construction", {"test": {"why_not_stronger": "A cycle is a property of the graph."}}],
  "anchors": {"implementation": ["src/model/checks.rs"],
              "enforcer": [{"class": "test", "selector": "tests/model.rs::a_cycle"}]},
  "cites": {"decisions": {"CORE-D006": {"revision": "3855c3798dc9"}}}
```

At least one parent; the first holds no `reason`, each later one must, not empty (`M005`). A parent is a
need, a non-goal or a requirement. Enforcers: `"construction"`, or `{"analysis"|"test"|"inspection":
{"why_not_stronger": TEXT}}`; TEXT may be `@key`, naming a shared reason in `spec.json`'s `reasons`
(`C005` when the spec holds no such key). The revision hashes the reason as written, so a new text
for a shared reason moves no requirement's revision. An anchor names code by its selector alone; an enforcer anchor also
holds its class. `anchors.unbuilt` (optional) says what of the statement the anchored code does not do
yet; it stands only beside an implementation anchor, and while it is there the requirement counts
as built in part (`C013 requirement-partly-built`, held back by a deferral of the build). It is not
part of the requirement's meaning. The hash and the code mode are on the code's record in `code.json`. See
[Anchors](#anchors-selectors-and-hashes).

**Locked** (a decision or a requirement, optional): set once the owner records that users rely
on the item as it is, so that a change to it needs a release of the kind its `lock_in` names (an
unlocked item needs no particular release). It holds the item's `revision` when locked and what
locked it: `"at"`, the version of the release whose review locked it, or `"why"`, the reason of a
lock by hand (`amend item ID --locked WHY`; `--unlocked WHY` takes it off, a loosening). Once the
item's revision differs from the one held, or once it is retired, the item changed since it was
locked. Locking never changes the rating. A release that ships the change pins `revision` anew
(and takes the lock off a retired item).

```json
  "lock_in": "minor",
  "locked": {"revision": "1cc3474d68f4", "why": "Scripts parse this output since 3.4."}
```

**Decision**: core, `question` (in plain words), `options` (OPTIONS), `ruling`, `chosen`
`{"key", "because"}`, `rejected` `{KEY: "why"}`, `lock_in`, `locked` (optional), `grounds`
(citations), `answers` (a question id, optional), `on_behalf` (optional):
`{"of": "nikessel", "grade": GRADE, "why": "One sentence."}`. `M015 missing-context` holds that the
question is asked, that there are at least two options each with a summary, a gain and a cost, that
`chosen` and every key of `rejected` name an option, and that every other option is rejected with a
reason. Only `ruling` and `chosen.key` are part of the revision.

OPTIONS: `{KEY: {"summary", "gain", "cost", "shapes": [{"level": LEVEL, "lang": "toml", "text": "…"}]}}`;
a shape is shown from its context level on.

**Question**: core, `question`, `options` (OPTIONS), `answer` (optional):
`{"decision": ID}` or `{"text": "..."}`. A decision's `answers` and its question's `answer` name
each other; `link` and `new decision --answers` write both, and one without the other is an error
(`M014 one-sided-answer`).

**Assumption**: core, `statement`, `grade`, `signpost`, `verdict` (absent when open;
`{"confirmed": {"on": DATE}}` or `{"refuted": {"on": DATE}}`).

**Spike**: core, `aim`, `ends` (a point), `report` (optional report id).

**Check-in** (`check-ins/NNN.json`, id `CHK-NNN`): core, `understanding` (`asked`, `answered`:
the owner's answer from memory, `outcome`), `covers` (each item covered, with its revision at the
check-in). `new check-in` writes it active at once. The covered items are not citations: one that
changes never makes the check-in due, and makes it stale for that item (shown by `show` and the
views). The whole of `understanding` and `covers` is the revision; the texts are prose. A review
that a release starts holds `release` in place of `understanding`: `version`, and `verdicts`, the
answer for each covered item answered so far (`locked`, with `lock_in` or `risk` where the review
corrected it). `release VERSION` writes it proposed, covering each live decision and requirement
that is not locked, that no release review covers at its revision now, and whose policy does not
set `release_review` to `none`; `release answer` records answers and sets it active once every
covered item has one. Only check-ins of `understanding` count towards due check-ins.

```json
{
  "title": "STORE after the lock rework",
  "status": {"active": {"since": "2026-12-10"}},
  "understanding": {"asked": "Why is a second writer refused rather than kept waiting?",
                    "answered": "A wait could hang a hook; refusing says so at once.",
                    "outcome": "Understood; did not recall where the lock file sits."},
  "covers": {"STORE-D006": "8a1c0e2f9b3d", "STORE-R010": "77d0c1aa2e4f"}
}
```

## `.retired/<kind>.json`

```json
{
  "items": {"CORE-R003": { …the item, status retired… }},
  "tombstones": {"CORE-R004": {"since": "2026-11-25", "fate": {"moved_to": "AUTO-R001"}},
                 "CORE-R005": {"since": "2026-11-25", "fate": "erased"}}
}
```

An id held twice (live and retired, or live and tombstoned) is an error (`M002`).

`spottor move ID [--to AREA]` gives an item the next id of its kind in the target area (its own
without `--to`), rewrites every mention of the old id (every JSON string or map key that is
exactly the old id, in every item, `area.json` and `spec.json`; prose that names the id inside a
sentence is left as written), and leaves the tombstone `{"fate": {"moved_to": NEW}}` under the old
id, so the old id leads to the item and is never given again. A tombstone that led to the old id
is shortened to lead to the new one. `spottor move --collisions [--onto REV]` renumbers each item
this branch added whose id the main branch holds for a different item (compared by canonical
bytes): it takes the next number neither side has given, its mentions follow, and no tombstone is
left (the id was provisional and is the main branch's item's).

## `spec.json`

```json
{
  "format": {"version": "0.2.0"},
  "title": "spottor",
  "settings": {"word_limit": 25, "wait": "4w"},
  "subjects": {"product": "spottor", "systems": ["git"]},
  "dimensions": {"contention": {"included": "DIM-002"},
                 "cpu-load": {"excluded": "Out of scope by choice …"},
                 "memory-pressure": {"excluded": "@no-files"}},
  "reasons": {"no-files": "The area reads and writes no files …"},
  "events": {"second-user": {"how_you_will_know": "A second user opens an issue.",
                             "backstop": "2027-06-01", "fired": "2027-02-01"}},
  "autonomy": {"ceiling": "autonomous", "work": "autonomous",
               "kinds": {"decision": {"ceiling": "recommend", "work": "recommend:agent_first"}},
               "context": {"ceiling": "autonomous"}},
  "policies": {"high": {"ceiling": "recommend", "work": "options:owner_first",
                         "lints": {"requirement-not-built": "deny"},
                         "evidence": {"grounds": "medium", "owner_decides": true, "full_context": true},
                         "checkins": true, "review_every": "8w", "release_review": "owner"}},
  "checkins": {"areas": ["STORE"], "due_after": 20, "due": "note"},
  "releases": {"done": [{"version": "1.4.0", "date": "2027-01-10", "base": "bd4b004e…"}],
               "planned": ["1.4.1", "2.0.0"]},
  "criticality": {"level": "low", "cost": "A bug costs rework, not data."},
  "writes": [ … ]
}
```

`format.version` is a semantic version of any form (pre-release and build parts included) and is
read first. A build reads a newer version only within its caret range, as cargo matches a
dependency: the numbers up to and including the first that is not zero stay the same, so a 0.1.0
build reads 0.1.7 but not 0.2.0 or 1.0.0. One outside it is refused with `S003 newer-format`. One
within it only adds fields: the build reads the spec, skipping the fields it does not know, and
refuses to write it (and `fmt` leaves it as it is). An older version is read as the build's own.
Until spottor is first published the version stays below 1.0.0: a change older builds cannot read
moves the second number (0.1.0 to 0.2.0), one that only adds moves the third. `init` records the
build's version. A write records the oldest version that holds what the spec then holds, and never
lowers the recorded one: a 0.1.0 spec stays 0.1.0, which 0.1.x builds still read, until a write
gives a guard an anchor, which records 0.2.0. Core dimensions (keys of `dimensions`): `clock-jump`, `contention`, `cpu-load`,
`disk-full`, `malformed-input`, `memory-pressure`, `power-loss`, `process-crash`. A reason written
`@key` names a shared reason in `reasons`. `wait` is `Nd` or `Nw`. `autonomy` holds a ceiling
and a working mode (`work`), each of which a kind may change; the working mode tells the agent how
to work below the ceiling and is never written into a record. The most specific layer's working
mode holds (area kind, area, spec kind, spec), and `spottor guide` prints the working mode and
ceiling in force for each scope. The ceiling in force caps the working mode in force: below a
lower ceiling the agent works at the ceiling's rung, in the order the working mode names (agent
first for `autonomous`). A write above its working mode is taken, with a note. A write that sets
a working mode above the ceiling in force where it sets it is refused; lowering a ceiling never
is. A write that names no mode records `autonomous`. `autonomy.context` (and the same in an area) holds only the ceiling of a write of
context, apart from the kinds and the risk policies: the strictest of the area's and the spec's,
else `autonomous`.

`policies` maps a level of risk to what the spec asks of the items at that level; a level with
no entry changes nothing, and every field of an entry is optional. A policy reaches each item in
an area of its level, a requirement of its level, and an area of its level; nothing spec-wide.
Where two reach an item (its area's and a requirement's own), each field takes the strictest.
`ceiling` lowers the ceiling there; `work` lowers the working mode where it is stricter than the
setup's, and the ceiling caps it as any. `lints` raises diagnostics, by code, name or group as in
`[lints]`, to `warn` or `deny`, never to `allow`: the level reported is the higher of the
configuration's and the policy's (an item's own `allow` still drops it). `evidence.grounds`
makes a decision resting on an assumption or report graded below it `A006
grounds-below-policy`; `evidence.owner_decides` makes a decision taken on the owner's behalf
`A007 decided-for-owner`; `evidence.full_context` asks a decision for every level of its context
and makes `M015 missing-context` an error for it. `review_every` (a wait, `8w`) brings an item
back for review (`R001`) once that long has passed since it was last created, amended or
reviewed. `checkins` says that check-ins cover the level. `release_review` says who answers the
review a release starts of the items at that level: `owner` (an answer at `autonomous` or
`delegated` is refused), `agent` (anyone; the same as unset) or `none` (no review asks about
them); a later value is the stricter. `amend spec --policy LEVEL` changes
a policy; easing any field, or dropping a policy, is a loosening. A write that sets a policy or
raises a risk adds no error by that alone: the transaction counts the errors before under the
policies and risks after.

`checkins` (optional; absent, check-ins are off) sets the check-ins: `areas` names areas they
cover, and the areas of a risk whose policy has `checkins` are covered too. An area is due a
check-in once `due_after` of its live items are covered by no live check-in at their revision
now. `due` says what due does: `nothing` (the views show it), `note` (a note after each write and
at the end of `check`) or `warning` (`A008 checkin-due` on the area, and the note after each
write). `amend spec --checkins-...` changes it; turning it off, dropping an area, a larger
`due_after` or a lesser `due` is a loosening.

`releases` (optional) holds the releases `done`, oldest first, each with its `version`, the
`date` it was recorded and `base`, the commit git's `HEAD` named then (absent outside git), and
the releases `planned`. Every version is a semantic version without pre-release or build part.
`spottor release VERSION` records one: the first takes any version (an existing code base notes
the version it is at; nothing is locked by it); a later one must be the next patch, minor or
major of the last, where before 1.0.0 the first number that is not zero counts as the major
(cargo's rule: 0.4.1 to 0.4.2 is a minor, 0.4.1 to 0.5.0 a major). A release of a kind carries a
change to a locked item rated that kind or lower; `never` none. The release is refused, with
each reason (`--format json`: `{"refused": [{"item", "why"}]}`, exit code 1), while a locked item
changed that it cannot carry, or whose change is aimed at a later planned release. `release plan
VERSION` plans a next release of the last one (several at once); recording a release drops the
planned ones at or below it. Run `release` before tagging: the commit that adds the record is the
one to tag. `V001 locked-change-unplanned` reports a locked item that changed with no planned
release to carry it.

## `areas/CODE/area.json`

```json
{
  "name": "Item model",
  "purpose": "The kinds of item and their types …",
  "may_depend_on": ["REVIEW"],
  "subjects": ["index"],
  "risk": "low",
  "autonomy": {"ceiling": "autonomous", "work": "options:owner_first", "kinds": {}},
  "conditions": {"DIM-001": {"excluded": "@no-files"}, "DIM-002": "applies"},
  "deferrals": [],
  "writes": []
}
```

An item cites an item of another area only when its own area lists that area in `may_depend_on`
(`M007`). `subjects` names systems that the requirements of this area alone may name as their
subject, beside the product and the systems of `spec.json` (`L004`). An area's setup
sets any of `ceiling`, `work`, `kinds` and `context`; a write's ceiling is the strictest of the
layers (area kind, area, spec kind, spec). `new area` writes the first setup, and `amend area` and
`amend spec` change it.

## `dictionary.json`

```json
{
  "backstop": {
    "kind": {"noun": {"plural": "backstops"}},
    "definition": "An event that fires by itself at a date …",
    "status": "approved"
  },
  "defer": {
    "kind": {"verb": {"third": "defers", "past": "deferred", "past_participle": "deferred", "gerund": "deferring"}},
    "definition": "…",
    "status": {"deprecated": {"replacement": "postpone"}}
  }
}
```

Kinds: `{"noun": {"plural"?}}`, `{"verb": {…}}`, `{"adjective": {"comparative"?, "superlative"?}}`,
`"proper_noun"`, `"system"`. A term's revision covers its kind and definition. The repository's
plain vocabulary is a file `{"words": [...]}` at the path `[spec] vocabulary` names in
`spottor.toml`.

## `activity.log`

The periods in which an owner was active, one JSON object per line, ordered by time. Git merges it by union (`init` writes the `.gitattributes` line), so both sides' lines are
kept; a period is named by its owner and its start, and when a merge leaves two versions of one
period, reading keeps one: an ended one over an open one, the earlier end of two ended ones, the
later renewal of two open ones. A line that does not read makes the whole log malformed
(`S001`); spottor does not write it until it is fixed. Times are RFC 3339 in UTC, to the second.

```
{"period":{"owner":"nikessel","start":"2026-11-25T10:00:00Z","state":{"open":{"renewed":"2026-11-25T10:20:00Z"}}}}
{"period":{"owner":"nikessel","start":"2026-11-25T08:00:00Z","state":{"ended":{"at":"2026-11-25T08:30:00Z","by":"timeout"}}}}
```

- `state`: `{"open": {"renewed"}}` (the last toggle on; the timeout runs from it) or
  `{"ended": {"at", "by"}}`, `by` one of `toggle`, `timeout` (ended at `renewed` plus the timeout,
  written at the next toggle), `switch` (the owner began work on another spec).
- Overlapping periods of one owner are `A002 overlapping-periods` (a warning; set the level in
  `[lints]`).

The current spec is named in `.git/spottor/current-spec` (its directory relative to the root).
`active on` sets it; a write to another spec switches it (ending the owner's open period there
with `switch` and opening one in the new spec), or is refused, as `[activity] other_spec` says.

## The views: `<spec>/views/`

Markdown rendered from the spec by `spottor render`, never edited by hand: `index.md` (counts,
what comes back, decisions taken on the owner's behalf least sure first, open questions),
`areas/CODE.md` (each area's items in full), `needs.md` (groups, needs, non-goals, dimensions,
spec-wide reports), `decisions.md`, `dictionary.md` and `trace.md` (each requirement with its
enforcers, anchors, the modes of its code and stale links), and `check-ins.md` (the areas
check-ins cover, how many of their items no check-in covers and whether each is due, then each
check-in with its covered items, stale ones marked), and `releases.md` (the releases done, each
planned release with the changes to locked items aimed at it, the changes no planned release can
carry, and the reviews releases started). They are a pure function of the spec, with no
date in them. They are generated, so they are not committed: `render` also writes
`views/.gitignore`, which tells git to ignore the whole directory. A write through the transaction
leaves the views alone, and `check` does not read them; run `render` again to bring them up to
date. It removes a page that names no part of the spec. Only `.md` files under `views/` are
views.

## Configuration: `spottor.toml`

At the repository root (or `.config/spottor.toml`, not both); a `spottor.toml` in a subdirectory
overrides key by key for the specs below it. Sections: `[spec]` (`vocabulary`, `main_branch`),
`[lints]` (`CODE|name|group = "allow"|"warn"|"deny"`; groups: `model`, `store`, `review`, `lang`,
`anchor`, `parse`, `auto`, `strict`, `pedantic`), `[output]` (`limit`, default 200
lines), `[govern]` and `[parsers]` (below), `[activity]`, `[compare]` for the areas that read them,
`[guide]` (`disagree = "direct" | "guided"`, default `direct`: the way to disagree the method guide
prints; `[guide.areas]`, `CODE = "direct" | "guided"`: an area that sets its own), `[context]` (below) and `[review]`. `spottor.example.toml` at the root of spottor's
repository sets every option to its default, held to the code by a test.

```toml
[context]                        # the words each level adds, for decisions and questions
summary = { max = 60 }           # built in: 60, 200, 400, 600; a level also takes `min`
[context.kinds.requirement]      # the same for one kind, over [context]; every kind other than
summary = { max = 30 }           # a decision or a question takes half of [context] by default
```


```toml
[review]
weak_below = "medium"        # a cited assumption or report graded below this is a weak ground
escalate_after = "2w"        # a deferral back this long, not acted on, is an error (off when left out)
[review.points]              # the wait before a grade comes back when its author names no point
very_low = "2w"              # built in: very_low 2w, low 4w, medium 12w, high 26w, very_high 52w
[review.kinds.assumption]    # the same for one kind (need, report, decision, ...), over [review.points]
low = "1w"
```

A due item (`R001 due-for-review`) is a warning; `due-for-review = "deny"` in `[lints]` makes due
items fail `check`, but never refuses a write (a change makes its citers due by design). With
`escalate_after` set, a deferral that came back that long ago or more and is still there is
`R006 deferral-overdue`, an error; a deferral back by an event whose date the spec does not keep (a
grade reached, an area built, another deferral gone) never turns. An unknown section is an error.

```toml
[govern]
dirs = ["src", "tests"]          # directories whose every file an item governs or a rule excludes
exclude = { "tests/fixtures/**" = "Inputs of tests, not product." }
ids_allowed = { "docs/**" = "The guide names spec ids on purpose." }

[parsers]
rs = { builtin = "rust" }        # the default
py = { custom = ["tools/spottor-python", "--fast"], timeout_ms = 5000 }
txt = "bytes"                    # every extension not named is read as bytes
```

A pattern holds `*` (within a path segment), `?` and `**` (any number of segments); a pattern
with none of them matches the path and everything below it. Each pattern gives a reason. A spec id
in a content file is an error unless `ids_allowed` covers the file; only ids the spec has given
count (live, retired or once given), and the spec's own directory is never scanned. A custom
parser's `timeout_ms` (default 10000) bounds each answer.

`[activity]` (all optional; a wrong key or value is `A003 activity-config`):

```toml
[activity]
timeout = "30m"         # an open period ends this long after the last toggle on: Nm, Nh or "off"
enforce = "off"         # a write at a mode other than autonomous while no owner is active:
                        # "off" (allowed), "warn" (a warning after the write), "refuse"
other_spec = "switch"   # a write to a spec other than the current one: "switch" or "refuse"
```

The ceiling of a write is the strictest of the spec's ceiling, its kind's, the area's, the area
kind's, and the `ceiling` of the policies of the area's risk and of the item's own risk
(requirements). An item
whose last content write (created or amended) is above the ceiling in force now, with no review
after it, is `A001 above-ceiling` (a warning: a ceiling lowered later brings it back for review).
An unknown mode is above no ceiling. An item whose last content write is at an unknown mode, with
no review at a known mode after it, or a requirement naming code whose record has an unknown
mode, is `A004 unknown-mode-under-ceiling` where its ceiling is below `autonomous`: a warning by
default; set it to `"deny"` in `[lints]` and such a write is refused, as any write that adds an
error is.

spottor's own state lives in the git directory of the working tree: `.git/spottor/lock` (the
write lock), `.git/spottor/check-output.*` (long output), `.git/spottor/history/` (a spec read
out of git for `check --base` or `move --collisions`, removed when the command ends) and
`.git/spottor/cache/parse/<parser>/<blob id>.json` (what a parser found in a file, by the file's
blob id; an entry that does not read is reported as a warning and built again) and
`.git/spottor/index` (below). In a linked
worktree, its own git directory. With no git repository, the same files live in `.spottor/` at the
root: the directory holding the nearest `spottor.toml` (or `.config/spottor.toml`), else the
directory the command runs in. Only the commands that read history (`check --base`,
`move --collisions`) need git; they say so when it is absent.

The main branch (whose ids are final) is `[spec] main_branch`, else found locally: `origin/HEAD`
(as `git clone` records it), then a branch `main`, then `master`.

## Anchors: selectors and hashes

**Code records.** `code.json` holds one record for each piece of anchored code, keyed by its
selector, however many requirements name it: the hash of its content as reviewed, and the mode it
was written at.

```json
{
  "src/auto/code_mode.rs::record_code": {"hash": "154d94c5d40e…", "mode": "autonomous"}
}
```

A hash is 12 to 64 lower-case hex digits. A requirement that names a selector with no record is an
error (`C011 code-record-missing`), and so is a record that no requirement names, live or retired
(`C012 code-record-orphan`); a guard's enforcer anchor names its record as a requirement's does. `anchor` makes the record when it first names the code, with the mode
`--code-mode` declares, else the mode of the write, else `autonomous`; code that already
has a record keeps its hash and its mode unless `--code-mode` is given. A mode above the ceiling
of any live requirement that names the code is refused. `--remove` drops the record once no
requirement names the code. A record holds no history; git has it.

A selector names content relative to the repository root (`/` separators, no `.` or `..`). On
the command line a selector is read from the directory where spottor runs, its `.` and `..`
resolved by their text alone (`../lib.rs::f` typed in `src/cli` is stored as `src/lib.rs::f`); one
that leads outside the root is refused, and `lint:NAME` names a lint of the root manifest wherever
it is typed. A lint of a dylint library is named in the crate root that sets its level, as
`FILE::lints::LIB::NAME`; a real item at that path in the file is the item, not the lint:

| selector | selects | hash |
|---|---|---|
| `src/store/` | a directory and everything in it | git's tree id |
| `src/store/lock.rs` | a file | git's blob id |
| `src/store/lock.rs:10-20`, `README.md:7` | lines, 1-based, inclusive | blob id of the lines' bytes |
| `docs/guide.md#install` | a markdown heading and its section, up to the next heading of the same or a higher level | blob id of the section's bytes |
| `src/store/lock.rs::Lock::acquire` | a named part, found by the file's parser | blob id of the part's text |
| `Cargo.toml::lints::clippy::unwrap_used` | a lint in the manifest's `[lints]` (`lint:clippy::unwrap_used` on the command line) | blob id of `clippy::unwrap_used = deny` |
| `src/main.rs::lints::dev_lints::string_error` | a lint of the dylint library `dev_lints`, at the level the crate root's last `#![cfg_attr(dylint_lib = "dev_lints", LEVEL(string_error, ..))]` sets | blob id of `dev_lints::string_error = deny` |

A heading slug is GitHub's: lower case, spaces to `-`, punctuation dropped; a repeated heading
takes `-1`, `-2`. The files are those git lists (tracked and untracked, not ignored), or every
file but `.git` where there is no git repository; a file's mode (executable, symlink) counts in a
tree as in git.

**As git would store it.** Every hash is in the repository's object format: SHA-1, or SHA-256 in
a repository made with `git init --object-format=sha256` (`extensions.objectFormat`), whose ids
are 64 hex digits. A file is hashed after git's filters, as `git add` would store it: line
endings, `ident`, a working-tree encoding, a filter driver such as Git LFS. A part of a file
(lines, a heading, a parsed part) is cut from that content, so a file checked out with CRLF line
endings hashes as one with LF. Git hashes the files (`git hash-object --stdin-paths`); the
content of a file its filters change is read back from git's object store. Without git, a file's
bytes are hashed as they are.

**The index.** A file is read and hashed again only when it no longer looks as it did: its size,
times, inode and mode, as git's index keeps them. Where git's index has the file looking the
same, its id is taken from there; else from spottor's own index, `.git/spottor/index`, in git's
index format (version 2; `GIT_INDEX_FILE=.git/spottor/index git ls-files --stage` lists it),
which holds each file spottor hashed that git's index did not have. An entry that changed in the
same tick as the index was written is hashed again, as git does. The index holds a fingerprint
of what decides git's filters (the object format, `core.autocrlf`, `core.eol`, `filter.*` and
the other settings of filters, and every attributes file); when it changed, every file is hashed
again. An index that does not read is built again from the content, with a warning
(`S006 index-problem`). A part's hash needs no read of its file either: the parse cache holds
the parts by the file's blob id. The check for spec ids in content still reads every file it
scans.

**Rust parts.** The path within the file, outermost first: `module::Item`, `Enum::Variant`,
`Struct::field`, `Trait::method`, and an impl block as `<Type>` or `<Type as Trait>`, its items as
`<Type>::method`. On the command line `Type::method` also finds the method in an impl of `Type`
(the inherent impl first; several trait impls are ambiguous), and generic arguments and path prefixes may be left out; the
stored selector is written in full. Definitions of one path under different `cfg`s are one part.
A part's text is its tokens in a fixed layout, without comments, doc comments, lint attributes
(`allow`, `warn`, `deny`, `forbid`, `expect`), rustfmt attributes, and what rustfmt adds or removes
(trailing commas, the braces round a single match-arm or closure expression, a final `;` after
`return`, `break`, `continue`, the order of `use` and `mod x;` declarations). So a formatter run, a
comment and a lint level are never drift. A test is a function with an attribute whose last path
segment is `test`. A lint enforcer must be `deny` or `forbid` in `[lints]` or `[workspace.lints]`,
or, for a dylint lint, in its crate root's `cfg_attr` (`P003 lint-not-denied`, whose help gives the
line to write); a lint at `warn` enforces nothing.

**Drift.** An anchor whose content no longer matches the hash of its record has drifted, until
`spottor anchor ID --review` records the current hashes; a record is shared, so the review clears
the drift for every requirement that names the code. `check --fix` moves the record to the new
selector and rewrites every live requirement that names it. The report shows the diff from the reviewed content when
git holds it (spottor stores the content of each anchor in git's object store when it anchors or
reviews). A range, section or part found once elsewhere, or a file git saw renamed (staged or
committed, unchanged), is reported as moved, and `check --fix` writes the new selector; found at
several places, it is drift and not guessed.

## Custom parsers

A custom parser is a program spottor starts at most once per run, in the repository root, and
speaks to in lines of JSON over its standard input and output. It runs only once the user allowed
it (`spottor allow-parser EXT`), which records the repository, the extension, the command and the
blob ids of the program files the command names in `$XDG_CONFIG_HOME/spottor/allowed-parsers.json`
(`~/.config/…`); a changed program must be allowed again. A parser that fails or times out on three
files in a row is stopped for the run, and the rest of its files are unreadable.

```
→ {"hello":{"protocol":1}}
← {"hello":{"protocol":1}}
→ {"read":{"id":1,"path":"tools/a.py","text":"def main():\n    pass\n"}}
← {"id":1,"parts":[{"path":["main"],"first_line":1,"last_line":2,"test":false,"tokens":["def","main","(",")",":","pass"]}]}
← {"id":2,"error":"line 3: unexpected indent"}
```

A part's text, and so its hash, is its tokens, one per line; the parser decides which tokens count
(so a comment or layout change need not drift). Answers are cached by the file's blob id.
