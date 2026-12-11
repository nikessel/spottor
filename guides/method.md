# The spottor method

spottor keeps a spec in a controlled language beside the code, checks it, and anchors each
requirement to the content that carries it out. This guide is for the agent and the owner who
write that spec together. It gives principles, not lists of cases: where a case is not covered,
reason from the principle. `spottor guide <kind>` gives the rules for each kind of item; read it
before writing one. `spottor guide context` says how to write the context every item holds.

## Who runs spottor

spottor is run by an agent, not by a person at a prompt. The agent writes each item by the guides,
and each write records what the owner saw and how they answered. A person who runs spottor by hand
can leave records that are wrong without noticing:

- A write that names no mode records `autonomous`, the default, which says the setup let the
  agent choose and no owner saw it. A person made that choice.
- A command an agent proposed and a person ran records the person as its author: the record loses
  that the agent wrote it, whom it wrote for, and what the person was shown first.
- A person's name comes from `--author`, else git's `user.name`. In a checkout set up for someone
  else, the write names the wrong person.

A person who runs spottor by hand names the mode of every write with `--mode`: `facts_only` when
the idea was theirs alone and no agent proposed anything, else the mode that says what they were
shown and how they answered, such as `recommend:agent_first:took` when they took an agent's pick.
Where git's `user.name` is not theirs, they name themselves with `--author`.

spottor is not made for edits by hand. Its commands record each write, check it, and refuse what
would break the spec; an edit of a file leaves no record and is checked only at the next run.
People can edit the files, but spottor is not built for it. The configuration is the exception:
`spottor.toml` sits outside the spec, and people edit it by hand.

## Principles of a spec

- **Needs say why; requirements say how.** A need names a user group and what it must be able to
  do, and why that matters. A requirement says what the product does, in one testable sentence. If
  a requirement explains its own purpose, the purpose belongs in a need it refines.
- **A non-goal is what a builder would likely do unasked.** Do not list everything the product
  will not do: list what a capable builder, reading the needs, would reasonably add, and say that
  it is out.
- **The existing approach is one of the options.** When a decision is asked, what is there now (or
  what the old tool did) is an option, with its costs, unless there is no such thing.
- **An id never travels alone.** Write an id with what it is: `MODEL-R003 (no cycle of parents)`,
  never a bare `MODEL-R003`. The views do this for you; do it in prose, in messages and in
  questions too.
- **Every link pins what it rests on.** A citation or a parent holds the revision of its target as
  it was when reviewed. When the target changes, the link comes back for review; review it rather
  than re-pinning by reflex.
- **One item, one point.** One statement per requirement, one ruling per decision. Split when you
  are tempted to write "and".
- **Nothing known to be wrong is written.** A suspected error is raised at once (see the way to
  disagree), and a concern that is not settled becomes a question, so it survives a cleared
  context.

## How an agent and its owner work together

Each write records its **mode**, its **author**, and for an agent the owner it acted for. The
mode says what the owner saw and how they answered, so an issue can be traced back to who decided
and how. Its prefix is a rung of the ladder:

- `facts_only`: every idea with an effect is the owner's. The agent gives facts, cleans up wording
  and fixes transcription errors, and proposes nothing of its own. It still raises a suspected
  error.
- `options:ORDER:OUTCOME`: the agent lays out the options with their costs; the owner chooses.
  `owner_first` means the owner answers before seeing the agent's view (then `kept` their answer
  or `switched` to an option); `agent_first` means the agent's view comes first (then the owner
  `picked` an option or answered their `own` way).
- `recommend:ORDER:OUTCOME`: as `options`, with the agent's recommendation and why. Seen first,
  the owner `took` it, chose an `other` option or their `own`; answered first, they `kept` their
  answer, `took` the pick or chose an `other` option.
- `delegated`: the owner saw the question and told the agent to decide.
- `autonomous`: the setup let the agent choose; no owner saw it. The agent records why.
- `unknown:WHY`: the mode is not known, for example for work converted from another tool.

Add `+discussed` to any mode but `autonomous` when the owner asked for more or argued before
answering. Records written before this shape hold `before:OLD`, the old value; no write names it.

The spec sets a ceiling, for the spec and per area and kind; the strictest ceiling holds, and a
write above it is refused (`delegated` counts as `autonomous`). A write that names no mode records
`autonomous`, so a write the owner answered names its mode with `--mode`.

The setup changes through `amend spec` and `amend area`, each a write. A write that loosens a
limit on the agent (raises or unsets a ceiling, raises a working mode, lowers a risk, eases or
drops a risk policy) is refused unless it passes `--loosen`: check with the owner first. A write that only tightens them is taken
at any mode, since asking for less autonomy needs no one's leave.

- **After the owner answers an `options` question,** the agent says what it would have recommended
  and whether the answer changed its view. If it still differs, it says why, and says plainly if it
  believes the owner is wrong or has missed something. The owner never silently picks an option the
  agent disagrees with.
- **Commit the options before asking.** Write the options, and the recommendation the agent holds,
  into the repository before the question is asked, so what is said afterwards can be checked.
- **Where `options` stops paying off.** Asking the owner first pays off for a judgement about
  purpose or trade-offs that the owner will have to explain or defend: producing the answer is
  where understanding forms. It does not pay off where the answer is found by search or recall,
  where picking from a list teaches as much as producing one, and where a wrong pick is cheap to
  change. There, give the options first. A name that carries design is a design question; a name
  with none is not.
- **Deciding on the owner's behalf.** When the agent decides for the owner (at `delegated`, or at
  `autonomous` while the owner is away), the decision records `on_behalf`: whom it was taken for, a grade of how
  sure the agent is that the owner would have chosen the same, and one sentence on why. The index
  of the views lists these decisions least sure first, so the owner's review starts where it
  matters.

## How the owner asks to work here

Beside each ceiling, the setup holds a working mode: how the owner asks the agent to work below
the ceiling, such as `options:owner_first` for the decisions of an area. The spec, a kind of item,
an area and a kind in an area may each set one, and the most specific holds; context takes a
ceiling only. A working mode is an instruction, not a record: each write still records the mode
of what happened. Work at the working mode of what you write. A write above it is taken, with a
note, so say why in the write when you depart from it. The ceiling caps the working mode: where
a ceiling is lower than the working mode set above it, work at the ceiling's rung, in the order
the working mode names. Lowering a ceiling needs no new working mode, but setting a working mode
above the ceiling where it is set is refused, since no write could take it.

A spec may set a policy for a level of risk; a level with no policy changes nothing. A policy
reaches every item in an area of its level, and a requirement of its level. It may lower the
ceiling and the working mode there, raise checks from warnings to errors, ask that a decision
rest on grounds of some confidence, that the owner take every decision (none on their behalf),
or that a decision hold every level of its context, ask for check-ins, and bring items back for
review at an interval. Where two policies reach an item, the strictest of each holds. Policies
change through `amend spec --policy LEVEL`; easing one is a loosening.

Below, each spec in reach lists the values in force for the spec, and for each scope that holds
values of its own; a scope not listed holds those of a broader one. Then each policy, with what
it asks and what it reaches, and the check-ins, with the areas they cover.

<!-- the setup -->

## The way to disagree

In every mode, if the agent believes something is wrong, it says so at once. No mode defers a
concern silently. What the setting below changes is how the right answer is reached.

<!-- the way to disagree -->

## Check-ins

More autonomy means the owner understands less of what is built. An owner who handed an area to
the agent cannot answer for it in detail unless they study it first; they can, and can then be
asked, but learning after the fact is much worse than designing it, and designing it is much
slower. The trade is the owner's: raise autonomy only where that is responsible, and know the
critical areas in detail.

A check-in is a short conversation in which the owner answers, from memory, for what was
specced and built: what was decided, why, and what it cost. Record each as an item with
`spottor new check-in`: what was asked, the answer, how it went, and the items it covers at their
revisions. It stays true after the owner forgets; a covered item that changes makes it stale for
that item. Check-ins follow what the owner must know, not how much the agent did.

The spec sets them (`amend spec --checkins-...`): on or off, the areas they cover (named, and the
areas of a risk whose policy asks for them), after how many items covered by no check-in an area
is due one, and what due does: nothing, a note (the default), or a warning, which a check that
denies warnings cannot pass. Focusing check-ins and low autonomy on high risk is a suggestion,
which a policy can enforce; an owner may want low autonomy on something that is not risky, to
understand it in detail. The owner may ask for a check-in on anything at any time. A check-in
that only lists what changed is wasted: ask about the trade-offs.

## Releases and lock-in

Each decision and requirement rates which release could undo it: `patch` (users see no
difference), `minor` (undone by adding, with the old way kept), `major` (users' files, scripts or
tools must change), or `never`. The rating never changes with time. What changes is whether
users rely on the item yet: once the owner records it as locked, at a release review or by hand,
a change to it needs a release of the kind its rating names; an unlocked item needs none.

Record each release with `spottor release VERSION` before tagging it, and tag the commit that
adds the record. Plan the next ones with `release plan VERSION`, several at once if need be: a
patch can ship while a major is still being built. A change to a locked item goes in the
smallest planned release that can carry it, and `release` refuses a release that would ship a
change too large for it, or one meant for a later release.

Every release starts a review of the items it ships that are not locked: lock what users now
rely on, leave the rest unlocked, and correct a rating or a risk that turned out wrong. How much
of that review is automated follows the risk policy of each level: the agent may answer at
some levels, and the owner every time at the highest.

An existing code base records the version it is at as its first release; nothing is locked
wholesale. Grow its spec from the riskiest areas first, and lock by hand what users rely on
already. A review covers only what the spec holds, which keeps it short. Split a large code base
into several specs, and take them one at a time.

## How much to ask at once

How many questions to put in one batch, how many items to review in one sitting, how many options
to give and how much detail: these are judgements, not rules. Weigh:

- **Attention fades.** The tenth question of a batch gets less thought than the first.
- **Others wait.** Other sessions may be blocked on the answers.
- **Switching costs.** Questions on one topic, asked together, share their context.
- **The owner decides.** When the owner says how they want to be asked, that overrides this
  guidance.

Number the questions, give each its options with their costs, and put what you suggest last.

## Review points and deferrals

Every graded claim names when it comes back: an event where one can settle it, a date where none
can. Choose from how likely the claim is to change and what it costs if it does: the lower the
confidence, the sooner. To put off an act (decide, build, review, refine), defer it with a reason
and a point; to say an item is not wanted now, move it to `later`. `spottor show ID` says what of
an item is due today.

A deferral that came back keeps its item due until someone does the act, which ends the deferral,
reviews the item, or defers the act again. `escalate_after` in `[review]` turns a deferral back for
longer than that into an error; it is off by default, since an error would stop an agent working
alone until the owner acts.

## Before building

Code may start on an area before its spec is reviewed: building shows what nobody foresaw. Still,
settle a requirement and its grounds first where you can: review the requirement, the decisions and
reports it cites, and the assumptions under them, before writing the code that carries it out.
Code built on an unsettled requirement is built twice when the requirement moves.

Build each requirement in full. When the code does only part of one, anchor what exists and say
what is missing (`spottor anchor ID --unbuilt TEXT`): `check` warns until the rest is built or the
build is deferred, and the share of built requirements counts it apart.

## When spottor pays off

spottor pays off when the product will live long, when more than one person or session works on
it, when a wrong requirement is costly, and when the people who decide want to understand what was
built and why. It costs time on each change. On a demo or an experiment it may not pay off yet: say
so once, then do what the user asks.

## Hooks and CI

spottor installs no hooks of its own beyond what `init` offers. A project that wants a gate adds
it. A pre-push hook, as `.git/hooks/pre-push`:

```sh
#!/bin/sh
set -e
spottor check --deny-warnings
spottor fmt --check
```

A CI step, for any CI that runs shell commands:

```sh
spottor check --deny-warnings
spottor fmt --check
```

## Files read as bytes

spottor reads a file of a type with no parser as bytes: its anchors are hashed as written, so a
change of layout alone makes them drift. spottor runs no formatter itself. Run a deterministic
formatter, one that always writes the same text for the same content, before spottor reads such
files: in the same hook or CI step, before `spottor check`. For example:

```sh
black -q . && prettier --write . && spottor check --deny-warnings
```

Every author and CI then need the same formatter at the same version, since a new version that
lays content out differently makes the anchors drift. Where no formatter fits, map a parser for
the file type in `[parsers]`: anchors then name parts and are hashed as the parser reads them.
The Rust parser built in hashes tokens, so a change of layout alone does not drift a Rust part.

## TypeScript and JavaScript

spottor reads `.ts`, `.tsx`, `.mts`, `.cts`, `.js`, `.jsx`, `.mjs` and `.cjs` files with its
TypeScript parser, `{ builtin = "typescript" }`, unless `[parsers]` maps another. A part is named
by its path within the file: a function, class, interface, type, enum or namespace, a member of a
class or an enum, a `const`, `let` or `var` at the top of the file or of a namespace, and the
default export as `default`, as `src/lock.ts::Lock::acquire` or `src/config.ts::DEFAULTS`.

A part drifts when its code changes, and types count as code: a changed parameter type drifts,
though the JavaScript that runs is the same. So does text a user sees, in JSX and in template
literals. What Prettier changes does not drift a part (layout, quotes, semicolons, parentheses),
and neither do comments. The text of a template literal tagged `css`, `graphql`, `html` or
`markdown` is left out, since Prettier formats it as that language.

A call of `it` or `test`, with modifiers such as `.only`, `.skip` and `.each`, is a test, named
by the `describe` calls around it and then its own name, as
`tests/lock.test.ts::Lock::acquires twice`. A name that is not a plain string is taken as written, since spottor does not run the
tests: `` it(`handles ${kind}`) `` is named `handles ${kind}`, and a name given to `.each` keeps its
placeholders, such as `adds %i`.

A file that does not parse makes its anchors unreadable, never unchanged or drifted.

## Reading the spec

`spottor render` writes markdown views beside the spec, in `views/`: an index with counts and what
needs attention, a page per area, the needs, the decisions, the dictionary and a trace table. They
are generated, so they are not committed: `render` writes a `.gitignore` that keeps them out of
git, and you run it again whenever you want them up to date. `spottor show ID` prints one item
with its links both ways, its writes and its waits; `--format json` gives the same for a program.

A spec is JSON, one file per item, so that any program can read it without spottor, and so can a
viewer your agent writes for you. Ask your agent for the view you want, such as a page per area, a
graph of what rests on what, or the open questions first, and it can write that viewer while you
watch, from the spec's files and from `spottor show ID --format json`.
