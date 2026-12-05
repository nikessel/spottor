# Session 2, batch 8: due items while focused on one area

nikessel raised it after the batch 7 check-in: working in one area, events fire for unrelated
ones, and switching context to them is costly. Guiding the agent to save them for later raises
"how much later". This is session 4 (due) and session 11 (output) ground, asked now since it came
up (F44). nikessel answers first (F25).

**Deferred (2026-11-25):** nikessel deferred Q1 to Q3 unanswered, with no research, until it is a
real problem; review on 2027-01-25 (F44).

## Check-in on the item model (2026-11-25)

nikessel answered five questions from memory.

1. **One type per kind:** right and thorough: specific types make invalid states impossible to
   represent, the compiler catches them faster than run-time checks, the code shows the intent,
   and the churn is cheap with agents below about 30 kinds. Links are the example.
2. **Three parents:** right on the reasons (none on the first, required on the others) and on the
   review when a parent changes, and right that a parent link holds no grade. Missed: each link
   records its parent's revision as last reviewed, which is how spottor sees the parent changed.
3. **D2 citing R1:** all three outcomes right. One reason is not: "no likelihood is less likely
   than a stated one". Facts given (guided, F4): batch 6 set a likelihood to none where there is
   no evidence; the IPCC gives a likelihood only where the evidence allows one. The rise case also
   left out the wait from batch 7.
4. **Measurement:** right.
5. **The first requirement:** right, with nikessel's reason. nikessel added that they are not
   highly confident spec-wide requirements should be ruled out; the rule stands for now and may be
   revised.

## Facts

- 0.6.0 has a third severity beside error and warning: due. A due finding (a claim past its review
  point, an item that waited past its review) holds back no write, and no `allow` takes it. Only a
  strict check fails on it, and the gate (pre-push) is strict. So a push of work in one area fails
  on a claim due in any other area.

## Q1. When an author working in one area hears of a due item in another (options)

- **A. At once, in every check,** as 0.6.0.
- **B. In every check, in full only for the areas in focus;** the others as one line per area with
  a count.
- **C. Held for a review session** on a schedule (say weekly), which is itself the backstop.
- **D. When someone next works in that area,** and everywhere once it is overdue past a grace
  period.

**Recommendation:** B. The count keeps the author aware without pulling them over; A is the
context switch nikessel describes. C delays even what is cheap to settle now, and D hides an area
nobody touches until its grace runs out.

## Q2. What a due item blocks (options)

- **A. Any due item anywhere blocks the gate,** as 0.6.0.
- **B. Only due items in the areas the change touches.**
- **C. Nothing:** due only informs.
- **D. As B, and anything overdue past a grace period blocks everywhere.**

**Recommendation:** D. B alone lets an area nobody works in carry due items for good, which F40
rules out; the grace period is the backstop. A blocks focused work on unrelated things; C forgets.

## Q3. How spottor knows the focus (options)

- **A. From the change:** the areas of items and code changed against the base branch.
- **B. Declared:** the author names the areas (a flag or a setting).
- **C. Both:** taken from the change, widened by a flag.

**Recommendation:** C. The change knows the areas without being told, and a flag covers work not
yet written (starting on an area) or a review session over several.

## Check-in question 3, second try (2026-11-25)

- **Scenario 2:** now right: "none" says nothing about how likely R1 is; it says the probability
  is unknown. Going from "likely" to none takes back a claim D2 may have leaned on, so D2 is
  reviewed to see whether that changes it.
- **Scenario 3:** right that D2 must come back when it rejected an option for lack of confidence
  and R1 then grows surer. Recall was loose on the mechanism: there is no rule that a rise from
  medium or below brings items back. The author makes D2 wait on the event "R1's grade reaches a
  level"; spottor enforces that an item on weak grounds either waits on such a rise or records why
  not (batch 7 Q6); and the backstop is R1's own review point (Q7), not a review of D2.

