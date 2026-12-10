# Non-goal

## What it is

A non-goal says what the product will not do (`WONT-NNN`). It exists to stop a capable builder from
adding what the needs seem to invite but the owners do not want. Requirements may refine a non-goal
to say how the product keeps out of it.

## Rules for writing one

- Write only what a builder would likely do unasked. A list of everything the product does not do
  is noise.
- State it as "<subject> SHALL NOT ...", and give the inference a builder would draw in the
  context: why it seems wanted, and why it is not.
- One thing per non-goal.
- Give it guards: each a sentence naming what a builder would likely add unasked, which the
  non-goal blocks (`M013 non-goal-without-guard` when it has none).
- Where something fails when a builder adds what a guard names (a lint, a test), anchor the guard
  to it: `spottor anchor WONT-NNN/gN --enforcer CLASS:SELECTOR`, `N` counting from 1. A guard takes
  only enforcer anchors; its anchors drift and are reviewed as a requirement's are. A guard with
  none stays a sentence.
