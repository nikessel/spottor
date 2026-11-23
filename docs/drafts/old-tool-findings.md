# Findings about toulmin 0.6.0, gathered during the rewrite

A working list, not part of the spec. Each finding is a problem met while using the old tool
(`a3aba30`) to spec the new one. A later spec session turns it into needs, requirements or
decisions, or drops it. The status of each one is noted here as it moves on.

## F1. The autonomy setup is not asked first

**Raised by:** nikessel, 2026-11-23, at the start of session 1.

**What happened:** the agent started the spec at `options:human_first` because the coordinator's
brief said so. nikessel was never asked. The level of autonomy changes everything that follows:

- at full autonomy, the agent could write the whole spec in one go;
- at `options:human_first`, it has to run question sessions.

**Wanted:** the first thing the agent settles on any new spec is the autonomy configuration: the
global default, and the areas or kinds of item that differ from it. This holds both for a spec
written before any code and for a spec added to an existing code base. The tool (its guides, and
what `init` says next) should tell the agent this is the first step.

**What the old tool has today:**

- `init` prints `next: add each system noun with toulmin term add` and says nothing about modes.
- `guide method` points to `guide modes` only under "How far the agent goes", not as a first step.
  `guide modes` says "If it is not clear which rung the human wants, ask", but only as a rule
  about ambiguity.
- There is no spec-wide default ceiling. Ceilings are set per area (`area edit --spec-ceiling`),
  and areas exist only after the first sessions. So the agreed level cannot be recorded before
  the first items are written. The only spec-wide setting is `spec edit --risk-binding`, which
  caps by risk, not by default.
- Modes are declared only on requirements. Needs, non-goals, decisions and assumptions carry no
  mode, though the same question (who wrote this, and how) applies to them.

**Status:** open; to be specced later.

## F2. `guide` needs a repository

**What happened:** `toulmin guide method` run outside a repository fails with "no `toulmin.toml`
or `.git` in /tmp or above it". The guide text is static and needs no repository.

**Status:** open.
