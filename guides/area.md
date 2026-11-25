# Area

## What it is

An area groups the requirements, decisions, questions, assumptions, spikes and reports of one
subject, under a code of capital letters (`MODEL`, `CLI`). It names its purpose, its risk relative
to the spec, the areas its items may cite, its autonomy setup and its answers to the dimensions.

## Rules for writing one

- Give it one purpose, in a sentence that tells a reader what belongs in it and what does not.
- Name the areas it may depend on; its items cite nothing else (`M007 citation-across-areas`), and
  each named area exists (`M010 unknown-area-dependency`).
- Set its risk relative to the spec, and its autonomy only where it differs from the spec's.
- Answer each dimension: it applies, or why not.
