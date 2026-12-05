# Assumption

## What it is

An assumption (`AREA-ANNN`) is a claim about the world that the spec relies on but cannot prove
yet. It carries a grade (how sure, and when it comes back), a signpost (what would show it wrong)
and, once settled, a verdict: confirmed or refuted.

## Rules for writing one

- State the claim so that it can turn out false.
- Grade it: a confidence, with a likelihood only at high confidence or above
  (`M003 likelihood-below-high`), and a review point. Choose the point from how likely the claim is
  to change and what it costs if it does; prefer an event that would settle it to a date.
- Name the signpost: what you would see if it were wrong.
- When the grade falls or the claim is refuted, the items that cite it come back for review.
