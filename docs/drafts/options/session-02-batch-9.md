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
