# Area

## What it is

An area groups the requirements, decisions, questions, assumptions, spikes and reports of one
subject, under a code of capital letters (`MODEL`, `CLI`). It names its purpose, its risk relative
to the spec, the areas its items may cite, its autonomy setup and its answers to the dimensions.
It is not an item: it has no state in the lifecycle, and is in force once made.

## Rules for writing one

- Give it one purpose, in a sentence that tells a reader what belongs in it and what does not.
- Name the areas it may depend on; its items cite nothing else (`M007 citation-across-areas`), and
  each named area exists (`M010 unknown-area-dependency`).
- Set its risk: how much harm a mistake in it would likely do, relative to the rest of the spec,
  over the life the spec is written for. The policy the spec sets for that level reaches every
  item in it. Set its autonomy only where it differs from the spec's.
- Declare in `subjects` the systems that only its requirements name; a system that requirements of
  several areas name goes in `spec.json`, where every area reads it.
- Answer each dimension: it applies, or why not.
