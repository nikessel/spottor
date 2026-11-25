# Session 2, batch 9: spottor's areas

Topic: the plan fixes the areas in sessions 1 and 2, once the needs show where the parts lie, and
the item model's decisions cannot be written until an area exists (0.6.0 puts every decision,
question and requirement in an area). nikessel answers first (F25). The autonomy of each area is
asked with it (F1). 0.6.0's area codes are 2 to 6 capital letters; an area lists the areas it may
depend on, with no loop.

## Q1. All areas now, or each when its session comes

- **A. All now,** one per remaining topic, with their dependencies.
- **B. Only the item model's area now;** each other area is added by the session that needs it.
- **C. A coarse few now** (model, checks, command line), split later as they grow.

**Recommendation:** B. nikessel's own rule (batch 3, batch 6) is that areas come from what is
known, and are added and removed as the spec lives; the later sessions are where the rest of the
parts show. A guesses seven areas from session titles. C splits later, and a split renumbers every
item that moves.

## Q2. The areas, if named now (prompts, not a list to pick from)

From the plan's topics: the item model (kinds, links, grades, lifecycle); words (the controlled
language); grounds (staleness, events, due); code (anchors, enforcers, profiles, fences); storage
(files and formats); the command line (commands, guides, diagnostics, configuration); views (the
rendered spec). Ids, provenance and conditions could each be their own area or sit in one of these.

**Recommendation:** for B, one area now: `MODEL`, "Item model": the kinds, their lifecycle, the
links between them and the grades.

## Q3. The autonomy of each area (F1)

- **A. `options:human_first` for spec and code,** as the plan sets every area.
- **B. As A, with mechanical areas** (storage, the command line's plumbing) relaxed when they come.

**Recommendation:** A for `MODEL`: it is all judgement. Each later area is asked when it is added.

## Answers (2026-11-25)

- **Q1:** create spottor's areas now, but only those for what has been discussed so far.
  **Recommendation B changes in part:** more than the one area if the discussion covers more.
- **Q2:** nikessel asked the agent to propose the areas.
- **Q3:** asked once the areas are agreed.

## The agent's proposal

Three areas, from what sessions 1 and 2 settled. Words (session 3), storage (10), ids (9),
configuration (11) and the rest come with their sessions.

| Code | Name | Holds | May depend on |
| --- | --- | --- | --- |
| `GRADE` | Grades | the IPCC confidence and likelihood types, their definitions, likelihood only at high confidence and above, what counts as a fall, and their `guide` text | none |
| `MODEL` | Item model | the kinds, one type each; the one lifecycle and kind data beside it; retirement and hiding; parents and the other links; which statements carry a grade; user groups; reports and spikes; findings; a requirement always in an area | `GRADE` |
| `EVENT` | Events and waits | the generic event; deferral and waits; chains with no cycles and their backstops; review points; due; a lowered grade bringing what cites it back | `MODEL`, `GRADE` |

Why three and not one:

- **Each has its own words (F38).** In `GRADE`, "confidence" and "likelihood" carry the IPCC's
  meanings, which differ from everyday use. In `EVENT`, "due", "wait" and "backstop" are its own.
- **Each is a part of the code.** `GRADE` is two small types reused everywhere; `MODEL` the
  item and link types; `EVENT` what decides that something is due.
- **The dependencies run one way.** A wait is held by `EVENT`, not `MODEL`, so the item model does
  not know about events and no loop forms: events read items and grades, items read grades.

The main alternative: `GRADE` folded into `MODEL`, two areas. Smaller, but the IPCC words would
then be the item model's words, and the scale is reused beyond items (the `guide` text, reports).

## nikessel on the proposal (2026-11-25)

`GRADE` is probably too small to be an area. Another split: one area for all the types and their
relationships (grades and events included), and one for the logic of how they interact: what
triggers what. The logic depends on the types, and the types do not depend on how they are used.
On reading the reasons: a split by vocabulary may be better, and a wide model area would grow a
lot over time. The agent is to weigh both.

## The agent's revised proposal

- **The vocabulary argument for `GRADE` is weak.** Under F38 an area reads only its own words and
  the spec's. "Confidence" and "likelihood" are used in all three proposed areas with one meaning,
  so they are spec words, not `GRADE`'s. What `GRADE` would own is two small types and one rule.
- **nikessel's split holds for what exists now.** The words of the logic ("due", "fires",
  "backstop", "falls") are used there and hardly anywhere else, so it is a real vocabulary split
  as well as a layer.
- **Growth is met by topic areas later.** Sessions 3 to 11 each add an area holding both the types
  and the logic of its topic (words, code, storage, the command line), so the model area does not
  take every later type.

| Code | Name | Holds | May depend on |
| --- | --- | --- | --- |
| `MODEL` | Item model | the kinds and links as types, waits and events included; the one lifecycle; the grade types, with a likelihood only at high confidence and above; which statements carry a grade; user groups, reports, spikes, findings | none |
| `REVIEW` | Review | what brings an item back: a changed revision, a fallen grade, an event firing; chains and backstops; due; the check that an item on weak grounds waits or says why not | `MODEL` |

**On the words (nikessel, 2026-11-25):** the words of both areas are spec words until one needs a
second definition; an area holds a word only where it is ambiguous (F38). So the split into
`MODEL` and `REVIEW` rests on types against logic and on the code, not on vocabulary.

**Agreed (2026-11-25):** two areas, `MODEL` (Item model) and `REVIEW` (Review), `REVIEW` depending
on `MODEL`, as in the revised table. Their autonomy (Q3) is asked in batch 10, with their risk and
dimensions.
