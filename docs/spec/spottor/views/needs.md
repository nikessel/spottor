# spottor: needs, groups, non-goals and dimensions

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

## User groups

### <a id="group-001"></a>GROUP-001 The author

> The author of a spec, who designs software with spottor.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-27 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Needs:** [NEED-001](needs.md#need-001) A developer can explain the product and defend it; [NEED-002](needs.md#need-002) The human decides how far the agent goes; [NEED-003](needs.md#need-003) Later, one can tell what the agent wrote; [NEED-004](needs.md#need-004) Care matches what is at stake; [NEED-005](needs.md#need-005) The human keeps knowing what was built; [NEED-006](needs.md#need-006) Decisions come before the content that carries them out; [NEED-007](needs.md#need-007) A reader can tell built from planned; [NEED-008](needs.md#need-008) A reader knows how far to trust each item; [NEED-009](needs.md#need-009) A commitment is never on unstated weak grounds; [NEED-010](needs.md#need-010) A claim that no content can show false comes back for review; [NEED-011](needs.md#need-011) A builder adds nothing unwanted; [NEED-012](needs.md#need-012) The spec and the content it governs stay in step; [NEED-013](needs.md#need-013) Nothing goes unspecified unnoticed; [NEED-014](needs.md#need-014) Whoever changes content finds the spec about it; [NEED-015](needs.md#need-015) Any content can be specified, not only code; [NEED-016](needs.md#need-016) Items are written right the first time; [NEED-017](needs.md#need-017) Each statement reads one way; [NEED-018](needs.md#need-018) A citation stays correct; [NEED-019](needs.md#need-019) The spec holds what matters now, without losing what came before; [NEED-020](needs.md#need-020) A check never passes on a misread file; [NEED-021](needs.md#need-021) A spec is usable without the tool; [NEED-022](needs.md#need-022) It fits any repository's layout; [NEED-023](needs.md#need-023) An upgrade never silently breaks a spec; [NEED-024](needs.md#need-024) A newer spec is read when nothing breaks; [NEED-025](needs.md#need-025) It is fast enough to run on every edit; [NEED-026](needs.md#need-026) It stays fast on a very large repository; [NEED-027](needs.md#need-027) It does not flood its caller; [NEED-028](needs.md#need-028) Existing content can be specified; [NEED-029](needs.md#need-029) A person reads the whole spec; [NEED-030](needs.md#need-030) A run cut short never breaks a spec; [NEED-031](needs.md#need-031) Time is measured, not estimated; [NEED-032](needs.md#need-032) The documented defaults are the tool's defaults

**Summary.**

The author of a spec, who designs software with spottor; for this spec, nikessel. Every need of this spec serves it.

**Overview.**

A **user group** is a set of people the product serves. A need links to each group it serves (MODEL-R013), and the link holds a grade: how sure the spec is that this group has this need (MODEL-R006). The grade is judged against the group: the author's own word makes a need near certain for the author, and says little about anyone else (F39).

**Record.**

F39, raised by nikessel in session 2, batch 3 (2026-11-24). In batch 4 (2026-11-25) nikessel made user groups a kind, where the agent had suggested one statement of the user base for the whole spec. In batch 5 nikessel named two groups, with the grade on each link. The agent wrote both groups from draft SG-MODL-01.

- **Refers to:** [MODEL-R013](areas/MODEL.md#model-r013) Each need serves a group; [MODEL-R006](areas/MODEL.md#model-r006) A grade on each link from a need to a group; [MODEL-D031](areas/MODEL.md#model-d031) Where a need names the users it serves

### <a id="group-002"></a>GROUP-002 Open source users

> Anyone who uses spottor as an open source tool.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel

**Summary.**

Anyone who uses spottor as an open source tool. It exists so that a need can be graded for users other than the author, whose needs nobody has asked yet.

**Overview.**

No need serves it yet: the needs were written from the author's answers. Draft SG-MODL-01 planned a link from each need to this group at low confidence, until research or users back it (F34); none was written. A need gains a link once there is something to grade it on.

**Record.**

Session 2, batch 5, question 2 (2026-11-25): nikessel named two groups, the author's use as a design tool and anyone using spottor as an open source tool, with a grade on each link from a need to a group.

- **Refers to:** [GROUP-001](needs.md#group-001) The author; [MODEL-R013](areas/MODEL.md#model-r013) Each need serves a group

## Needs

### <a id="need-001"></a>NEED-001 A developer can explain the product and defend it

> An author needs spottor to let them explain, from the spec, what the product does, why, and why each decision went the way it did.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24; an agent changed it alone since
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [GUIDE-R006](areas/GUIDE.md#guide-r006) A guide on context; [MODEL-R002](areas/MODEL.md#model-r002) A reason on each later parent; [MODEL-R014](areas/MODEL.md#model-r014) A decision names what it rejected (retired); [MODEL-R017](areas/MODEL.md#model-r017) Each item holds a context; [MODEL-R019](areas/MODEL.md#model-r019) The choice apart from the options; [MODEL-R020](areas/MODEL.md#model-r020) A missing part of a context; [MODEL-R021](areas/MODEL.md#model-r021) The length of a level; [MODEL-R022](areas/MODEL.md#model-r022) What a level counts; [MODEL-R025](areas/MODEL.md#model-r025) Context on command; [MODEL-R026](areas/MODEL.md#model-r026) Options on command; [MODEL-R027](areas/MODEL.md#model-r027) Every option chosen or rejected; [REVIEW-R011](areas/REVIEW.md#review-r011) A reason in each deferral; [VIEW-R010](areas/VIEW.md#view-r010) The choice after the options; [VIEW-R011](areas/VIEW.md#view-r011) A decision shown blind

**Summary.**

The need behind spottor as a whole. A developer building with an agent loses track of what was built and why; the spec lets them explain and defend it.

**Overview.**

It is written for developers of complex systems who use AI well but have started to lose oversight. They understand less of what is built and why, and they take the recommended option without thinking it through. With an agent, the amount of code outpaces what a human understands; spottor trades some speed for that understanding.

Most of what records the reasons rests on it: each item carries a context (MODEL-D035), and a decision keeps its options and why each lost (MODEL-D024).

**Record.**

Session 1, question 1 (2026-11-23), nikessel on who the tool is for: "developers of highly complex systems who have been using AI well but have started to lose oversight". It became N1 of the session 1 needs draft, from that answer and from F4, whose guided way of disagreeing is slower but leaves the human understanding more.

- **Refers to:** [MODEL-D035](areas/MODEL.md#model-d035) Which items carry a context; [MODEL-D024](areas/MODEL.md#model-d024) How a decision holds its options against its answer

### <a id="need-002"></a>NEED-002 The human decides how far the agent goes

> An author needs spottor to let them set how much of the spec and the code the agent decides.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24; an agent changed it alone since
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [AUTO-R004](areas/AUTO.md#auto-r004) The default mode; [AUTO-R005](areas/AUTO.md#auto-r005) The ceiling refuses; [AUTO-R007](areas/AUTO.md#auto-r007) The setup comes first; [AUTO-R008](areas/AUTO.md#auto-r008) A lowered ceiling; [AUTO-R022](areas/AUTO.md#auto-r022) The code mode under every ceiling; [AUTO-R024](areas/AUTO.md#auto-r024) The default mode of context; [AUTO-R025](areas/AUTO.md#auto-r025) The ceiling of context; [AUTO-R027](areas/AUTO.md#auto-r027) A write of unknown mode under a ceiling; [AUTO-R029](areas/AUTO.md#auto-r029) The default mode is autonomous

**Summary.**

The author needs to set how much the agent decides, in the spec and the code. Otherwise the agent picks its own level, and later work rests on that guess.

**Overview.**

A **mode** records how much the agent decided in a piece of work, as a **rung** from `facts_only` to `autonomous`. The **setup** holds a default mode, recorded where a write names none (AUTO-R004), and a **ceiling**, the highest rung a write may take; a write above it is refused (AUTO-R005).

The level changes how the work runs: at `autonomous` the agent can write a whole spec in one go; at `options` it runs question sessions. The level also moves over time, per area, as one turns out critical or secondary (F8).

**Record.**

F1, raised by nikessel at the start of session 1 (2026-11-23): the agent began this spec at `options:human_first` because the coordinator's brief said so, and nikessel was never asked. It became N2 of the needs draft, from toulmin 0.6.0's need 026 (limit the mode of each requirement), F1 and F8. F6 first said autonomy is tracked, not enforced; on 2026-11-24 nikessel added that spottor refuses a write whose mode the setup does not allow, where it can tell.

- **Refers to:** [AUTO-R004](areas/AUTO.md#auto-r004) The default mode; [AUTO-R005](areas/AUTO.md#auto-r005) The ceiling refuses

### <a id="need-003"></a>NEED-003 Later, one can tell what the agent wrote

> An author needs spottor to show how much of each item the agent wrote, to judge and compare the parts later.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-12-02
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [AUTO-R001](areas/AUTO.md#auto-r001) The mode of each write; [AUTO-R002](areas/AUTO.md#auto-r002) The author of each write; [AUTO-R003](areas/AUTO.md#auto-r003) The human an agent wrote for; [AUTO-R009](areas/AUTO.md#auto-r009) The least sure choices first; [AUTO-R010](areas/AUTO.md#auto-r010) What each mode later cost (retired); [AUTO-R011](areas/AUTO.md#auto-r011) The code mode (retired); [AUTO-R020](areas/AUTO.md#auto-r020) The mode of each piece of code; [AUTO-R021](areas/AUTO.md#auto-r021) Linking keeps the code mode; [AUTO-R023](areas/AUTO.md#auto-r023) Code in the totals of modes (retired); [AUTO-R026](areas/AUTO.md#auto-r026) A write of context is its own act; [AUTO-R028](areas/AUTO.md#auto-r028) Only a possible mode; [AUTO-R030](areas/AUTO.md#auto-r030) An old mode is not written again; [GUIDE-R010](areas/GUIDE.md#guide-r010) The method guide says an agent runs spottor

**Summary.**

nikessel wants to know later what the agent decided, in the spec and the code, and at what rung, to tell whether that paid off or caused rework.

**Overview.**

A **rung** is one step of the ladder of modes, from `facts_only` to `autonomous`, saying how much the agent decided. This need is why every write records a mode, and why each piece of anchored code records one too (AUTO-D015). F45 builds on it the comparison of rungs by how much of what each wrote changed later, a study made outside spottor (AUTO-D021).

**Record.**

It came from session 1 (2026-11-23), as N3 of the needs draft, from toulmin 0.6.0's need 026 and F6. F45 (2026-11-25) made the purpose explicit: this project is the first test, with close human oversight in its first sessions and autonomous work after.

- **Refers to:** [AUTO-D015](areas/AUTO.md#auto-d015) Where the mode of code is recorded; [AUTO-D021](areas/AUTO.md#auto-d021) Whether spottor reports the later cost of each mode

### <a id="need-004"></a>NEED-004 Care matches what is at stake

> An author needs spottor to let them put more care where an error costs more.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24; an agent changed it alone since
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [AUTO-R006](areas/AUTO.md#auto-r006) The strictest ceiling

**Summary.**

The author needs more care where an error costs more. One level of care everywhere is too much for some parts and too little for others.

**Overview.**

Risk is relative and nests (F6). A spec has a criticality set by its industry; an area's risk is relative to its spec, and a requirement's to its area. Even the lowest-risk part of avionics weighs more than the highest-risk part of a browser app's styling.

What rests on it: risk sets ceilings, and a write is held to the strictest ceiling that reaches it (AUTO-R006). This spec's own risk is low while its author is its only user (MODEL-D021).

**Record.**

F6, from session 0 (2026-11-23), where nikessel asked that risk be tagged relative to area and spec. It became N4 of the needs draft.

- **Refers to:** [AUTO-R006](areas/AUTO.md#auto-r006) The strictest ceiling; [MODEL-D021](areas/MODEL.md#model-d021) The risk of the MODEL and REVIEW areas before spottor has users

### <a id="need-005"></a>NEED-005 The human keeps knowing what was built

> An author needs spottor to help them keep knowing what was built and why, as the work goes on.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24; an agent changed it alone since
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [AUTO-R018](areas/AUTO.md#auto-r018) Check-ins are recorded; [AUTO-R019](areas/AUTO.md#auto-r019) A reminder to check in; [GUIDE-R003](areas/GUIDE.md#guide-r003) The method guide; [GUIDE-R005](areas/GUIDE.md#guide-r005) The way to disagree; [REVIEW-R018](areas/REVIEW.md#review-r018) A review joins the context; [REVIEW-R019](areas/REVIEW.md#review-r019) A review only for the person acted for; [REVIEW-R020](areas/REVIEW.md#review-r020) When a human last saw it; [REVIEW-R021](areas/REVIEW.md#review-r021) Changed since a human saw it

**Summary.**

The author needs to keep knowing what was built and why, as the work goes on. Without it, a later change cannot tell what to reuse and what to rewrite.

**Overview.**

The more the agent writes, the less the human remembers of it. Three things rest on this need:
- **check-ins**: the human recalls what was built and why, and the agent gathers the facts but does not give the answers unless the human skips (F5; AUTO-R018, AUTO-R019);
- **the way to disagree**: the agent raises what it believes is wrong at once, and may let the human find the error, as the configuration sets (F4; GUIDE-R005);
- **reviews**: a person's review is recorded, and so is when a human last saw an item (REVIEW-D030, REVIEW-D031).

**Record.**

F5, from session 0 (2026-11-23): check-ins on, the agent picks how often, after a substantial amount of work, and higher autonomy warrants more of them. It became N5 of the needs draft. The reviews and the date last seen came with the context design (2026-11-26).

- **Refers to:** [AUTO-R018](areas/AUTO.md#auto-r018) Check-ins are recorded; [AUTO-R019](areas/AUTO.md#auto-r019) A reminder to check in; [GUIDE-R005](areas/GUIDE.md#guide-r005) The way to disagree; [REVIEW-D029](areas/REVIEW.md#review-d029) When an item counts as taken without a human; [REVIEW-D031](areas/REVIEW.md#review-d031) What counts as a human having seen an item

### <a id="need-006"></a>NEED-006 Decisions come before the content that carries them out

> An author needs spottor to let them decide and specify before anything is built.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24; an agent changed it alone since
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [MODEL-R015](areas/MODEL.md#model-r015) A one-way requirement rests on a decision

**Summary.**

The author needs to decide before building. A wrong assumption found after the code costs most, since code locks decisions in and other code depends on it.

**Overview.**

nikessel's image: a course a few degrees off ends far from the target, and the longer the voyage, the more work it takes to correct (F24). So a requirement may be in force before anything meets it, as the intended way of working.

It does not ask for the whole spec first: code may start on an area before the spec is settled (REVIEW-D007). A one-way requirement, one that is costly to undo, rests on a decision (MODEL-R015).

**Record.**

Session 1, question 1 (2026-11-23), nikessel on the problem: "code locks decisions in, and other code comes to depend on it. Code is liability." It became N6 of the needs draft, from toulmin 0.6.0's need 013 (plan before building). F40 (session 2, batch 6, 2026-11-25) let code start on an area before the spec is reviewed.

- **Refers to:** [REVIEW-D007](areas/REVIEW.md#review-d007) Whether code can start before the spec is reviewed; [MODEL-R015](areas/MODEL.md#model-r015) A one-way requirement rests on a decision

### <a id="need-007"></a>NEED-007 A reader can tell built from planned

> An author needs spottor to let them tell which requirements something meets and which nothing meets yet.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24; an agent changed it alone since
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [ANCHOR-R013](areas/ANCHOR.md#anchor-r013) Built against planned; [ANCHOR-R014](areas/ANCHOR.md#anchor-r014) A weaker enforcer says why; [ANCHOR-R015](areas/ANCHOR.md#anchor-r015) An active requirement is built or deferred; [ANCHOR-R021](areas/ANCHOR.md#anchor-r021) Marking a requirement built in part; [ANCHOR-R022](areas/ANCHOR.md#anchor-r022) Built in part is a warning; [ANCHOR-R023](areas/ANCHOR.md#anchor-r023) Built in part is counted apart; [ANCHOR-R024](areas/ANCHOR.md#anchor-r024) What is not built is shown; [GUIDE-R007](areas/GUIDE.md#guide-r007) Build a requirement in full; [PARSE-R007](areas/PARSE.md#parse-r007) What counts as a test; [PARSE-R008](areas/PARSE.md#parse-r008) A lint enforcer is denied; [VIEW-R007](areas/VIEW.md#view-r007) A trace table

**Summary.**

A reader needs to tell which requirements something meets and which nothing meets yet. Requirements come before code (NEED-006), so a plan must not read as a product.

**Overview.**

A requirement is built once it is **anchored**: pointed at the code that implements it and at its **enforcer**, the test, type or other thing that keeps it true. spottor reports the share of active requirements that are built (ANCHOR-R013), warns of an active one with no anchor and no deferral (ANCHOR-R015), and a trace table lists each requirement with its anchors (VIEW-R007).

**Record.**

Session 1 (2026-11-23), N7 of the needs draft, joining toulmin 0.6.0's needs 013 (plan before building) and 017 (show the items that still wait). The briefing on 0.6.0 noted that several of its needs stayed proposed while requirements under them were built (EV-001).

- **Refers to:** [NEED-006](needs.md#need-006) Decisions come before the content that carries them out; [ANCHOR-R013](areas/ANCHOR.md#anchor-r013) Built against planned; [ANCHOR-R015](areas/ANCHOR.md#anchor-r015) An active requirement is built or deferred; [VIEW-R007](areas/VIEW.md#view-r007) A trace table; [EV-001](needs.md#ev-001) Briefing 1: needs, users, non-goals, systems
- **Quotes** [EV-001](needs.md#ev-001) Briefing 1: needs, users, non-goals, systems: "Several needs stayed `proposed` while their requirements were built and active."

### <a id="need-008"></a>NEED-008 A reader knows how far to trust each item

> An author needs spottor to show what each item rests on.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24; an agent changed it alone since
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [MODEL-R001](areas/MODEL.md#model-r001) No likelihood below high confidence; [MODEL-R006](areas/MODEL.md#model-r006) A grade on each link from a need to a group; [MODEL-R013](areas/MODEL.md#model-r013) Each need serves a group; [REVIEW-R002](areas/REVIEW.md#review-r002) A fallen grade is due

**Summary.**

A reader needs to see what each item rests on, and how sure the spec is of it. Without that, a guess reads like a fact.

**Overview.**

An item's **grounds** are the reports, assumptions and decisions it rests on. A **grade** says how sure the spec is of a statement about the world: an IPCC confidence and, at high confidence or above, a likelihood (MODEL-D030). Only statements about the world carry one (MODEL-D013).

A need's grade sits on its link to each user group, since how sure one can be depends on who the users are (MODEL-D032). A fallen grade brings back what cites it (REVIEW-R002).

**Record.**

Session 1 (2026-11-23), N8 of the needs draft, from toulmin 0.6.0's need 004 (show the grounds of each item). Session 2, batches 3 to 7 (2026-11-24 and 25), worked out the grades: F34 (evidence of a need comes from users) and F39 (confidence is judged against a stated user base).

- **Refers to:** [MODEL-D030](areas/MODEL.md#model-d030) Which measures a graded claim carries; [MODEL-D013](areas/MODEL.md#model-d013) Which items and links carry a grade; [MODEL-D032](areas/MODEL.md#model-d032) Where the grade of a need is held; [REVIEW-R002](areas/REVIEW.md#review-r002) A fallen grade is due

### <a id="need-009"></a>NEED-009 A commitment is never on unstated weak grounds

> An author needs spottor to let them take a decision only on a solid basis, or with the risk accepted on the record.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24; an agent changed it alone since
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [REVIEW-R006](areas/REVIEW.md#review-r006) Weak grounds wait or say why

**Summary.**

The author needs each decision on solid grounds, or a record that it is not. Otherwise a weak basis stays hidden until the decision has locked in.

**Overview.**

Saying so on the record means one of two things: no more solid basis can be had, or the risk of going on without one is accepted. spottor holds this through REVIEW-R006: an item on weak grounds waits for them to grow more sure, or records why not, and the configuration sets whether it is refused or warned about (F42).

**Record.**

F24, raised by nikessel on 2026-11-23 while correcting the README's story: the tool helps correct course before decisions lock in. It became N9 of the needs draft. Session 2, batch 7 (2026-11-25), ruled the shape: wait on the rise, or give a reason.

- **Refers to:** [REVIEW-R006](areas/REVIEW.md#review-r006) Weak grounds wait or say why

### <a id="need-010"></a>NEED-010 A claim that no content can show false comes back for review

> An author needs spottor to bring back for review each claim that no content is able to show false, at a point they set.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24; an agent changed it alone since
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [REVIEW-R003](areas/REVIEW.md#review-r003) Every grade comes back; [REVIEW-R005](areas/REVIEW.md#review-r005) Every chain ends in a backstop; [REVIEW-R007](areas/REVIEW.md#review-r007) A deferral comes back; [REVIEW-R009](areas/REVIEW.md#review-r009) A fired event brings its waits back; [REVIEW-R010](areas/REVIEW.md#review-r010) A backstop fires at its date; [REVIEW-R012](areas/REVIEW.md#review-r012) Due items in the tally; [REVIEW-R015](areas/REVIEW.md#review-r015) A default review point; [REVIEW-R017](areas/REVIEW.md#review-r017) A snooze is recorded; [REVIEW-R024](areas/REVIEW.md#review-r024) Doing a deferred act ends its deferral; [REVIEW-R025](areas/REVIEW.md#review-r025) A deferral back too long is an error

**Summary.**

The author needs each claim that no content can show false to come back for review. Otherwise an assumption about agents, a library or how users work goes stale unseen.

**Overview.**

A **claim** is an assumption or a non-goal: a statement about the world that can stop being true. Drift is found two ways. NEED-012 finds it through content, which gives feedback at once, so content is checked wherever it can be. This need covers the rest, through events and time.

The point of review is an event in the spec where one can settle the claim, such as a spike that concludes or a need that comes into force; a time only where no event can (REVIEW-D005, REVIEW-D025).

**Detail.**

A review date has a cost: a claim that turns false a week after its review stays unseen until the next one. So an author sets each time by how likely the claim is to change and what it costs if it does. A claim whose falsity would hurt little can wait long.

The repository is part of the world too; what matters is only whether content can show the claim false. Content outside the repository, such as a web page, could be hashed too, but that needs the network (WONT-002). If that ever changes, such content is checked as content.

**Record.**

Session 1 (2026-11-23), N10 of the needs draft, from toulmin 0.6.0's need 006 (report a claim due for review), first worded as a claim "that the world falsifies". In the session 2 check-in (2026-11-24, F36), nikessel found "the world" confusing, since the repository is part of it, and the need was reworded to claims no content can show false. In batch 1, round 2, nikessel asked for events as well as times, from toulmin 0.6.0, which brings an assumption back when a spike concludes. On 2026-11-25 "can show" became "is able to show" in the statement, since spottor's language allows no modal word.

- **Refers to:** [NEED-012](needs.md#need-012) The spec and the content it governs stay in step; [REVIEW-D005](areas/REVIEW.md#review-d005) Which grades have a review point; [REVIEW-D025](areas/REVIEW.md#review-d025) Where the bound of a wait sits; [WONT-002](needs.md#wont-002) No network access

### <a id="need-011"></a>NEED-011 A builder adds nothing unwanted

> An author needs spottor to let them stop a builder from adding what it is likely to add unasked.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24; an agent changed it alone since
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [MODEL-R016](areas/MODEL.md#model-r016) A non-goal names its guards

**Summary.**

The author needs to stop a **builder**, whoever writes the code, usually the agent, from adding what it would likely add unasked. Unwanted code costs review, upkeep and attention.

**Overview.**

A non-goal names only what a builder is very likely to raise or build unless told not to; an option rejected in design belongs to its decision (F16). Each non-goal names its **guards**, sentences that say what it blocks (MODEL-R016). This spec has two: WONT-001 and WONT-002.

**Record.**

F16 (2026-11-23), on reading toulmin 0.6.0's seventeen non-goals: the agent had written them with too much automation, some mixed in a requirement, and some guarded against what no builder would try. It became N11 of the needs draft, from 0.6.0's need 005. In session 1, batch 7 (2026-11-24, F33), nikessel judged the brainstorm's candidates: a modern agent would ask before building any of them, except compatibility code.

- **Refers to:** [MODEL-R016](areas/MODEL.md#model-r016) A non-goal names its guards; [WONT-001](needs.md#wont-001) No compatibility on disk before the first release; [WONT-002](needs.md#wont-002) No network access

### <a id="need-012"></a>NEED-012 The spec and the content it governs stay in step

> An author needs spottor to report where an item and the content it governs went apart, and nothing where the governed content did not change.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24; an agent changed it alone since
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [ANCHOR-R003](areas/ANCHOR.md#anchor-r003) Drift is reported; [ANCHOR-R004](areas/ANCHOR.md#anchor-r004) No change, no drift; [ANCHOR-R006](areas/ANCHOR.md#anchor-r006) A moved range is found; [ANCHOR-R007](areas/ANCHOR.md#anchor-r007) Fix records the new place; [ANCHOR-R012](areas/ANCHOR.md#anchor-r012) The diff of a drift; [ANCHOR-R016](areas/ANCHOR.md#anchor-r016) Code with no record; [ANCHOR-R017](areas/ANCHOR.md#anchor-r017) A record no requirement names; [PARSE-R004](areas/PARSE.md#parse-r004) A formatter run is never drift; [PARSE-R005](areas/PARSE.md#parse-r005) Comments never drift; [REVIEW-R022](areas/REVIEW.md#review-r022) A due context; [REVIEW-R023](areas/REVIEW.md#review-r023) What a context explains

**Summary.**

The author needs spottor to report where an item and its content went apart, and stay quiet elsewhere. Reports on no change get waved through, and real change slips by.

**Overview.**

**Content** is what an anchor selects: a directory, a file, a range of lines or a named part of a file. **Drift** is what changed in it, or in its item, since the last review. Both halves of the statement are one aim: reports match what changed.

This need finds drift through content; NEED-010 finds it through events and time. What rests on it includes git's hashes (ANCHOR-D015), finding a moved range again (ANCHOR-D003), drift of Rust in its tokens only (PARSE-D002), and a context that is due when what it explains changes (REVIEW-D022).

**Record.**

Session 1 (2026-11-23), N12 of the needs draft, from toulmin 0.6.0's need 001, "report drift", which nikessel found too vague to act on (F15). In batch 7 (2026-11-24) nikessel wanted N13, "a report of change can be trusted", as a need of its own; in batch 8 the same day N13 was merged into this one, on the agent's reason that a false report is this need's problem. F21 and F28 shaped how content is anchored and hashed.

- **Refers to:** [NEED-010](needs.md#need-010) A claim that no content can show false comes back for review; [ANCHOR-D015](areas/ANCHOR.md#anchor-d015) Which hash an anchor holds for its content; [ANCHOR-D003](areas/ANCHOR.md#anchor-d003) What happens when an anchored range no longer matches; [PARSE-D002](areas/PARSE.md#parse-d002) What change to a Rust part counts as drift; [REVIEW-D022](areas/REVIEW.md#review-d022) What brings a context back for another look

### <a id="need-013"></a>NEED-013 Nothing goes unspecified unnoticed

> An author needs spottor to show them the content that no item governs.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24; an agent changed it alone since
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [ANCHOR-R008](areas/ANCHOR.md#anchor-r008) Ungoverned files are warnings

**Summary.**

The author needs to see the content that no item governs. That is code nobody specified, the plainest form of the oversight that spottor exists to keep.

**Overview.**

An item **governs** content when it says what the content does or holds, so a change to either is reported against the other. The configuration names the directories a spec governs, and a content file in them that no item governs and no rule excludes is a warning (ANCHOR-R008).

**Record.**

Session 1 (2026-11-23), N14 of the needs draft, from toulmin 0.6.0's need 016 (show code that no item anchors). The agent's note on the old needs: it "answers the oversight problem directly".

- **Refers to:** [ANCHOR-R008](areas/ANCHOR.md#anchor-r008) Ungoverned files are warnings

### <a id="need-014"></a>NEED-014 Whoever changes content finds the spec about it

> An author needs spottor to lead a person or an agent from a content file to the items that govern it.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24; an agent changed it alone since
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [ANCHOR-R009](areas/ANCHOR.md#anchor-r009) No spec id in content; [ANCHOR-R010](areas/ANCHOR.md#anchor-r010) From a file to its items; [ANCHOR-R011](areas/ANCHOR.md#anchor-r011) From a file to its neighbours

**Summary.**

A person or an agent about to change a file needs to find the items that govern it. Otherwise an edit breaks a requirement its author never saw.

**Overview.**

The way from a file to its items is `spottor which`, which lists the items that govern a file or a line, and for a file none governs, the items beside it (ANCHOR-R010). Spec ids are kept out of content files (ANCHOR-R009), so the command is the only way, and it cannot go stale as comments do.

**Record.**

Session 1 (2026-11-23), N15 of the needs draft, from toulmin 0.6.0's need 018 (list the items for a file): an agent changing code finds the spec about it.

- **Refers to:** [ANCHOR-R010](areas/ANCHOR.md#anchor-r010) From a file to its items; [ANCHOR-R009](areas/ANCHOR.md#anchor-r009) No spec id in content

### <a id="need-015"></a>NEED-015 Any content can be specified, not only code

> An author needs spottor to let them govern any content, whether code, a document or any other file.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24; an agent changed it alone since
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [ANCHOR-R001](areas/ANCHOR.md#anchor-r001) What an anchor selects; [ANCHOR-R005](areas/ANCHOR.md#anchor-r005) A heading selects its section; [GUIDE-R009](areas/GUIDE.md#guide-r009) The guide recommends a formatter for files read as bytes; [PARSE-R001](areas/PARSE.md#parse-r001) A parser for each extension; [PARSE-R002](areas/PARSE.md#parse-r002) Bytes by default; [PARSE-R003](areas/PARSE.md#parse-r003) A Rust symbol by its path; [PARSE-R010](areas/PARSE.md#parse-r010) A custom parser is allowed first; [PARSE-R012](areas/PARSE.md#parse-r012) The protocol of a custom parser

**Summary.**

The author needs to govern documents and other files, not only code. A requirement may be met by a privacy policy kept in the repository rather than by code.

**Overview.**

Code comes first. An anchor selects a directory, a file, some lines or a named part of a file (ANCHOR-D013). A parser for each file type finds the named parts: bytes by default, Rust built in, and a custom program for any other type (PARSE-D012). Links are not anchored (F21), and none would be fetched (WONT-002).

**Record.**

Session 1, question 1 (2026-11-23), nikessel: "In principle an anchor can point to any file, documents included, but the first use is code". F14, widened the same day with the privacy policy example. It became N16 of the needs draft, from toulmin 0.6.0's need 010 (any language through a profile).

- **Refers to:** [ANCHOR-D013](areas/ANCHOR.md#anchor-d013) What an anchor selects; [PARSE-D012](areas/PARSE.md#parse-d012) How spottor reads the parts of files in each language; [WONT-002](needs.md#wont-002) No network access

### <a id="need-016"></a>NEED-016 Items are written right the first time

> An author needs spottor to make sure the agent writes each item by the rules of the spec.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24; an agent changed it alone since
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [ANCHOR-R020](areas/ANCHOR.md#anchor-r020) Amend adds a shared reason; [CLI-R001](areas/CLI.md#cli-r001) A write that adds an error; [CLI-R002](areas/CLI.md#cli-r002) A dry run; [CLI-R017](areas/CLI.md#cli-r017) A subcommand for each kind; [CLI-R020](areas/CLI.md#cli-r020) A fixture for each diagnostic; [GUIDE-R001](areas/GUIDE.md#guide-r001) Guides need no repository; [GUIDE-R002](areas/GUIDE.md#guide-r002) A guide for each kind; [GUIDE-R004](areas/GUIDE.md#guide-r004) The rules at the end of help; [GUIDE-R008](areas/GUIDE.md#guide-r008) Each section of a guide is anchored; [LANG-R002](areas/LANG.md#lang-r002) A limit on length; [LANG-R003](areas/LANG.md#lang-r003) The pattern of a requirement; [LANG-R011](areas/LANG.md#lang-r011) One text checked alone; [LANG-R015](areas/LANG.md#lang-r015) The pattern of a need; [MODEL-R003](areas/MODEL.md#model-r003) No cycle of parents; [MODEL-R004](areas/MODEL.md#model-r004) No requirement before an area; [MODEL-R005](areas/MODEL.md#model-r005) Citations follow the area dependencies

**Summary.**

The agent needs to write each item by the spec's rules the first time. A wrong item found later costs a rewrite and a reviewer's time.

**Overview.**

spottor reaches the agent in two ways. Before a write, through its guides: one for each kind (GUIDE-R002), and the rules at the end of each command's help. At the write, through refusal: a write that adds an error writes nothing and names the errors (CLI-R001), and a dry run shows the diff first (CLI-R002). The guides start with the autonomy setup (F1).

**Record.**

Session 1 (2026-11-23), N17 of the needs draft, from toulmin 0.6.0's need 007 (show the rules before writing), which the agent suggested widening to the method and the autonomy setup first.

- **Refers to:** [GUIDE-R002](areas/GUIDE.md#guide-r002) A guide for each kind; [CLI-R001](areas/CLI.md#cli-r001) A write that adds an error; [CLI-R002](areas/CLI.md#cli-r002) A dry run

### <a id="need-017"></a>NEED-017 Each statement reads one way

> An author needs spottor to let a reader read each statement in one way only.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24; an agent changed it alone since
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [LANG-R001](areas/LANG.md#lang-r001) Only known words; [LANG-R004](areas/LANG.md#lang-r004) A declared subject; [LANG-R005](areas/LANG.md#lang-r005) One act for each response; [LANG-R006](areas/LANG.md#lang-r006) No modal word; [LANG-R007](areas/LANG.md#lang-r007) Vague words are warnings; [LANG-R008](areas/LANG.md#lang-r008) A deprecated term names its replacement; [LANG-R010](areas/LANG.md#lang-r010) Terms of another area; [LANG-R012](areas/LANG.md#lang-r012) A built-in term defined again; [LANG-R013](areas/LANG.md#lang-r013) Normative words in prose; [LANG-R014](areas/LANG.md#lang-r014) Subjects of an area; [LANG-R016](areas/LANG.md#lang-r016) The user group of a need; [LANG-R017](areas/LANG.md#lang-r017) The subject of a need; [VIEW-R006](areas/VIEW.md#view-r006) A view of the dictionary

**Summary.**

A reader needs each statement to have one meaning. A sentence that reads two ways lets the builder and the reviewer agree on different things.

**Overview.**

The controlled language holds it. A word in no dictionary and no vocabulary is an error (LANG-R001). A requirement has a subject its spec declares (LANG-R004), one act for each response (LANG-R005), no modal word such as "may" (LANG-R006), and a limit on length (LANG-R002). An area may define a word again where two parts of a system need two meanings (LANG-D001).

**Record.**

Session 1 (2026-11-23), N18 of the needs draft, from toulmin 0.6.0's need 008 (one meaning per word), reshaped: the need is that a reader reads each statement one way, and how far the language is checked was left to the session on language. F38 (session 2, 2026-11-24 and 25) gave the hard case: in nikessel's project db2, "commit" meant two things in two parts.

- **Refers to:** [LANG-R001](areas/LANG.md#lang-r001) Only known words; [LANG-R004](areas/LANG.md#lang-r004) A declared subject; [LANG-R005](areas/LANG.md#lang-r005) One act for each response; [LANG-R006](areas/LANG.md#lang-r006) No modal word; [LANG-R002](areas/LANG.md#lang-r002) A limit on length; [LANG-D001](areas/LANG.md#lang-d001) Which terms the texts of an area read

### <a id="need-018"></a>NEED-018 A citation stays correct

> An author needs spottor to keep each citation of an item leading to what it meant when it was made.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24; an agent changed it alone since
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [ANCHOR-R019](areas/ANCHOR.md#anchor-r019) A shared reason the spec lacks; [CLI-R009](areas/CLI.md#cli-r009) Move to another area; [CLI-R010](areas/CLI.md#cli-r010) Mentions follow a new id; [CLI-R011](areas/CLI.md#cli-r011) An old id still leads to its item; [CLI-R012](areas/CLI.md#cli-r012) A collision takes the next id; [CLI-R013](areas/CLI.md#cli-r013) Amend keeps the id; [CLI-R014](areas/CLI.md#cli-r014) The main branch is found; [LANG-R009](areas/LANG.md#lang-r009) A new definition brings users back; [MODEL-R007](areas/MODEL.md#model-r007) The next id is computed; [MODEL-R008](areas/MODEL.md#model-r008) No id held twice; [MODEL-R009](areas/MODEL.md#model-r009) No broken link; [MODEL-R018](areas/MODEL.md#model-r018) A change of context keeps the revision; [MODEL-R023](areas/MODEL.md#model-r023) A reference to no item; [MODEL-R024](areas/MODEL.md#model-r024) A lost quote; [REVIEW-R001](areas/REVIEW.md#review-r001) A changed citation is due; [REVIEW-R013](areas/REVIEW.md#review-r013) A review records the revisions; [REVIEW-R014](areas/REVIEW.md#review-r014) A rephrase is marked

**Summary.**

Whoever cites an item needs its id to keep leading to what it meant. Otherwise an old citation, in the spec, a commit or a document, points elsewhere unnoticed.

**Overview.**

A **revision** is a hash over the parts of an item that hold its meaning; a **pin** is what a link holds of its target, its revision. A change of meaning is another item under another id, and `amend` only rewords or adds (F18). An id is never given twice (MODEL-R008), and an old id still leads to its item after a move (CLI-R011). When a cited item changes, what cites it comes back for review (REVIEW-R001).

**Record.**

Session 1 (2026-11-23), N19 of the needs draft, from toulmin 0.6.0's need 002 (an id keeps its meaning). F18 (2026-11-23): 0.6.0 let a statement be rewritten in place, with nothing to stop a change of meaning, and nikessel asked for a command whose name says the purpose stays. F10 added that a deleted id is never reused.

- **Refers to:** [MODEL-R008](areas/MODEL.md#model-r008) No id held twice; [CLI-R011](areas/CLI.md#cli-r011) An old id still leads to its item; [REVIEW-R001](areas/REVIEW.md#review-r001) A changed citation is due

### <a id="need-019"></a>NEED-019 The spec holds what matters now, without losing what came before

> An author needs spottor to keep the main spec to what is live, and keep what was retired.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24; an agent changed it alone since
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [MODEL-R010](areas/MODEL.md#model-r010) One lifecycle; [MODEL-R011](areas/MODEL.md#model-r011) Retired items leave the main files; [MODEL-R012](areas/MODEL.md#model-r012) A cause for each retired item; [REVIEW-R004](areas/REVIEW.md#review-r004) Every deferral comes back; [REVIEW-R008](areas/REVIEW.md#review-r008) A deferred act holds back its warnings; [REVIEW-R016](areas/REVIEW.md#review-r016) A deferred area defers its items

**Summary.**

The author needs the spec to show only what is live, while retired items stay readable. A retired item left in view is noise at best, misread at worst.

**Overview.**

A retired item, deleted or superseded, moves to a file of retired items that spottor still reads (MODEL-R011), with a cause (MODEL-R012). Git keeps the content. Work put off is kept apart from retired work: "later" is a state, and a deferral waits on one act of an item (REVIEW-D008).

**Record.**

F10 (2026-11-23): toulmin 0.6.0 never deleted an item, and withdrawn and superseded items stayed in the main files. nikessel asked for deletion that keeps the id used, retired items out of the main files, and "retired" as one concept for all of them. It became N20 of the needs draft.

- **Refers to:** [MODEL-R011](areas/MODEL.md#model-r011) Retired items leave the main files; [MODEL-R012](areas/MODEL.md#model-r012) A cause for each retired item; [REVIEW-D008](areas/REVIEW.md#review-d008) How a deferral relates to the later state

### <a id="need-020"></a>NEED-020 A check never passes on a misread file

> An author needs spottor never to pass a check on a spec file that it read wrong or only in part.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-12-02
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [PARSE-R006](areas/PARSE.md#parse-r006) A file that does not parse; [STORE-R004](areas/STORE.md#store-r004) A malformed file is never loaded

**Summary.**

The author needs a check to fail, not pass, on a spec file it misread. Hand edits and merges break files; a pass on half a file hides that.

**Overview.**

A malformed spec file, such as one with merge conflict markers, is reported and none of it is loaded (STORE-R004); a content file that does not parse is reported too (PARSE-R006). The dimension DIM-003 sets the bar: what git does when it meets a corrupt object.

**Record.**

Session 1 (2026-11-23), N21 of the needs draft, from toulmin 0.6.0's need 012 (trust what is read from an edited file). The agent's note on the old needs: "Hand edits and git merges are certain."

- **Refers to:** [STORE-R004](areas/STORE.md#store-r004) A malformed file is never loaded; [PARSE-R006](areas/PARSE.md#parse-r006) A file that does not parse; [DIM-003](needs.md#dim-003) Malformed files

### <a id="need-021"></a>NEED-021 A spec is usable without the tool

> An author needs spottor to let other programs and people read a spec without spottor.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24; an agent changed it alone since
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [ANCHOR-R002](areas/ANCHOR.md#anchor-r002) The blob hash of git; [ANCHOR-R025](areas/ANCHOR.md#anchor-r025) The object format of the repository; [ANCHOR-R026](areas/ANCHOR.md#anchor-r026) Content as git would store it; [CLI-R005](areas/CLI.md#cli-r005) JSON for programs; [GUIDE-R011](areas/GUIDE.md#guide-r011) The method guide says an agent can write a viewer; [STORE-R005](areas/STORE.md#store-r005) Canonical form is checked; [STORE-R006](areas/STORE.md#store-r006) Canonical form on request; [STORE-R011](areas/STORE.md#store-r011) A file for each item; [VIEW-R003](areas/VIEW.md#view-r003) Views in step

**Summary.**

Other programs, and people reading a diff, need to read a spec without spottor. A format only spottor reads ties every script, review and reader to the tool.

**Overview.**

A spec is JSON, one file for each item (STORE-D001), kept in a canonical form so diffs stay small (STORE-R005). Content is hashed as git hashes it (ANCHOR-D015), so any git tool computes the same. A committed markdown view that differs from what spottor writes is an error (VIEW-R003), and diagnostics come as JSON on request (CLI-R005).

**Record.**

Session 1 (2026-11-23), N22 of the needs draft, from toulmin 0.6.0's need 019 (any program reads the files), reshaped on the agent's suggestion: the readers include people reading diffs, and the file format was left to the session on storage. nikessel ruled JSON, one file per item, on 2026-11-25 (SG-STOR-01).

- **Refers to:** [STORE-D001](areas/STORE.md#store-d001) The format each item is written in; [STORE-R005](areas/STORE.md#store-r005) Canonical form is checked; [ANCHOR-D015](areas/ANCHOR.md#anchor-d015) Which hash an anchor holds for its content; [VIEW-R003](areas/VIEW.md#view-r003) Views in step; [CLI-R005](areas/CLI.md#cli-r005) JSON for programs

### <a id="need-022"></a>NEED-022 It fits any repository's layout

> An author needs spottor to fit the layout of any repository, large ones included.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24; an agent changed it alone since
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [CLI-R015](areas/CLI.md#cli-r015) A check with no git; [CLI-R016](areas/CLI.md#cli-r016) History needs git; [CLI-R019](areas/CLI.md#cli-r019) A typed path from where spottor runs; [STORE-R008](areas/STORE.md#store-r008) The configuration cascades; [STORE-R009](areas/STORE.md#store-r009) Each spec below the run; [STORE-R010](areas/STORE.md#store-r010) The lock is in the git directory; [STORE-R015](areas/STORE.md#store-r015) The spec around the run; [STORE-R016](areas/STORE.md#store-r016) The only spec

**Summary.**

An author needs spottor to fit any repository's layout, large ones with several specs included. A tool that wants one spec at the root fits few real repositories.

**Overview.**

It touches where spottor looks and what it needs:
- configuration cascades from the current directory up to the top of the repository (STORE-R008);
- a run uses the spec around it, else the specs below it, else the only one (STORE-D010);
- a typed path is read from where spottor runs (CLI-D019);
- a spec is checked with no git at all (CLI-R015), and a command that needs history says so when git is absent (CLI-R016).

**Record.**

Session 1 (2026-11-23), N23 of the needs draft, from toulmin 0.6.0's need 015 (any repository, given only a config). F19 (2026-11-23): 0.6.0 had one `toulmin.toml` at the root; nikessel asked for any directory, several specs, and configuration that cascades as Cargo's does. Finding the spec from anywhere came with the context design (2026-11-26).

- **Refers to:** [STORE-R008](areas/STORE.md#store-r008) The configuration cascades; [STORE-D010](areas/STORE.md#store-d010) Which spec a run uses, given where it runs; [CLI-D019](areas/CLI.md#cli-d019) Where a path typed on the command line is read from; [CLI-R015](areas/CLI.md#cli-r015) A check with no git; [CLI-R016](areas/CLI.md#cli-r016) History needs git

### <a id="need-023"></a>NEED-023 An upgrade never silently breaks a spec

> An author needs spottor to let them upgrade spottor without breaking or losing a spec unnoticed.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24; an agent changed it alone since
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [STORE-R007](areas/STORE.md#store-r007) A newer format is refused

**Summary.**

An author needs to upgrade spottor without a spec breaking or getting lost unnoticed. Once spottor is released, specs outlive any one version of it.

**Overview.**

A spec records the version of its format; a binary refuses a format newer than it reads (STORE-R007), and `check --fix` moves an older spec forward (STORE-D013). It applies from the first release on crates.io. Until then the non-goal WONT-001 holds: no compatibility with what an earlier build wrote.

**Record.**

Session 1 (2026-11-23), N24 of the needs draft, from toulmin 0.6.0's need 020 (a version pin). F17 reversed 0.6.0's non-goal "no support for old files": semantic versioning, format changes marked compatible or breaking, migration. F29 dropped the pin set by hand. Batch 5 (2026-11-24) settled that an older binary refuses a spec in a later format (NEED-024).

- **Refers to:** [STORE-R007](areas/STORE.md#store-r007) A newer format is refused; [STORE-D012](areas/STORE.md#store-d012) How a spec records the format it is written in; [STORE-D013](areas/STORE.md#store-d013) How a spec moves to a newer format; [WONT-001](needs.md#wont-001) No compatibility on disk before the first release; [NEED-024](needs.md#need-024) A newer spec is read when nothing breaks

### <a id="need-024"></a>NEED-024 A newer spec is read when nothing breaks

> An author needs spottor to let a binary read a spec written by a newer version when no breaking format change is between them.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-24; an agent changed it alone since
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [STORE-R014](areas/STORE.md#store-r014) A newer format with the same first number is read

**Summary.**

An author running spottor in two places, such as two machines or CI, needs an older binary to read a newer spec when no breaking change lies between them.

**Overview.**

Without it, one upgrade forces every binary to upgrade at once. The format version has a first number that changes only with a breaking change, and a binary reads a newer format with the same first number (STORE-R014). Telling compatible from breaking changes in full waits on nikessel's type schema crate (F29).

**Record.**

Session 1, batch 5, question 4 (2026-11-24): nikessel chose neither a format version nor a table of breaking versions "for now: refuse", with proper compatibility later through the type schema crate, as a deferred need (N24a). Under toulmin 0.6.0 it was written as proposed, since an anticipated need had to rest on an assumption in an area, and there were no areas yet (batch 9, question 2). Draft SG-MODL-03 planned a deferral; instead it was made active on 2026-11-25 with STORE-R014, written by the agent as one of five needs that had no requirement.

- **Refers to:** [STORE-R014](areas/STORE.md#store-r014) A newer format with the same first number is read; [STORE-R007](areas/STORE.md#store-r007) A newer format is refused

### <a id="need-025"></a>NEED-025 It is fast enough to run on every edit

> An author needs spottor to finish soon enough that they run it on every edit, push and hook.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24; an agent changed it alone since
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [CLI-R006](areas/CLI.md#cli-r006) Exit code for a denied check; [CLI-R007](areas/CLI.md#cli-r007) Exit code for a failed run; [PARSE-R009](areas/PARSE.md#parse-r009) A custom parser runs once; [PARSE-R011](areas/PARSE.md#parse-r011) A failing parser is stopped; [STORE-R013](areas/STORE.md#store-r013) A cache by content hash; [VIEW-R008](areas/VIEW.md#view-r008) A warm check within a second

**Summary.**

An author, and the agent working for them, need spottor fast enough to run on every edit, push and hook. A slow check gets skipped, and then drift goes unseen.

**Overview.**

The targets: a check of 500 items in a repository of 10,000 files within one second warm and ten seconds cold (VIEW-D001). Speed comes from skipping work, as git does: each parsed file is cached by its content hash (STORE-R013), with no resident process (F33).

**Record.**

F12 (2026-11-23): toulmin 0.6.0's README claimed about 150 ms per check, but in nikessel's use it was slow to load its files; speed is a need, not a non-goal. It became N25 of the needs draft, from 0.6.0's need 021 (answer at once). nikessel ruled the targets on 2026-11-25 (SG-VIEW-04), looser than the agent's draft, since the agent is the main user and is used to waiting a little for a call.

- **Refers to:** [VIEW-D001](areas/VIEW.md#view-d001) How fast a check has to be; [STORE-R013](areas/STORE.md#store-r013) A cache by content hash

### <a id="need-026"></a>NEED-026 It stays fast on a very large repository

> An author needs spottor to finish soon enough for every edit, push and hook on a repository with very many files.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-24; an agent changed it alone since
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [STORE-R018](areas/STORE.md#store-r018) An index of content hashes; [VIEW-R009](areas/VIEW.md#view-r009) One second on a repository of ten thousand files

**Summary.**

An author with a very large repository needs spottor fast enough there for every edit, push and hook. The repositories that most need a spec are often the largest.

**Overview.**

A lean binary with git-style caching comes first. Git is fast without a resident process because it skips work, and adds an optional file-system monitor only for very large repositories. A process that watches the files, as that monitor does, is one way to meet this need if caching is not enough. VIEW-R009 holds the bar on a repository of ten thousand files.

**Record.**

Session 1, batch 7, question 1 (2026-11-24, F33): among the non-goals the agent proposed was "a daemon or file watcher"; nikessel ruled it a need likely wanted later, not a non-goal. It became N25a of the needs draft, deferred, and was written as proposed for the reason given in NEED-024. On 2026-11-25 the agent set the speed bar for a repository of 1,000,000 files on nikessel's behalf (SG-VIEW-04); the need was made active with VIEW-R009, which states ten thousand files.

- **Refers to:** [VIEW-R009](areas/VIEW.md#view-r009) One second on a repository of ten thousand files; [NEED-025](needs.md#need-025) It is fast enough to run on every edit

### <a id="need-027"></a>NEED-027 It does not flood its caller

> An author needs spottor to give its caller no more output than the caller is able to use.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24; an agent changed it alone since
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [CLI-R003](areas/CLI.md#cli-r003) Levels from the configuration; [CLI-R004](areas/CLI.md#cli-r004) Long output goes to a file; [CLI-R008](areas/CLI.md#cli-r008) Only new errors against a base commit; [VIEW-R012](areas/VIEW.md#view-r012) Shown to a level

**Summary.**

The caller, often an agent with limited context, needs no more output than it can use. A flood crowds out the work, and the line that matters gets lost.

**Overview.**

Output past a set length goes to a file, and the path is printed (CLI-R004). The configuration sets the level of each diagnostic (CLI-R003). A check against a base commit reports only the errors a change adds (CLI-R008). `show --level` prints a context only to the depth asked for (VIEW-D008).

**Record.**

F22 (2026-11-23): Claude Code already saves long tool output to a file and gives the path; spottor doing it itself serves other agents and people too. It became N26 of the needs draft. On 2026-11-25 "it can use" became "the caller is able to use" in the statement, since spottor's language allows no modal word.

- **Refers to:** [CLI-R004](areas/CLI.md#cli-r004) Long output goes to a file; [CLI-R003](areas/CLI.md#cli-r003) Levels from the configuration; [CLI-R008](areas/CLI.md#cli-r008) Only new errors against a base commit; [VIEW-D008](areas/VIEW.md#view-d008) How deep a context is shown, and who picks

### <a id="need-028"></a>NEED-028 Existing content can be specified

> An author needs spottor to let them write a spec for content that already exists.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24; an agent changed it alone since
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [CLI-R018](areas/CLI.md#cli-r018) Existing content can be anchored

**Summary.**

An author with code that already exists needs to write a spec for it. Most software is not started fresh, and a tool only for fresh projects misses it.

**Overview.**

An author can anchor an item to content that existed before it (CLI-R018). Linking existing code to a requirement leaves the mode that code was written at alone, since the mode belongs to the code (AUTO-D015). A guided flow for adopting a whole code base is a separate choice (CLI-D014).

**Record.**

Session 1 (2026-11-23), N27 of the needs draft, from toulmin 0.6.0's need 027 (a spec for code that exists). F1 holds here too: the autonomy setup is the first step for a spec added to an existing code base as well.

- **Refers to:** [CLI-R018](areas/CLI.md#cli-r018) Existing content can be anchored; [AUTO-D015](areas/AUTO.md#auto-d015) Where the mode of code is recorded; [CLI-D014](areas/CLI.md#cli-d014) When spottor supports writing a spec for code that already exists

### <a id="need-029"></a>NEED-029 A person reads the whole spec

> An author needs spottor to let a person read a spec end to end as documents.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24; an agent changed it alone since
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [ANCHOR-R018](areas/ANCHOR.md#anchor-r018) A shared reason is shown; [MODEL-R028](areas/MODEL.md#model-r028) One graph of items and links; [VIEW-R001](areas/VIEW.md#view-r001) A view of each area; [VIEW-R002](areas/VIEW.md#view-r002) An index of each spec; [VIEW-R004](areas/VIEW.md#view-r004) An id with its title; [VIEW-R005](areas/VIEW.md#view-r005) The same views each time; [VIEW-R013](areas/VIEW.md#view-r013) Every level in the views

**Summary.**

A person needs to read a spec end to end as documents, not item by item through a tool. Review and understanding need the whole picture in reading order.

**Overview.**

`spottor render` writes markdown views: an index of each spec (VIEW-R002), a page for each area (VIEW-R001), a trace table (VIEW-R007) and others. The same spec gives the same views (VIEW-R005), and every level of each context is printed (VIEW-R013). What spottor writes beyond markdown is a separate choice (VIEW-D002).

**Record.**

Session 1 (2026-11-23), N28 of the needs draft, from toulmin 0.6.0's need 022 (read a spec in a browser), reshaped on the agent's suggestion to "a person reads the whole spec as documents", which rendered markdown meets. In session 2, batch 10 (2026-11-25), nikessel asked for a viewer to click through the spec; it became a separate local repository, not specced.

- **Refers to:** [VIEW-R002](areas/VIEW.md#view-r002) An index of each spec; [VIEW-R001](areas/VIEW.md#view-r001) A view of each area; [VIEW-R007](areas/VIEW.md#view-r007) A trace table; [VIEW-R005](areas/VIEW.md#view-r005) The same views each time; [VIEW-R013](areas/VIEW.md#view-r013) Every level in the views; [VIEW-D002](areas/VIEW.md#view-d002) In what form a person reads a spec

### <a id="need-030"></a>NEED-030 A run cut short never breaks a spec

> An author needs spottor never to leave a spec file broken or in part when a run stops before it finishes.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24; an agent changed it alone since
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [STORE-R001](areas/STORE.md#store-r001) Atomic writes; [STORE-R002](areas/STORE.md#store-r002) One writer at a time; [STORE-R003](areas/STORE.md#store-r003) A stale lock is reported; [STORE-R012](areas/STORE.md#store-r012) A broken index is built again

**Summary.**

An author needs a spec to survive a crash, a power loss or a full disk mid-write. A half-written spec file loses work and breaks the next check.

**Overview.**

The bar is what git does, weighed by risk: spottor is not a database and runs no service, and a failed run is seen by whoever runs it again (F35). DIM-001 says how a cut run is met and where spottor does less; DIM-002 covers two runs at once. Writes go through a temporary file renamed over the old one (STORE-R001).

**Record.**

Session 1, batch 10, question 1 (2026-11-24): toulmin 0.6.0 would not render while eight core dimensions were unanswered. nikessel took none of the agent's options and ruled that spottor must survive a crash or power loss mid-write, at git's bar (F35). This need was written the same day with the three dimensions.

- **Refers to:** [DIM-001](needs.md#dim-001) Runs cut short; [DIM-002](needs.md#dim-002) Concurrent runs; [STORE-R001](areas/STORE.md#store-r001) Atomic writes

### <a id="need-031"></a>NEED-031 Time is measured, not estimated

> An author needs spottor to let them measure how long the work on a spec takes.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25; an agent changed it alone since
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [AUTO-R012](areas/AUTO.md#auto-r012) A toggle starts a period; [AUTO-R013](areas/AUTO.md#auto-r013) A timeout ends a period; [AUTO-R014](areas/AUTO.md#auto-r014) Overlapping periods; [AUTO-R015](areas/AUTO.md#auto-r015) Writes need the human; [AUTO-R016](areas/AUTO.md#auto-r016) The current spec; [AUTO-R017](areas/AUTO.md#auto-r017) Active time

**Summary.**

The author needs to know how long work on a spec takes, from a record rather than a guess. Neither the human's nor the agent's estimate is a good answer.

**Overview.**

A **period** is a time in which a human was active, from a toggle on to a toggle off or a timeout; the **activity log** holds the periods. Working days measure badly, since the human runs several sessions at once. The research found that nothing in reach records reading or thinking (EV-005).

What rests on it: the toggle (AUTO-D001), the timeout (AUTO-D002), active time per spec (AUTO-R017), and any study of the cost of each rung, made outside spottor (AUTO-D021).

**Record.**

F46, raised by nikessel on 2026-11-25 after asking how long the spec would take: time should be computed from what is logged, judged by neither the human nor the agent. nikessel's examples: how long a need takes to settle, how long a requirement takes to build, and whether one should be split. The research (EV-005) was gathered the same day, and the ruling on the toggle followed.

- **Refers to:** [EV-005](needs.md#ev-005) Research: measuring time, focus and churn; [AUTO-D001](areas/AUTO.md#auto-d001) How spottor learns when the human is active; [AUTO-D002](areas/AUTO.md#auto-d002) What ends a period the human forgot to end; [AUTO-R017](areas/AUTO.md#auto-r017) Active time; [AUTO-D021](areas/AUTO.md#auto-d021) Whether spottor reports the later cost of each mode
- **Quotes** [EV-005](needs.md#ev-005) Research: measuring time, focus and churn: "Nothing records keyboard or mouse input, which window has focus, or whether a prompt was dictated."

### <a id="need-032"></a>NEED-032 The documented defaults are the tool's defaults

> An author needs spottor to let them read, in one file, the default it uses for every option.

- **Status:** proposed since 2026-11-26
- **Last seen by a human:** 2026-11-26; an agent changed it alone since
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [STORE-R017](areas/STORE.md#store-r017) An example configuration

**Summary.**

A user needs one file listing every option's default, and to trust the tool uses them. Defaults copied by hand into documents drift from the code.

**Overview.**

spottor ships `spottor.example.toml`, every option at the value it takes when unset, held to the code by a test (STORE-D011, STORE-R017). This repository's own `spottor.toml` is not that file: it sets values that differ from the defaults.

```toml
# spottor.example.toml: every option, at its default
[context]
summary = { max = 60 }
```

**Record.**

nikessel, round 1 of the context design (2026-11-26, context-writing.md): an example configuration lists every option at its default, a test keeps the code and the example in step, and "A need and a requirement against drift." Agreed in round 2 and, with the item list, in round 3 the same day. The agent wrote it for nikessel in Phase 0.

- **Refers to:** [STORE-D011](areas/STORE.md#store-d011) Where a user reads the default of every option; [STORE-R017](areas/STORE.md#store-r017) An example configuration

## Non-goals

### <a id="wont-001"></a>WONT-001 No compatibility on disk before the first release

> The spec has no need for spottor to read spec files that an earlier build wrote, before spottor is first published.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel

**Summary.**

Before its first release, spottor reads only the spec files its own build writes. Until then only this repository holds spec files, so compatibility code would guard nothing.

**Overview.**

A builder adds compatibility unasked: readers for each earlier format, shims for missing fields, a migration per change. Before release, a format change is instead applied once to this repository and every build writes the files again.

Including it later costs nothing extra: from the first release on crates.io, NEED-023 holds and the version record with its migrations takes over (STORE-D012, STORE-D013).

**Record.**

F23 (2026-11-23), amending F17, and NG1 of the session 1 needs draft. It reverses toulmin 0.6.0's non-goal "no support for old files" only from the first release. That old non-goal was F16's one good example, since a builder writes compatibility code unasked, and the briefing found it broken in 0.6.0 itself (EV-001). In batch 7 (2026-11-24, F33) nikessel found compatibility code the one candidate a modern agent adds without asking.

- **Refers to:** [NEED-023](needs.md#need-023) An upgrade never silently breaks a spec; [STORE-D012](areas/STORE.md#store-d012) How a spec records the format it is written in; [EV-001](needs.md#ev-001) Briefing 1: needs, users, non-goals, systems
- **Quotes** [EV-001](needs.md#ev-001) Briefing 1: needs, users, non-goals, systems: "The non-goal "no support for old files" sits beside schema shims for files written before modes and causes existed."

### <a id="wont-002"></a>WONT-002 No network access

> The spec has no need for spottor to reach the network, for links, updates or anything else.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel

**Summary.**

spottor never reaches the network. A result from it can fail or vary for reasons outside the repository, so a check that rests on it cannot be trusted.

**Overview.**

A builder would add it unasked: "any content" invites links to check, pages to fetch, and an update check is a common habit. What spottor reads instead is the files, git, its configuration and the date, which a run is given and tests set. It depends on no network crate.

Including it later means checks that can fail for outside reasons. NEED-010 says what would follow: content outside the repository is checked as content.

**Record.**

Session 1, batch 7, question 1 (2026-11-24): of the agent's four proposed non-goals, nikessel kept only network access, widened to "nothing that is not deterministic". Batch 8 the same day narrowed it to "nothing potentially unreliable": the clock is an input, and tests set it. Determinism went to a requirement, and the non-goal kept the network, the part a builder could reach for (F33).

- **Refers to:** [NEED-010](needs.md#need-010) A claim that no content can show false comes back for review

## Dimensions

### <a id="dim-001"></a>DIM-001 Runs cut short

> A run stops before its writes finish, because the process crashes, the host loses power or the disk is full.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Kind:** fault
- **Degrees, mildest first:** whole run; cut run

**Summary.**

The fault of a run that stops before its writes finish: a crash, a power loss or a full disk. It holds spottor to git's bar for whole files (NEED-030).

**Overview.**

A **dimension** is a condition the product runs under, with degrees from mildest to worst: here a whole run and a cut run. Each area says whether a dimension applies to it or why not. STORE meets this one; the areas that write through STORE point to it, and the areas that read and write no files are outside it.

For every dimension the bar is what git does, unless that is far out of scope, weighed by risk (F35). Where spottor does less, the context says so and why.

**Detail.**

**How STORE meets it**, as git does: each file is written beside the old one, synced to disk, and renamed over it, so a reader finds the whole old file or the whole replacement, never part of one (STORE-R001). A full disk fails the write before the rename: the old file stays and the error is reported.

```text
write  items/001.json.tmp   ->  sync  ->  rename over items/001.json  ->  sync the directory
```

spottor's parse cache in the git directory can be rebuilt from the content at any time, so an entry that cannot be read is parsed again (STORE-R012).

**Corner cut:** a command that writes several files is not atomic as a whole. A cut run can leave some files written and others not. `check` reports what no longer fits, and since spec files are under git, git shows and undoes the rest. Atomic commands would need a journal, which a tool whose runs are cheap to repeat does not warrant.

**Record.**

Session 1, batch 10 (2026-11-24): toulmin 0.6.0 would not render the spec while its eight core dimensions were unanswered. nikessel ruled that spottor must survive a crash or power loss mid-write, at git's bar (F35). Process crash, power loss and full disk became this dimension; clock jump, CPU load and memory pressure are excluded in the spec's settings, each with its reason.

- **Refers to:** [NEED-030](needs.md#need-030) A run cut short never breaks a spec; [STORE-R001](areas/STORE.md#store-r001) Atomic writes; [STORE-R012](areas/STORE.md#store-r012) A broken index is built again

### <a id="dim-002"></a>DIM-002 Concurrent runs

> Another run of the tool, or of git, writes or reads the same files at the same time.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Kind:** load
- **Degrees, mildest first:** lone run; concurrent run

**Summary.**

The load of two runs, of spottor or git, on the same files at once. Agents call tools in parallel, and two writes could take the same id.

**Overview.**

Its degrees are a lone run and a concurrent run. STORE meets it; the other areas answer it as they answer DIM-001. The bar is git's, as for every dimension (F35).

**Detail.**

**How STORE meets it**, as git does with its index lock: a run that writes takes a lock file in the git directory first. When another run holds it, the write is refused at once, naming the lock, without waiting (STORE-R002). A lock left by a process that is gone is reported with how to remove it (STORE-R003):

```text
the write lock .git/spottor/lock was left by process 4242, which is no longer running; if no spottor run is active, remove it with `rm .git/spottor/lock`
```

**Corner cut:** a run that only reads takes no lock. While another run writes several files, it can see some files changed and some not, and its report can be wrong once. Running it again gives the right report; locking reads would slow every check to guard a rare case.

**Record.**

Session 1, batch 10 (2026-11-24), with DIM-001. In the session 2 check-in the same day (F35), nikessel first answered that concurrent runs were out of scope, with only a line in the docs, since a lock leaves stale locks after a crash. The agent gave the facts: agents call tools in parallel, and `new` takes the next free id. nikessel took the answer back the same day, and the lock stayed.

- **Refers to:** [STORE-R002](areas/STORE.md#store-r002) One writer at a time; [STORE-R003](areas/STORE.md#store-r003) A stale lock is reported

### <a id="dim-003"></a>DIM-003 Malformed files

> A file that the tool reads is not in the form it expects, such as a spec file broken by a merge.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Kind:** fault
- **Degrees, mildest first:** well-formed file; malformed file

**Summary.**

The fault of a file not in the form spottor expects, such as a spec file a merge broke. It keeps a check from passing on a misread file (NEED-020).

**Overview.**

Its degrees are a well-formed file and a malformed file. STORE meets it for spec files and PARSE for content files; the areas that read and write no files are outside it. The bar is git's, as for every dimension (F35).

**Detail.**

As git does when it meets a corrupt object, spottor stops and names the file. A malformed spec file, such as one with merge conflict markers, is reported and none of it is loaded (STORE-R004). A content file that does not parse is reported where an anchor names a part of it (PARSE-R006); an anchor on a whole file or a directory needs no parse.

**Record.**

Session 1, batch 10 (2026-11-24), with DIM-001. The agent's option to exclude every core dimension was set aside in that batch because it would contradict NEED-020.

- **Refers to:** [NEED-020](needs.md#need-020) A check never passes on a misread file; [STORE-R004](areas/STORE.md#store-r004) A malformed file is never loaded; [PARSE-R006](areas/PARSE.md#parse-r006) A file that does not parse

## Reports

### <a id="ev-001"></a>EV-001 Briefing 1: needs, users, non-goals, systems

[briefing-01-needs.md](../reports/briefing-01-needs.md)

- **Status:** active since 2026-11-23
- **Last seen by a human:** 2026-11-23
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Grade:** high, review 2027-01-25
- **Content reviewed at:** `3657294cb18d`

**Summary.**

What toulmin 0.6.0, the tool spottor replaces, says about its users, needs, non-goals, systems and core dimensions, gathered for session 1. Facts only.

**Overview.**

It was read from 0.6.0's README, its guides and its own spec, and groups the 27 old needs and 17 non-goals, ending with the strains worth deciding on purpose. Session 1's questions on who the tool serves and which old needs to keep start from it, and so does the decision on user groups (MODEL-D022). The needs do not cite it: in batch 9 (2026-11-24) nikessel ruled that a briefing shows a question was asked, not that a need is real.

- **Refers to:** [MODEL-D022](areas/MODEL.md#model-d022) Which groups of users this spec names

### <a id="ev-002"></a>EV-002 Briefing 1b: the subject of a requirement

[briefing-01b-subjects.md](../reports/briefing-01b-subjects.md)

- **Status:** active since 2026-11-23
- **Last seen by a human:** 2026-11-23
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Grade:** high, review 2027-01-25
- **Content reviewed at:** `9dc24d300e56`

**Summary.**

What requirement standards and tools say about the subject of a requirement, and what toulmin 0.6.0 enforced, gathered for session 1, question 4.

**Overview.**

It draws on EARS, the INCOSE guide's rule R3, Ivy Hooks, GEARS and projects in practice, and lists the axes the question spans: one subject or one per level or area, the form of the subject, a fixed rule or a setting, and what is checked. The decision on the subject of a requirement rests on it (LANG-D010).

- **Refers to:** [LANG-D010](areas/LANG.md#lang-d010) Which subjects a requirement may name

### <a id="ev-003"></a>EV-003 Briefing 2: the item model

[briefing-02-item-model.md](../reports/briefing-02-item-model.md)

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Grade:** high, review 2027-01-25
- **Content reviewed at:** `f5a79e005099`

**Summary.**

How toulmin 0.6.0 models its items, beside comparable tools, gathered for session 2: kinds, statuses, levels, parents, links as a graph, and grades.

**Overview.**

It was read from 0.6.0's guides, its help, its model types and its own spec, and from the public documents of comparable tools. It ends with the strains worth deciding on purpose. Most of the first decisions of the item model rest on it, from the kinds of item to what carries a grade (MODEL-D001, MODEL-D013).

- **Refers to:** [MODEL-D001](areas/MODEL.md#model-d001) Which kinds of item a spec holds; [MODEL-D013](areas/MODEL.md#model-d013) Which items and links carry a grade; [EV-003](needs.md#ev-003) Briefing 2: the item model
- **Quotes** [EV-003](needs.md#ev-003) Briefing 2: the item model: "Each kind has its own words for the same few states: active, accepted, held, valid, concluded all mean "in force"."

### <a id="ev-004"></a>EV-004 Research: one parent or several

[research-02-parents.md](../reports/research-02-parents.md)

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Grade:** medium, review 2027-01-25
- **Content reviewed at:** `49c17a0c189d`

**Summary.**

What standards, literature and tools say on whether a requirement has one parent or several, gathered for session 2.

**Overview.**

It covers ISO/IEC/IEEE 29148, the INCOSE guides, NASA's handbook, forum practice around DOORS, SysML, Doorstop and others; items marked unverified come from a search summary or memory. The decisions to allow several parents and to hold a reason on each extra one rest on it (MODEL-D006, MODEL-D007).

- **Refers to:** [MODEL-D006](areas/MODEL.md#model-d006) How many parents a requirement may refine; [MODEL-D007](areas/MODEL.md#model-d007) Which parent links carry a reason; [EV-004](needs.md#ev-004) Research: one parent or several
- **Quotes** [EV-004](needs.md#ev-004) Research: one parent or several: "Record why each multi-parent link exists; report all children with several parents for review (ArgonDigital)."

### <a id="ev-005"></a>EV-005 Research: measuring time, focus and churn

[research-02-time.md](../reports/research-02-time.md)

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Grade:** medium, review 2027-01-25
- **Content reviewed at:** `993d5d36d847`

**Summary.**

How developer time, focus and churn can be measured, and what this project's own records show, gathered on 2026-11-25 for F46.

**Overview.**

It covers tools that measure time (WakaTime, ActivityWatch, RescueTime, Toggl, git-hours), forecasts from statistics, a worked example over three days of this project's transcripts and commits, ways to attribute time to items, and eight design options, unranked. Items marked unverified come from search summaries.

NEED-031 and the decisions on activity draw on it (AUTO-D001, AUTO-D002, AUTO-D021), though no item links to it.

- **Refers to:** [EV-005](needs.md#ev-005) Research: measuring time, focus and churn; [NEED-031](needs.md#need-031) Time is measured, not estimated; [AUTO-D001](areas/AUTO.md#auto-d001) How spottor learns when the human is active; [AUTO-D002](areas/AUTO.md#auto-d002) What ends a period the human forgot to end; [AUTO-D021](areas/AUTO.md#auto-d021) Whether spottor reports the later cost of each mode
- **Quotes** [EV-005](needs.md#ev-005) Research: measuring time, focus and churn: "Depending on the rule, the same days come out between about 1 and 11 hours."

### <a id="ev-006"></a>EV-006 The suggested spec of 2026-11-25, with its rulings

[suggested-spec-2026-11-25.md](../reports/suggested-spec-2026-11-25.md)

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-26 context at before:autonomous+delegated by claude (claude-opus-5-5) for nikessel
- **Grade:** medium, review 2027-01-25
- **Content reviewed at:** `5be20d3a3ae0`

**Summary.**

The drafts of the suggested spec and session 8's first batch, as they stood when the agent wrote them as items on the night of 2026-11-25, each ruling marked.

**Overview.**

It joins the files of `docs/drafts/suggested/`, 99 suggestions each with a triage, a risk, the agent's confidence and a lock-in, with session 8's questions. Each suggestion says whether nikessel or the agent ruled it. About ninety decisions in every area rest on it, so it is where a reader checks what was ruled and by whom.

- **Refers to:** [EV-006](needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings
- **Quotes** [EV-006](needs.md#ev-006) The suggested spec of 2026-11-25, with its rulings: "This report is the evidence the decisions written from them cite."

### <a id="ev-007"></a>EV-007 Research: the shape of a need's statement

[research-03-need-shape.md](../reports/research-03-need-shape.md)

- **Status:** proposed since 2026-12-02
- **Last seen by a human:** never
- **Last write:** 2026-12-02 context at autonomous by claude (claude-opus-5-5) for nikessel
- **Grade:** high, review 2027-01-25
- **Content reviewed at:** `8dcebfa1e156`

**Summary.**

What requirement standards and product practice say about the sentence of a need, gathered when nikessel asked for research on it.

**Overview.**

It draws on INCOSE's guide to writing requirements and its need pattern, SEBoK, the older stakeholder form of Hull, Jackson and Dick, job stories and Ulwick's outcome statements, and writes two needs of this spec in the pattern. The decision on the shape of a need rests on it (LANG-D011).

- **Refers to:** [LANG-D011](areas/LANG.md#lang-d011) The shape of a need's statement
