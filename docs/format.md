# spottor's on-disk format (format version 1.0)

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
- **Enums** are `snake_case`. A unit variant is a string (`"cheap"`); a variant with data is an
  object with one key (`{"options": "human_first"}`, `{"proposed": {"since": "2026-11-25"}}`).
- **Dates** are `YYYY-MM-DD`.
- **Ids:** spec-wide `NEED-NNN` (need), `WONT-NNN` (non-goal), `DIM-NNN` (dimension),
  `GROUP-NNN` (user group), `EV-NNN` (spec-wide report); in an area `AREA-RNNN` (requirement),
  `-DNNN` (decision), `-QNNN` (question), `-ANNN` (assumption), `-SNNN` (spike), `-ENNN` (report).
  At least three digits, no extra leading zeros. An area code is 1 to 6 capital letters or digits,
  starting with a letter, and not `NEED`, `WONT`, `DIM`, `GROUP` or `EV`. The next number of a kind
  is the highest ever given (live, retired, tombstoned, moved to, unreadable) plus one; it is never
  stored.
- **Revisions** are the first 12 hex digits of a blake3 hash over the compact JSON of an item's
  meaning-bearing fields (sorted keys). Title, rationale, history and layout are not part of it.
  Per kind: need, non-goal `statement`; group `description`; dimension `kind`, `meaning`,
  `degrees`; report `content`, grade; requirement `statement`, `enforcers`; decision `ruling`,
  chosen key; question `question`, `answer`; assumption `statement`, grade, `verdict`; spike `aim`.
  A grade's part is its confidence and likelihood, never its review point.

## Layout

```
<spec>/spec.json                 the setup (below); a directory holding it is a spec
<spec>/dictionary.json           spec terms (always present, `{}` when empty)
<spec>/findings.md               loose findings, no ids (optional)
<spec>/needs/NNN.json            needs
<spec>/non-goals/NNN.json        non-goals
<spec>/groups/NNN.json           user groups
<spec>/dimensions/NNN.json       dimensions
<spec>/reports/NNN.json          spec-wide report sidecars; the markdown beside it, named in `file`
<spec>/areas/CODE/area.json      an area (required for each area directory)
<spec>/areas/CODE/dictionary.json   the area's terms (always present)
<spec>/areas/CODE/findings.md    the area's findings (optional)
<spec>/areas/CODE/{requirements,decisions,questions,assumptions,spikes,reports}/NNN.json
<spec>/activity.log              the activity log (optional; below)
<spec>/.gitattributes            `activity.log merge=union`, written by `init`
<spec>/.retired/<kind>.json      retired items and tombstones of one kind:
                                 need, non-goal, group, dimension, report, requirement,
                                 decision, question, assumption, spike
```

A live item is in its own file, named by its number. A retired item (status `retired`) lives only
in `.retired/<kind>.json`. Any other file in these directories is reported (`S005 stray-file`).

## Shared shapes

**Core** (flattened at the top of every item file):

```json
"title": "No cycle of parents",
"status": {"proposed": {"since": "2026-11-25"}},
"rationale": ["Why, in prose."],
"deferrals": [{"act": "build", "until": {"date": "2027-01-25"}, "reason": "One sentence."}],
"writes": [{"date": "2026-11-25", "act": "created", "mode": {"options": "human_first"},
            "author": {"person": {"name": "nikessel"}}}]
```

- `status`: `{"proposed": {"since"}}`, `{"active": {"since"}}`, `{"later": {"since"}}`,
  `{"retired": {"since", "cause"}}`. `cause`: `{"superseded_by": "ID"}`, `"deleted"`,
  `"answered"`, `"finished"`, `"abandoned"`, `"refuted"`, `{"other": "free text"}`.
- `writes[].act`: `created`, `amended`, `status`, `linked`, `unlinked`, `reviewed`, `deferred`,
  `moved`, `setup`.
- **Mode:** `"facts_only"`, `{"options": "agent_first"|"human_first"}`,
  `{"recommend": "agent_first"|"human_first"}`, `"autonomous"`, `{"unknown": "why"}`.
  A **rung** (a ceiling) is `facts_only`, `options`, `recommend` or `autonomous`.
- **Author:** `{"person": {"name"}}` or
  `{"agent": {"name", "model", "acting_for", "delegation": "delegated"|"kept"}}`.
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
  "title": "A developer can explain the product",
  "status": {"active": {"since": "2026-11-25"}},
  "statement": "A developer can explain, from the spec, what the product does and why.",
  "serves": {
    "GROUP-001": {"revision": "e457b1899dee",
                  "grade": {"confidence": "high", "likelihood": "likely", "review": {"date": "2027-01-25"}}}
  }
}
```

**Non-goal**: core, `statement`. **Group**: core, `description`. **Dimension**: core, `kind`
(`load`|`fault`), `meaning`, `degrees` (list, mildest first).

**Report** sidecar (`reports/NNN.json`): core, `file` (the markdown's name in the same directory,
such as `briefing-02-item-model.md`), `grade`, `content` (12-hex blake3 of the markdown when last
reviewed).

**Requirement** (`areas/CODE/requirements/NNN.json`): core, `statement`, `parents`, `risk`
(`low`|`medium`|`high`|`critical`), `lock_in` (`cheap`|`costly`|`one_way`), `enforcers`,
`anchors`, `cites`, `code_mode` (a mode).

```json
  "parents": [
    {"parent": "NEED-016", "revision": "fcd46c7bb94b"},
    {"parent": "CORE-R002", "revision": "0123456789ab", "reason": "It also covers this part."}
  ],
  "risk": "low",
  "lock_in": "cheap",
  "enforcers": ["construction", {"test": {"why_not_stronger": "A cycle is a property of the graph."}}],
  "anchors": {"implementation": [{"selector": "src/model/checks.rs", "hash": "…"}], "enforcer": []},
  "cites": {"decisions": {"CORE-D006": {"revision": "3855c3798dc9"}}},
  "code_mode": {"unknown": "not built yet"}
```

At least one parent; the first holds no `reason`, each later one must (`M005`). A parent is a
need, a non-goal or a requirement. Enforcers: `"construction"`, or `{"analysis"|"test"|"inspection":
{"why_not_stronger": TEXT}}`. An anchor `hash` is 12 to 64 lower-case hex digits.

**Decision**: core, `ruling`, `chosen` `{"key", "summary", "because"}`, `rejected`
`{KEY: {"summary", "because"}}`, `lock_in`, `grounds` (citations), `context` (list),
`answers` (a question id, optional), `on_behalf` (optional):
`{"of": "nikessel", "grade": GRADE, "why": "One sentence."}`.

**Question**: core, `question`, `options` `{KEY: {"summary"}}`, `answer` (optional):
`{"decision": ID}` or `{"text": "..."}`.

**Assumption**: core, `statement`, `grade`, `signpost`, `verdict` (absent when open;
`{"confirmed": {"on": DATE}}` or `{"refuted": {"on": DATE}}`).

**Spike**: core, `aim`, `ends` (a point), `report` (optional report id).

## `.retired/<kind>.json`

```json
{
  "items": {"CORE-R003": { …the item, status retired… }},
  "tombstones": {"CORE-R004": {"since": "2026-11-25", "fate": {"moved_to": "AUTO-R001"}},
                 "CORE-R005": {"since": "2026-11-25", "fate": "erased"}}
}
```

An id held twice (live and retired, or live and tombstoned) is an error (`M002`).

## `spec.json`

```json
{
  "format": {"version": "1.0"},
  "title": "spottor",
  "settings": {"word_limit": 25, "wait": "4w"},
  "subjects": {"product": "spottor", "systems": ["git"]},
  "dimensions": {"contention": {"included": "DIM-002"},
                 "cpu-load": {"excluded": "Out of scope by choice …"},
                 "memory-pressure": {"excluded": "@no-files"}},
  "reasons": {"no-files": "The area reads and writes no files …"},
  "events": {"second-user": {"how_you_will_know": "A second user opens an issue.",
                             "backstop": "2027-06-01", "fired": "2027-02-01"}},
  "autonomy": {"default": {"options": "human_first"}, "ceiling": "autonomous",
               "kinds": {"decision": {"ceiling": "recommend"}}},
  "risk_binding": {"high": "recommend", "critical": "options"},
  "criticality": {"level": "low", "cost": "A bug costs rework, not data."},
  "writes": [ … ]
}
```

`format.version` (`MAJOR.MINOR`) is read first. A newer major than the build knows is refused
with `S003 newer-format`. A newer minor only adds fields: the build reads the spec, skipping the
fields it does not know, and refuses to write it (and `fmt` leaves it as it is). Core dimensions (keys of `dimensions`): `clock-jump`, `contention`, `cpu-load`,
`disk-full`, `malformed-input`, `memory-pressure`, `power-loss`, `process-crash`. A reason written
`@key` names a shared reason in `reasons`. `wait` is `Nd` or `Nw`.

## `areas/CODE/area.json`

```json
{
  "name": "Item model",
  "purpose": "The kinds of item and their types …",
  "may_depend_on": ["REVIEW"],
  "risk": "low",
  "autonomy": {"default": "autonomous", "ceiling": "autonomous", "kinds": {}},
  "conditions": {"DIM-001": {"excluded": "@no-files"}, "DIM-002": "applies"},
  "deferrals": [],
  "writes": []
}
```

An item cites an item of another area only when its own area lists that area in `may_depend_on`
(`M007`). The resolved default mode of a write is the most specific layer that sets one (area
kind, area, spec kind, spec); its ceiling is the strictest of them.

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

The periods in which a human was active and the check-ins, one JSON object per line, ordered by
time. Git merges it by union (`init` writes the `.gitattributes` line), so both sides' lines are
kept; a period is named by its human and its start, and when a merge leaves two versions of one
period, reading keeps one: an ended one over an open one, the earlier end of two ended ones, the
later renewal of two open ones. A line that does not read makes the whole log malformed
(`S001`); spottor does not write it until it is fixed. Times are RFC 3339 in UTC, to the second.

```
{"period":{"human":"nikessel","start":"2026-11-25T10:00:00Z","state":{"open":{"renewed":"2026-11-25T10:20:00Z"}}}}
{"period":{"human":"nikessel","start":"2026-11-25T08:00:00Z","state":{"ended":{"at":"2026-11-25T08:30:00Z","by":"timeout"}}}}
{"checkin":{"author":{"person":{"name":"nikessel"}},"at":"2026-11-25T11:00:00Z","above_recommend":12}}
```

- `state`: `{"open": {"renewed"}}` (the last toggle on; the timeout runs from it) or
  `{"ended": {"at", "by"}}`, `by` one of `toggle`, `timeout` (ended at `renewed` plus the timeout,
  written at the next toggle), `switch` (the human began work on another spec).
- `checkin.above_recommend`: the writes above recommend in the spec at the check-in; the reminder
  counts from it.
- Overlapping periods of one human are `A002 overlapping-periods` (a warning; set the level in
  `[lints]`).

The current spec is named in `.git/spottor/current-spec` (its directory relative to the root).
`active on` sets it; a write to another spec switches it (ending the human's open period there
with `switch` and opening one in the new spec), or is refused, as `[activity] other_spec` says.

## Configuration: `spottor.toml`

At the repository root (or `.config/spottor.toml`, not both); a `spottor.toml` in a subdirectory
overrides key by key for the specs below it. Sections: `[spec]` (`vocabulary`, `main_branch`),
`[lints]` (`CODE|name|group = "allow"|"warn"|"deny"`; groups: `model`, `store`, `review`, `lang`,
`anchor`, `auto`, `strict`, `pedantic`), `[output]` (`limit`, default 200 lines), and `[govern]`,
`[activity]`, `[compare]` for the areas that read them. An unknown section is an error.

`[activity]` (all optional; a wrong key or value is `A003 activity-config`):

```toml
[activity]
timeout = "30m"         # an open period ends this long after the last toggle on: Nm, Nh or "off"
enforce = "off"         # a write at a mode other than autonomous while no human is active:
                        # "off" (allowed), "warn" (a warning after the write), "refuse"
other_spec = "switch"   # a write to a spec other than the current one: "switch" or "refuse"
checkin_after = 20      # remind after this many writes above recommend since the last
                        # check-in; absent (the default) never reminds
```

The ceiling of a write is the strictest of the spec's ceiling, its kind's, the area's, the area
kind's, and `risk_binding` of the area's risk and of the item's own risk (requirements). An item
whose last content write (created or amended) is above the ceiling in force now, with no review
after it, is `A001 above-ceiling` (a warning: a ceiling lowered later brings it back for review).

spottor's own state lives in the git directory of the working tree: `.git/spottor/lock` (the
write lock) and `.git/spottor/check-output.*` (long output). In a linked worktree, its own git
directory.
