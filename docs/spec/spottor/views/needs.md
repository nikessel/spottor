# spottor: needs, groups, non-goals and dimensions

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

## User groups

### <a id="group-001"></a>GROUP-001 The author

> The author of a spec, who designs software with spottor.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 created at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Needs:** [NEED-001](needs.md#need-001) A developer can explain the product and defend it; [NEED-002](needs.md#need-002) The human decides how far the agent goes; [NEED-003](needs.md#need-003) Later, one can tell what the agent wrote; [NEED-004](needs.md#need-004) Care matches what is at stake; [NEED-005](needs.md#need-005) The human keeps knowing what was built; [NEED-006](needs.md#need-006) Decisions come before the content that carries them out; [NEED-007](needs.md#need-007) A reader can tell built from planned; [NEED-008](needs.md#need-008) A reader knows how far to trust each item; [NEED-009](needs.md#need-009) A commitment is never on unstated weak grounds; [NEED-010](needs.md#need-010) A claim that no content can show false comes back for review; [NEED-011](needs.md#need-011) A builder adds nothing unwanted; [NEED-012](needs.md#need-012) The spec and the content it governs stay in step; [NEED-013](needs.md#need-013) Nothing goes unspecified unnoticed; [NEED-014](needs.md#need-014) Whoever changes content finds the spec about it; [NEED-015](needs.md#need-015) Any content can be specified, not only code; [NEED-016](needs.md#need-016) Items are written right the first time; [NEED-017](needs.md#need-017) Each statement reads one way; [NEED-018](needs.md#need-018) A citation stays correct; [NEED-019](needs.md#need-019) The spec holds what matters now, without losing what came before; [NEED-020](needs.md#need-020) A check never passes on a misread file; [NEED-021](needs.md#need-021) A spec is usable without the tool; [NEED-022](needs.md#need-022) It fits any repository's layout; [NEED-023](needs.md#need-023) An upgrade never silently breaks a spec; [NEED-024](needs.md#need-024) A newer spec is read when nothing breaks; [NEED-025](needs.md#need-025) It is fast enough to run on every edit; [NEED-026](needs.md#need-026) It stays fast on a very large repository; [NEED-027](needs.md#need-027) It does not flood its caller; [NEED-028](needs.md#need-028) Existing content can be specified; [NEED-029](needs.md#need-029) A person reads the whole spec; [NEED-030](needs.md#need-030) A run cut short never breaks a spec; [NEED-031](needs.md#need-031) Time is measured, not estimated; [NEED-032](needs.md#need-032) The documented defaults are the tool's defaults

### <a id="group-002"></a>GROUP-002 Open source users

> Anyone who uses spottor as an open source tool.

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 created at autonomous by claude (claude-opus-5-5) for nikessel, delegated

## Needs

### <a id="need-001"></a>NEED-001 A developer can explain the product and defend it

> spottor SHALL let a developer explain, from the spec, what the product does, why, and why each decision went the way it did.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [GUIDE-R006](areas/GUIDE.md#guide-r006) A guide on context; [MODEL-R002](areas/MODEL.md#model-r002) A reason on each later parent; [MODEL-R014](areas/MODEL.md#model-r014) A decision names what it rejected (retired); [MODEL-R017](areas/MODEL.md#model-r017) Each item holds a context; [MODEL-R019](areas/MODEL.md#model-r019) The choice apart from the options; [MODEL-R020](areas/MODEL.md#model-r020) A missing part of a context; [MODEL-R021](areas/MODEL.md#model-r021) The length of a level; [MODEL-R022](areas/MODEL.md#model-r022) What a level counts; [MODEL-R025](areas/MODEL.md#model-r025) Context on command; [MODEL-R026](areas/MODEL.md#model-r026) Options on command; [MODEL-R027](areas/MODEL.md#model-r027) Every option chosen or rejected; [REVIEW-R011](areas/REVIEW.md#review-r011) A reason in each deferral; [VIEW-R010](areas/VIEW.md#view-r010) The choice after the options; [VIEW-R011](areas/VIEW.md#view-r011) A decision shown blind

**Overview.**

For developers of complex systems who use AI well but have started to lose oversight: they understand less of what is built and why, and take the recommended option without thinking it through.

### <a id="need-002"></a>NEED-002 The human decides how far the agent goes

> spottor SHALL let the human set how much of the spec and the code the agent decides.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [AUTO-R004](areas/AUTO.md#auto-r004) The default mode; [AUTO-R005](areas/AUTO.md#auto-r005) The ceiling refuses; [AUTO-R007](areas/AUTO.md#auto-r007) The setup comes first; [AUTO-R008](areas/AUTO.md#auto-r008) A lowered ceiling; [AUTO-R022](areas/AUTO.md#auto-r022) The code mode under every ceiling; [AUTO-R024](areas/AUTO.md#auto-r024) The default mode of context; [AUTO-R025](areas/AUTO.md#auto-r025) The ceiling of context

### <a id="need-003"></a>NEED-003 Later, one can tell what the agent wrote

> spottor SHALL let an author see how much of each item the agent wrote, to judge and compare the parts later.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [AUTO-R001](areas/AUTO.md#auto-r001) The mode of each write; [AUTO-R002](areas/AUTO.md#auto-r002) The author of each write; [AUTO-R003](areas/AUTO.md#auto-r003) The human an agent wrote for; [AUTO-R009](areas/AUTO.md#auto-r009) The least sure choices first; [AUTO-R010](areas/AUTO.md#auto-r010) What each mode later cost; [AUTO-R011](areas/AUTO.md#auto-r011) The code mode (retired); [AUTO-R020](areas/AUTO.md#auto-r020) The mode of each piece of code; [AUTO-R021](areas/AUTO.md#auto-r021) Linking keeps the code mode; [AUTO-R023](areas/AUTO.md#auto-r023) Code in the totals of modes; [AUTO-R026](areas/AUTO.md#auto-r026) A write of context is its own act

### <a id="need-004"></a>NEED-004 Care matches what is at stake

> spottor SHALL let an author put more care where an error costs more.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [AUTO-R006](areas/AUTO.md#auto-r006) The strictest ceiling

### <a id="need-005"></a>NEED-005 The human keeps knowing what was built

> spottor SHALL help the human keep knowing what was built and why, as the work goes on.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24
- **Last write:** 2026-11-24 created at options:human_first by nikessel
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [AUTO-R018](areas/AUTO.md#auto-r018) Check-ins are recorded; [AUTO-R019](areas/AUTO.md#auto-r019) A reminder to check in; [GUIDE-R003](areas/GUIDE.md#guide-r003) The method guide; [GUIDE-R005](areas/GUIDE.md#guide-r005) The way to disagree; [REVIEW-R018](areas/REVIEW.md#review-r018) A review joins the context; [REVIEW-R019](areas/REVIEW.md#review-r019) A review only for the person acted for; [REVIEW-R020](areas/REVIEW.md#review-r020) When a human last saw it; [REVIEW-R021](areas/REVIEW.md#review-r021) Changed since a human saw it

### <a id="need-006"></a>NEED-006 Decisions come before the content that carries them out

> spottor SHALL let an author decide and specify before anything is built.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [MODEL-R015](areas/MODEL.md#model-r015) A one-way requirement rests on a decision

### <a id="need-007"></a>NEED-007 A reader can tell built from planned

> spottor SHALL let a reader tell which requirements something meets and which nothing meets yet.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24
- **Last write:** 2026-11-24 created at options:human_first by nikessel
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [ANCHOR-R013](areas/ANCHOR.md#anchor-r013) Built against planned; [ANCHOR-R014](areas/ANCHOR.md#anchor-r014) A weaker enforcer says why; [ANCHOR-R015](areas/ANCHOR.md#anchor-r015) An active requirement is built or deferred; [PARSE-R007](areas/PARSE.md#parse-r007) What counts as a test; [PARSE-R008](areas/PARSE.md#parse-r008) A lint enforcer is denied; [VIEW-R007](areas/VIEW.md#view-r007) A trace table

### <a id="need-008"></a>NEED-008 A reader knows how far to trust each item

> spottor SHALL let a reader see what each item rests on.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [MODEL-R001](areas/MODEL.md#model-r001) No likelihood below high confidence; [MODEL-R006](areas/MODEL.md#model-r006) A grade on each link from a need to a group; [MODEL-R013](areas/MODEL.md#model-r013) Each need serves a group; [REVIEW-R002](areas/REVIEW.md#review-r002) A fallen grade is due

### <a id="need-009"></a>NEED-009 A commitment is never on unstated weak grounds

> spottor SHALL let an author take a decision only on a solid basis, or with the risk accepted on the record.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [REVIEW-R006](areas/REVIEW.md#review-r006) Weak grounds wait or say why

### <a id="need-010"></a>NEED-010 A claim that no content can show false comes back for review

> spottor SHALL bring back for review each claim that no content is able to show false, at a point that an author sets.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [REVIEW-R003](areas/REVIEW.md#review-r003) Every grade comes back; [REVIEW-R005](areas/REVIEW.md#review-r005) Every chain ends in a backstop; [REVIEW-R007](areas/REVIEW.md#review-r007) A deferral comes back; [REVIEW-R009](areas/REVIEW.md#review-r009) A fired event brings its waits back; [REVIEW-R010](areas/REVIEW.md#review-r010) A backstop fires at its date; [REVIEW-R012](areas/REVIEW.md#review-r012) Due items in the tally; [REVIEW-R015](areas/REVIEW.md#review-r015) A default review point; [REVIEW-R017](areas/REVIEW.md#review-r017) A snooze is recorded

**Overview.**

This need and the need that keeps the spec and its content in step both find drift: that one through content, this one through events and time. Content is checked wherever it can be, since it gives feedback at once.

The point is an event in the spec where one can settle the claim, such as a spike that concludes or a need that comes into force. Only where no event can, it is a time.

Time is for what neither content nor an event can show: an assumption about agents, a library or how users work, or a decision not taken yet. The repository is part of the world too; what matters is only whether content can show the claim false.

A review date has a cost: a claim that turns false a week after its review stays unseen until the next one. So an author sets each time by how likely the claim is to change and what it costs if it does.

Content outside the repository, such as a web page, could be hashed too, but that needs the network, which is a non-goal. If that ever changes, such content is checked as content.

### <a id="need-011"></a>NEED-011 A builder adds nothing unwanted

> spottor SHALL let an author stop a builder from adding what it is likely to add unasked.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [MODEL-R016](areas/MODEL.md#model-r016) A non-goal names its guards

### <a id="need-012"></a>NEED-012 The spec and the content it governs stay in step

> spottor SHALL report where an item and the content it governs went apart, and report nothing where the governed content did not change.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24
- **Last write:** 2026-11-24 created at options:human_first by nikessel
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [ANCHOR-R003](areas/ANCHOR.md#anchor-r003) Drift is reported; [ANCHOR-R004](areas/ANCHOR.md#anchor-r004) No change, no drift; [ANCHOR-R006](areas/ANCHOR.md#anchor-r006) A moved range is found; [ANCHOR-R007](areas/ANCHOR.md#anchor-r007) Fix records the new place; [ANCHOR-R012](areas/ANCHOR.md#anchor-r012) The diff of a drift; [ANCHOR-R016](areas/ANCHOR.md#anchor-r016) Code with no record; [ANCHOR-R017](areas/ANCHOR.md#anchor-r017) A record no requirement names; [PARSE-R004](areas/PARSE.md#parse-r004) A formatter run is never drift; [PARSE-R005](areas/PARSE.md#parse-r005) Comments never drift; [REVIEW-R022](areas/REVIEW.md#review-r022) A due context; [REVIEW-R023](areas/REVIEW.md#review-r023) What a context explains

**Overview.**

Both halves are one aim: reports match what actually changed. A report that fires when nothing changed gets acknowledged unread, and then a real change slips through.

Two needs, merged on 2026-11-24.

This need finds drift through content. The need that brings claims back for review finds it through events in the spec and through time, for what no content can show.

### <a id="need-013"></a>NEED-013 Nothing goes unspecified unnoticed

> spottor SHALL show an author the content that no item governs.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [ANCHOR-R008](areas/ANCHOR.md#anchor-r008) Ungoverned files are warnings

### <a id="need-014"></a>NEED-014 Whoever changes content finds the spec about it

> spottor SHALL lead a person or an agent from a content file to the items that govern it.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24
- **Last write:** 2026-11-24 created at options:human_first by nikessel
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [ANCHOR-R009](areas/ANCHOR.md#anchor-r009) No spec id in content; [ANCHOR-R010](areas/ANCHOR.md#anchor-r010) From a file to its items; [ANCHOR-R011](areas/ANCHOR.md#anchor-r011) From a file to its neighbours

### <a id="need-015"></a>NEED-015 Any content can be specified, not only code

> spottor SHALL let an author govern any content, whether code, a document or any other file.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [ANCHOR-R001](areas/ANCHOR.md#anchor-r001) What an anchor selects; [ANCHOR-R005](areas/ANCHOR.md#anchor-r005) A heading selects its section; [PARSE-R001](areas/PARSE.md#parse-r001) A parser for each extension; [PARSE-R002](areas/PARSE.md#parse-r002) Bytes by default; [PARSE-R003](areas/PARSE.md#parse-r003) A Rust symbol by its path; [PARSE-R010](areas/PARSE.md#parse-r010) A custom parser is allowed first; [PARSE-R012](areas/PARSE.md#parse-r012) The protocol of a custom parser

**Overview.**

Code comes first, but an item may govern a document too, such as a privacy policy kept in the repository.

### <a id="need-016"></a>NEED-016 Items are written right the first time

> spottor SHALL make sure the agent writes each item by the rules of the spec.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [ANCHOR-R020](areas/ANCHOR.md#anchor-r020) Amend adds a shared reason; [CLI-R001](areas/CLI.md#cli-r001) A write that adds an error; [CLI-R002](areas/CLI.md#cli-r002) A dry run; [CLI-R017](areas/CLI.md#cli-r017) A subcommand for each kind; [GUIDE-R001](areas/GUIDE.md#guide-r001) Guides need no repository; [GUIDE-R002](areas/GUIDE.md#guide-r002) A guide for each kind; [GUIDE-R004](areas/GUIDE.md#guide-r004) The rules at the end of help; [LANG-R002](areas/LANG.md#lang-r002) A limit on length; [LANG-R003](areas/LANG.md#lang-r003) The pattern of a requirement; [LANG-R011](areas/LANG.md#lang-r011) One text checked alone; [MODEL-R003](areas/MODEL.md#model-r003) No cycle of parents; [MODEL-R004](areas/MODEL.md#model-r004) No requirement before an area; [MODEL-R005](areas/MODEL.md#model-r005) Citations follow the area dependencies

### <a id="need-017"></a>NEED-017 Each statement reads one way

> spottor SHALL let a reader read each statement in one way only.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [LANG-R001](areas/LANG.md#lang-r001) Only known words; [LANG-R004](areas/LANG.md#lang-r004) A declared subject; [LANG-R005](areas/LANG.md#lang-r005) One act for each response; [LANG-R006](areas/LANG.md#lang-r006) No modal word; [LANG-R007](areas/LANG.md#lang-r007) Vague words are warnings; [LANG-R008](areas/LANG.md#lang-r008) A deprecated term names its replacement; [LANG-R010](areas/LANG.md#lang-r010) Terms of another area; [LANG-R012](areas/LANG.md#lang-r012) A built-in term defined again; [LANG-R013](areas/LANG.md#lang-r013) Normative words in prose; [VIEW-R006](areas/VIEW.md#view-r006) A view of the dictionary

### <a id="need-018"></a>NEED-018 A citation stays correct

> spottor SHALL keep each citation of an item leading to what it meant when it was made.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [ANCHOR-R019](areas/ANCHOR.md#anchor-r019) A shared reason the spec lacks; [CLI-R009](areas/CLI.md#cli-r009) Move to another area; [CLI-R010](areas/CLI.md#cli-r010) Mentions follow a new id; [CLI-R011](areas/CLI.md#cli-r011) An old id still leads to its item; [CLI-R012](areas/CLI.md#cli-r012) A collision takes the next id; [CLI-R013](areas/CLI.md#cli-r013) Amend keeps the id; [CLI-R014](areas/CLI.md#cli-r014) The main branch is found; [LANG-R009](areas/LANG.md#lang-r009) A new definition brings users back; [MODEL-R007](areas/MODEL.md#model-r007) The next id is computed; [MODEL-R008](areas/MODEL.md#model-r008) No id held twice; [MODEL-R009](areas/MODEL.md#model-r009) No broken link; [MODEL-R018](areas/MODEL.md#model-r018) A change of context keeps the revision; [MODEL-R023](areas/MODEL.md#model-r023) A reference to no item; [MODEL-R024](areas/MODEL.md#model-r024) A lost quote; [REVIEW-R001](areas/REVIEW.md#review-r001) A changed citation is due; [REVIEW-R013](areas/REVIEW.md#review-r013) A review records the revisions; [REVIEW-R014](areas/REVIEW.md#review-r014) A rephrase is marked

### <a id="need-019"></a>NEED-019 The spec holds what matters now, without losing what came before

> spottor SHALL keep the main spec to what is live, and keep what was retired.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [MODEL-R010](areas/MODEL.md#model-r010) One lifecycle; [MODEL-R011](areas/MODEL.md#model-r011) Retired items leave the main files; [MODEL-R012](areas/MODEL.md#model-r012) A cause for each retired item; [REVIEW-R004](areas/REVIEW.md#review-r004) Every deferral comes back; [REVIEW-R008](areas/REVIEW.md#review-r008) A deferred act holds back its warnings; [REVIEW-R016](areas/REVIEW.md#review-r016) A deferred area defers its items

### <a id="need-020"></a>NEED-020 A check never passes on a misread file

> spottor SHALL NOT pass a check on a spec file that it read wrong or only in part.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24
- **Last write:** 2026-11-24 created at options:human_first by nikessel
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [PARSE-R006](areas/PARSE.md#parse-r006) A file that does not parse; [STORE-R004](areas/STORE.md#store-r004) A malformed file is never loaded

### <a id="need-021"></a>NEED-021 A spec is usable without the tool

> spottor SHALL let other programs and people read a spec without spottor.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [ANCHOR-R002](areas/ANCHOR.md#anchor-r002) The blob hash of git; [CLI-R005](areas/CLI.md#cli-r005) JSON for programs; [STORE-R005](areas/STORE.md#store-r005) Canonical form is checked; [STORE-R006](areas/STORE.md#store-r006) Canonical form on request; [STORE-R011](areas/STORE.md#store-r011) A file for each item; [VIEW-R003](areas/VIEW.md#view-r003) Views in step

### <a id="need-022"></a>NEED-022 It fits any repository's layout

> spottor SHALL fit the layout of any repository, large ones included.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24
- **Last write:** 2026-11-24 created at options:human_first by nikessel
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [CLI-R015](areas/CLI.md#cli-r015) A check with no git; [CLI-R016](areas/CLI.md#cli-r016) History needs git; [CLI-R019](areas/CLI.md#cli-r019) A typed path from where spottor runs; [STORE-R008](areas/STORE.md#store-r008) The configuration cascades; [STORE-R009](areas/STORE.md#store-r009) Each spec below the run; [STORE-R010](areas/STORE.md#store-r010) The lock is in the git directory; [STORE-R015](areas/STORE.md#store-r015) The spec around the run; [STORE-R016](areas/STORE.md#store-r016) The only spec

### <a id="need-023"></a>NEED-023 An upgrade never silently breaks a spec

> spottor SHALL let an author upgrade spottor without breaking or losing a spec unnoticed.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [STORE-R007](areas/STORE.md#store-r007) A newer format is refused

**Overview.**

Applies from the first release on crates.io. Before it, the non-goal on compatibility on disk holds.

### <a id="need-024"></a>NEED-024 A newer spec is read when nothing breaks

> spottor SHALL let a binary read a spec written by a newer version when no breaking format change is between them.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-24
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [STORE-R014](areas/STORE.md#store-r014) A newer format with the same first number is read

**Overview.**

Deferred until nikessel's type schema crate, which tells compatible from breaking format changes, is open source. Until then a binary older than the version that last wrote the spec refuses it.

Written as proposed, not anticipated: toulmin 0.6.0 puts the assumption an anticipated need rests on in an area, and this spec has no areas yet.

### <a id="need-025"></a>NEED-025 It is fast enough to run on every edit

> spottor SHALL finish soon enough that an author runs it on every edit, push and hook.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [CLI-R006](areas/CLI.md#cli-r006) Exit code for a denied check; [CLI-R007](areas/CLI.md#cli-r007) Exit code for a failed run; [PARSE-R009](areas/PARSE.md#parse-r009) A custom parser runs once; [PARSE-R011](areas/PARSE.md#parse-r011) A failing parser is stopped; [STORE-R013](areas/STORE.md#store-r013) A cache by content hash; [VIEW-R008](areas/VIEW.md#view-r008) A warm check within a second

### <a id="need-026"></a>NEED-026 It stays fast on a very large repository

> spottor SHALL finish soon enough for every edit, push and hook on a repository with very many files.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-24
- **Last write:** 2026-11-24 created at options:human_first by nikessel
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [VIEW-R009](areas/VIEW.md#view-r009) One second on a repository of ten thousand files

**Overview.**

Deferred: likely wanted later. A lean binary with git-style caching comes first: git is fast without a daemon because it skips work, and adds an optional file-system monitor only for very large repositories. A resident process that watches the files, as that monitor does, is one way to meet this need.

Written as proposed, not anticipated: toulmin 0.6.0 puts the assumption an anticipated need rests on in an area, and this spec has no areas yet.

### <a id="need-027"></a>NEED-027 It does not flood its caller

> spottor SHALL give its caller no more output than the caller is able to use.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24
- **Last write:** 2026-11-24 created at options:human_first by nikessel
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [CLI-R003](areas/CLI.md#cli-r003) Levels from the configuration; [CLI-R004](areas/CLI.md#cli-r004) Long output goes to a file; [CLI-R008](areas/CLI.md#cli-r008) Only new errors against a base commit; [VIEW-R012](areas/VIEW.md#view-r012) Shown to a level

### <a id="need-028"></a>NEED-028 Existing content can be specified

> spottor SHALL let an author write a spec for content that already exists.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [CLI-R018](areas/CLI.md#cli-r018) Existing content can be anchored

### <a id="need-029"></a>NEED-029 A person reads the whole spec

> spottor SHALL let a person read a spec end to end as documents.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [ANCHOR-R018](areas/ANCHOR.md#anchor-r018) A shared reason is shown; [VIEW-R001](areas/VIEW.md#view-r001) A view of each area; [VIEW-R002](areas/VIEW.md#view-r002) An index of each spec; [VIEW-R004](areas/VIEW.md#view-r004) An id with its title; [VIEW-R005](areas/VIEW.md#view-r005) The same views each time; [VIEW-R013](areas/VIEW.md#view-r013) Every level in the views

### <a id="need-030"></a>NEED-030 A run cut short never breaks a spec

> spottor SHALL NOT leave a spec file broken or in part when a run stops before it finishes.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24
- **Last write:** 2026-11-24 created at options:human_first by nikessel
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [STORE-R001](areas/STORE.md#store-r001) Atomic writes; [STORE-R002](areas/STORE.md#store-r002) One writer at a time; [STORE-R003](areas/STORE.md#store-r003) A stale lock is reported; [STORE-R012](areas/STORE.md#store-r012) A broken index is built again

**Overview.**

nikessel, 2026-11-24: the tool must survive a crash or a power loss in the middle of a write. The bar is what git does; the dimension on runs cut short (DIM-001) says how, and where it does less.

### <a id="need-031"></a>NEED-031 Time is measured, not estimated

> spottor SHALL let an author measure how long the work on a spec takes.

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [AUTO-R012](areas/AUTO.md#auto-r012) A toggle starts a period; [AUTO-R013](areas/AUTO.md#auto-r013) A timeout ends a period; [AUTO-R014](areas/AUTO.md#auto-r014) Overlapping periods; [AUTO-R015](areas/AUTO.md#auto-r015) Writes need the human; [AUTO-R016](areas/AUTO.md#auto-r016) The current spec; [AUTO-R017](areas/AUTO.md#auto-r017) Active time

**Overview.**

Ruled by nikessel on 2026-11-25 (F46): an estimate is judged from the record, by neither the human nor the agent.

It rests on the report EV-005 (research-02-time.md).

### <a id="need-032"></a>NEED-032 The documented defaults are the tool's defaults

> spottor SHALL let a user read, in one file, the default it uses for every option.

- **Status:** proposed since 2026-11-26
- **Last seen by a human:** 2026-11-26
- **Last write:** 2026-11-26 created at options:human_first by claude (claude-opus-5-5) for nikessel
- **Serves:** [GROUP-001](needs.md#group-001) The author (high, review 2027-01-25)
- **Refined by:** [STORE-R017](areas/STORE.md#store-r017) An example configuration

**Overview.**

nikessel, 2026-11-26: an example configuration lists every option at its default, and a test keeps it equal to the code, so the documented defaults never drift from the ones the tool uses. Agreed in docs/drafts/context-writing.md on the branch spec/foundation, rounds 1 to 3 (nikessel, 2026-11-26).

## Non-goals

### <a id="wont-001"></a>WONT-001 No compatibility on disk before the first release

> The spec has no need for spottor to read spec files that an earlier build wrote, before spottor is first published.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated

**Overview.**

Before the first release, only this repository holds spec files, and they can be written again by each new build.

### <a id="wont-002"></a>WONT-002 No network access

> The spec has no need for spottor to reach the network, for links, updates or anything else.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24
- **Last write:** 2026-11-25 reviewed at autonomous by claude (claude-opus-5-5) for nikessel, delegated

**Overview.**

A result from the network can fail or vary for reasons outside the repository, so a check that rests on it can not be trusted.

## Dimensions

### <a id="dim-001"></a>DIM-001 Runs cut short

> A run stops before its writes finish, because the process crashes, the host loses power or the disk is full.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24
- **Last write:** 2026-11-24 created at options:human_first by nikessel
- **Kind:** fault
- **Degrees, mildest first:** whole run; cut run

**Overview.**

As git does: each file is written beside the old one, synced to disk, and renamed over it, so a reader finds the old file or the new one and never part of one. A full disk fails the write before the rename: the old file stays and the error is reported.

spottor's own index in the git directory can be rebuilt from the content at any time, so an index left broken is dropped and built again.

Corner cut: a command that writes several files is not atomic as a whole. A cut run can leave some files new and others old. Check reports what no longer fits, and since spec files are under git, git shows and undoes the rest. Atomic commands would need a journal, which a tool whose runs are cheap to repeat does not warrant.

The bar for each dimension is what git does, unless that is far out of scope. spottor is not a database and runs no service: a failed run is seen by the agent or the human, who runs it again. Where spottor does less than git, the rationale says so and why.

### <a id="dim-002"></a>DIM-002 Concurrent runs

> Another run of the tool, or of git, writes or reads the same files at the same time.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24
- **Last write:** 2026-11-24 created at options:human_first by nikessel
- **Kind:** load
- **Degrees, mildest first:** lone run; concurrent run

**Overview.**

As git does: a run that writes takes a lock file first, and when another run holds it, refuses at once and names the lock, without waiting. A lock left by a crashed run is reported with how to remove it, as git reports its index lock. A run that only reads takes no lock.

Corner cut: a run that only reads while another writes several files can see some new and some old, and its report can be wrong once. Running it again gives the right report; locking reads would slow every check to guard a rare case.

The bar for each dimension is what git does, unless that is far out of scope. spottor is not a database and runs no service: a failed run is seen by the agent or the human, who runs it again. Where spottor does less than git, the rationale says so and why.

### <a id="dim-003"></a>DIM-003 Malformed files

> A file that the tool reads is not in the form it expects, such as a spec file broken by a merge.

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24
- **Last write:** 2026-11-24 created at options:human_first by nikessel
- **Kind:** fault
- **Degrees, mildest first:** well-formed file; malformed file

**Overview.**

As git does when it meets a corrupt object, the tool stops and names the file. A malformed spec file, such as one with merge conflict markers, is reported and never loaded in part. A content file that does not parse is reported where an anchor names a part of it; an anchor on a whole file or a directory needs no parse.

The bar for each dimension is what git does, unless that is far out of scope. spottor is not a database and runs no service: a failed run is seen by the agent or the human, who runs it again. Where spottor does less than git, the rationale says so and why.

## Reports

### <a id="ev-001"></a>EV-001 Briefing 1: needs, users, non-goals, systems

[briefing-01-needs.md](../reports/briefing-01-needs.md)

- **Status:** active since 2026-11-23
- **Last seen by a human:** 2026-11-23
- **Last write:** 2026-11-23 created at options:human_first by nikessel
- **Grade:** high, review 2027-01-25
- **Content reviewed at:** `3657294cb18d`

### <a id="ev-002"></a>EV-002 Briefing 1b: the subject of a requirement

[briefing-01b-subjects.md](../reports/briefing-01b-subjects.md)

- **Status:** active since 2026-11-23
- **Last seen by a human:** 2026-11-23
- **Last write:** 2026-11-23 created at options:human_first by nikessel
- **Grade:** high, review 2027-01-25
- **Content reviewed at:** `9dc24d300e56`

### <a id="ev-003"></a>EV-003 Briefing 2: the item model

[briefing-02-item-model.md](../reports/briefing-02-item-model.md)

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24
- **Last write:** 2026-11-24 created at options:human_first by nikessel
- **Grade:** high, review 2027-01-25
- **Content reviewed at:** `f5a79e005099`

### <a id="ev-004"></a>EV-004 Research: one parent or several

[research-02-parents.md](../reports/research-02-parents.md)

- **Status:** active since 2026-11-24
- **Last seen by a human:** 2026-11-24
- **Last write:** 2026-11-24 created at options:human_first by nikessel
- **Grade:** medium, review 2027-01-25
- **Content reviewed at:** `49c17a0c189d`

### <a id="ev-005"></a>EV-005 Research: measuring time, focus and churn

[research-02-time.md](../reports/research-02-time.md)

- **Status:** active since 2026-11-25
- **Last seen by a human:** 2026-11-25
- **Last write:** 2026-11-25 created at options:human_first by nikessel
- **Grade:** medium, review 2027-01-25
- **Content reviewed at:** `993d5d36d847`

### <a id="ev-006"></a>EV-006 The suggested spec of 2026-11-25, with its rulings

[suggested-spec-2026-11-25.md](../reports/suggested-spec-2026-11-25.md)

- **Status:** active since 2026-11-25
- **Last seen by a human:** never
- **Last write:** 2026-11-25 created at autonomous by claude (claude-opus-5-5) for nikessel, delegated
- **Grade:** medium, review 2027-01-25
- **Content reviewed at:** `5be20d3a3ae0`
