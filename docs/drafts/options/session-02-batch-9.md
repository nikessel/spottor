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
