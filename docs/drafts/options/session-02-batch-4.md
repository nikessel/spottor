# Session 2, batch 4: the agent's options and recommendations, committed before nikessel answers

Topic: what batch 3 left open: the confidence scale (F34), the user base (F39), citing across
areas, the statuses of reports and spikes, and the first area. The facts are in
`../../spec/spottor/evidence/briefing-02-item-model.md` ("Likelihood, and what areas check").
These are judgements about purpose, so nikessel answers first (F25).

## Q1. The confidence scale

Batch 3: a need's grounds hold a confidence level and a reason. 0.6.0's assumptions use four IPCC
words, from "about as likely as not" up, with no word below even odds.

- **A. The four IPCC words, for needs and assumptions alike.**
- **B. One shared scale, extended down:** unlikely (under 33 percent), about as likely as not,
  likely, very likely, virtually certain. Each word keeps its percent band.
- **C. Low, medium, high for needs;** assumptions keep the IPCC words.
- **D. A number** (a percentage) on both.

**Recommendation:** B. One scale means a reader learns it once, and a need and an assumption it
rests on can be compared. A has no word for a need held on one author's word against a broad user
base, which is under even odds. C's words have no bands, so "low" means what each author thinks it
means; that is the vagueness spottor flags in statements. D claims a precision nobody has.

## Q2. When a need's confidence comes back for review

No content can show a confidence wrong (F36).

- **A. At a time** the author sets.
- **B. At an event:** when a spike or report the need waits on concludes.
- **C. At a point the author sets:** an event where one can settle it, a time only where none
  can, as for any claim (F36).
- **D. Never by itself:** the author raises it by hand when evidence arrives.

**Recommendation:** C. It is the rule F36 already gives every claim, so a need is not a special
case. A misses the report that settles it on the day it lands; B leaves a need with no planned
research never coming back; D is how every need here sat on one shared reason.

## Q3. Where the user base is written (F39)

Today need 001's rationale says who the users are ("developers of complex systems who use AI
well…"), and nothing else in the spec does.

- **A. Once, for the whole spec:** a statement of the user base, rendered at the top. Each need's
  grounds link to it with its revision, so redefining the users brings every need's confidence
  back for review.
- **B. User groups as a kind:** each group is an item, and a need names the groups it serves, with
  a confidence for each.
- **C. In each need's own text,** as need 001 does now.
- **D. As A, and a need may name a narrower group** in its reason.

**Recommendation:** A. Confidence is judged against one stated user base, and the link with its
revision makes a change to it reach every need, which is the point of F39. B adds a kind and a
confidence per pair, a lot for one user base. C repeats the users in every need and lets them
differ. D is A plus free text that A's reason already allows.

## Q4. Citing across areas

0.6.0 checks only a requirement's "depends on" link against the areas it may depend on.

- **A. As 0.6.0.**
- **B. Every link checked:** an item in an area may cite items in its own area and in the areas it
  may depend on; a spec-wide item may be cited from anywhere, and may cite into any area.
- **C. No rule:** areas group items and hold words, and nothing is checked between them.

**Recommendation:** B. It keeps an area's grounds its own: a requirement in one area cannot rest
on another area's assumption unless the dependency is declared, so the list of areas an area may
depend on says all it relies on. A leaves decisions, assumptions and reports outside that list. C
loses the one check areas give that subjects do not.

## Q5. Reports and spikes in the one lifecycle

Batch 1: one lifecycle (proposed, active, retired), with what differs by kind held as data beside
it. Batch 3: reports are items; an abandoned spike is hidden.

- **A. Report:** proposed while named but not written or not reviewed; active once a review records
  its content hash; retired when withdrawn or superseded. It weighs nothing until active.
  **Spike:** proposed while planned, active while running, retired when concluded (naming its
  report, which is what items then cite) or abandoned. Both retired spikes are hidden.
- **B. As A, but a concluded spike stays shown** beside its report.
- **C. As A, with a draft state** for a report that is written but not reviewed.

**Recommendation:** A. A concluded spike has done its work, and its report holds the method and
the numbers, so by the retirement test (batch 1 Q3) a reader does not need it again. The report
links back to it. B shows the same work twice. C is a state between proposed and active that the
content hash already tells apart.

## Q6. The first area

Requirements always belong to an area (batch 3), so a spec has none until it has an area.

- **A. `init` asks for the first area,** named by the author.
- **B. A default area:** a spec with no areas holds its requirements in an unnamed one, and ids
  carry no area code until a second area exists.
- **C. Nothing special:** the first `new requirement` is refused until an area exists, and says how
  to add one.

**Recommendation:** A. It is one question at the start, and it keeps one rule for every spec. B
changes ids when the second area arrives, which breaks the stable ids. C refuses the first thing a
new author tries.

## Answers (2026-11-25)

- **Q1 (the scale):** the IPCC scale is fine. A grade need not be one word, as long as the scale
  can say what is meant. The IPCC scale was chosen for a reason, and that reason can be backed by
  research and cited as a claim. **Recommendation B changes:** the answer is the IPCC scale. Still
  open: the IPCC guidance has two measures, not one (briefing, "Likelihood, and what areas
  check"). Batch 3 set this spec's needs to "low", which is a word from IPCC's confidence measure,
  not from its likelihood scale; and 0.6.0 uses four of the likelihood words, with bands of its
  own. Which measure a need carries is asked in batch 5.
- **Q2 (review point):** an event where one can settle the confidence, a time only as a last
  resort. Where no event exists yet, the author may plan one, such as a report to be written, and
  the need then waits on it. **Recommendation C, unchanged.** nikessel widened this to deferral in
  general (F40) and to a place for loose findings and ideas (F41).
- **Q3 (user base):** user groups are a kind, and a need links to one or more groups. For now the
  spec names the author's use as an internal design tool, and anyone using spottor as an
  open-source tool, without being specific about who. Groups can be changed and added later.
  **Recommendation A changes:** the agent agrees with B. The two uses nikessel names are the two of
  F39, and they give one need two different confidences, which one statement of the user base
  cannot hold. Whether that is one group or two, and where the confidence is held, is asked in
  batch 5.
- **Q4 (citing across areas):** every link is checked: a requirement cannot rest on another area's
  assumption unless its area declares that dependency. **Recommendation B, unchanged.**
- **Q5 (reports and spikes):** a report is written once and is then active. If it changes, a
  review records the new hash and it stays active. A finished spike is hidden, since its report is
  what gets cited. **Recommendation A, unchanged.**
- **Q6 (the first area):** first answered A, then changed to C the same day: the first
  `new requirement` is refused until an area exists. A spec starts with spec-wide work (user
  groups, needs, research), and before the needs are known it is hard to tell what an area would
  be. **Recommendation A changes:** the agent agrees with C. This project did the same: its areas
  were left to sessions 1 and 2 so that the needs could show where the parts lie. Under A, `init`
  would force that guess at the start. The refusal says how to add an area.
- **Aside, on the briefing's vocabulary fact:** nikessel rejects 0.6.0's clash rule (two areas may
  define one word differently only if neither may depend on the other). An area's words are meant
  to be understood only within that area, and depending on an area does not mix the two
  vocabularies. In db2 the git part depended on the Postgres part, and both defined "commit". Goes
  to session 3 (F38).
