# Session 1, batch 9: the agent's options and recommendations, committed before nikessel answers

Raised while writing the needs as items with toulmin 0.6.0. These are about working around the old
tool, not about spottor's purpose, so the recommendation is given with the options (F25).

## Q1. The subject: 0.6.0 refuses "spottor SHALL"

0.6.0's check L05 accepts only `the <system> SHALL`, where the system is a term of kind `system`
(F13 already noted this). "spottor SHALL let an author …" is refused, so no item can be written in
the form settled in batch 7.

- **A.** Write `The tool SHALL …` now, with `tool` a system term defined as spottor. Once spottor
  checks its own spec, rewrite every statement to `spottor SHALL …` as part of the first
  migration, the way `toulmin.toml` keeps its name until then (F27).
- **B.** Make `spottor` itself the system term and write `The spottor SHALL …`. The later rewrite
  only drops "The", but until then every statement puts an article before a proper name.
- **C.** Write no need items yet: keep the needs in the drafts until spottor can check its own
  spec.

**Recommendation:** A. C stalls the whole method, since the requirements of every later session
hang under the needs. B reads wrong in every statement for months to save a rewrite that is
mechanical either way. The rewrite changes no purpose, so it is a rephrase, not new items.

## Q2. Deferred needs: the newer spec read across compatible versions, and the daemon

0.6.0 has an `anticipated` need: "needed later, not now". It must rest on an assumption that says
why it is likely, and `status promote` makes it needed now. An assumption in 0.6.0 must belong to
an area, and the spec has no areas yet.

- **A.** Anticipated needs now, each with an assumption, which means creating the first areas
  (file format, and somewhere for speed) in this session.
- **B.** Write them as proposed needs like the others, with "Deferred: …" and the reason in the
  rationale. Make them anticipated once areas exist, and decide in session 2 (item model) whether
  spottor keeps an anticipated or a deferred status.
- **C.** Leave them out of the spec until session 2.

**Recommendation:** B. Anticipated is the right meaning, but A forces area decisions that belong to
a later session. C loses them from the rendered view nikessel reads.

## Q3. What the needs rest on

0.6.0 warns (H25) on a need that cites no evidence and no assumption. The evidence that these needs
are real is nikessel's own answers in session 1, which are in `docs/drafts/`, outside the spec's
evidence directory.

- **A.** Put a record of the session 1 answers in the evidence directory
  (`evidence/interview-01-needs.md`: who and why, and for each need what nikessel said) and cite it
  from every need with `--evidence`.
- **B.** Cite the existing briefing (`briefing-01-needs.md`). It is the agent's neutral briefing,
  so it shows the question was asked, not that the need is real.
- **C.** Leave the warning until session 4 (grounds and staleness).

**Recommendation:** A. A need is real because its user said so, and the interview record is that
evidence. It also gives a reader one place to check each need against what was said.

## Not a question: modes on needs

0.6.0 records a spec mode (`options:human_first`) only on requirements, so the needs will carry
none. Plain words go in as no-ask work. Domain words such as `govern` get a term with a one-line
definition, shown in the same rendered view as the needs.

## Answers (2026-11-24)

- **Q1:** A. Same as the recommendation.
- **Q2:** B. Same as the recommendation. Also: in spottor, the assumption a need rests on need not
  belong to an area. If requirements must belong to areas, a requirement's assumption probably
  belongs to the same area (F34; for session 2).
- **Q3:** none of the options as put. nikessel's answers are not evidence of a user need: that
  comes from users, through research that someone needs it or, better, real users asking for it.
  nikessel is a user, but one, so the needs rest on low confidence until there is more data.
  spottor should let an author defer the evidence, or accept on the record that there is none
  (F34). The recommendation (A) changes: the agent agrees, since A called a stakeholder's wish
  evidence that a need is real.
  **Done in 0.6.0:** each need justifies the warning H25 with one shared reason, `@one-user`,
  that says so.
