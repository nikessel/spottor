# Session 1 answers (needs, users, non-goals, systems), before they become items

nikessel's answers, 2026-11-23, in their own terms, cleaned only of transcription errors. They
become needs and non-goals through `toulmin new` once the batch is settled.

## Q1. Who and why

- **Who:** anyone developing, code first. In principle an anchor can point to any file, documents
  included, but the first use is code, so developers.
- **In particular:** developers of highly complex systems who have been using AI well but have
  started to lose oversight.
  - They understand less of what is being built, and why.
  - They have grown dependent on the AI. It does much of the thinking, and they click the
    recommended option without thinking it through.
- **Where it pays:** a project whose scale, or whose author's wish to understand it, warrants the
  overhead.
- **Where it does not pay (a non-goal of audience):** very low risk, personal, or small projects.
- **The problem:**
  - With AI, the amount of code far outpaces human understanding. The tool strikes a balance
    between human understanding and speed of development.
  - Rewrites caused by a wrong assumption or bad research are far cheaper to avoid by deciding,
    researching and thinking things through before the code. A course error of a few degrees
    grows with the length of the voyage: code locks decisions in, and other code comes to depend
    on it. Code is liability.
  - Higher complexity and higher risk warrant more effort on human understanding.

## Q2. Old needs

nikessel asked to see the old needs themselves, not the groups. The statements were shown on
2026-11-23; nikessel then asked for them in full (title, statement, rationale, assumption), shown
the same day.

- **001 (report drift):** too vague as a need (F15).
- **Old non-goal 001 (old files) is reversed:** the new tool versions its format and migrates
  forward (F17).

## Q3. Non-goals

- **Performance is a need, not a non-goal.** The old tool was slow in practice at loading its
  files (see F12).
- **What a non-goal is:** only something the agent is very likely to raise or build unless told
  not to; not any option rejected in design (F16). Example: compatibility with old versions, which
  an agent writes unasked.
- **Old non-goals judged:** 002 mixes a requirement and a weak non-goal; 003 is too unlikely to
  need saying; 006 (two requirements may anchor the same code) is wanted behaviour, not a
  non-goal. 001 is reversed (F17).
- The brainstorm list is still to be answered.

## Q4. Systems

- Open. What promotes the most understanding?
  - one broad term for the whole system;
  - a system that differs by area;
  - a choice per project.
- `the` should not be forced: `toulmin SHALL …`, with the name as the subject, should be possible.
- To be researched before deciding: see `../spec/spottor/evidence/briefing-01b-subjects.md`.

**Answered (2026-11-24):** this spec uses the tool's proper name everywhere: "spottor SHALL …".
In general a spec need not name a product: a requirement's subject is either the product, by its
proper name with no "the", or a system, subsystem or area, as fits the requirement. How spottor
declares and checks subjects is for session 3 (controlled language).
