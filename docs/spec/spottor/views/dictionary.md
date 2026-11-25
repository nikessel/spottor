# spottor: dictionary

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

## Spec terms

| term | kind | definition | status |
|---|---|---|---|
| <a id="term-activity-log"></a>`activity log` | noun (plural activity logs) | The file in a spec that holds each period in which a human was active, and each check-in. | approved |
| <a id="term-amend"></a>`amend` | verb (amends, amended, amended, amending) | To reword an item or add to it, with no change to what it is for and no new id. | approved |
| <a id="term-anchor"></a>`anchor` | verb (anchors, anchored, anchored, anchoring) | To point a requirement at the place in the code that implements it or enforces it. | approved |
| <a id="term-author"></a>`author` | noun (plural authors) | The person who writes the items of a spec and edits them later. | approved |
| <a id="term-backstop"></a>`backstop` | noun (plural backstops) | An event that fires by itself at a date, such as a date set for a choice or a review on a schedule, and so ends a chain of events. | approved |
| <a id="term-base-commit"></a>`base commit` | noun (plural base commits) | The commit that a check compares the spec against, so that it reports only what is new. | approved |
| <a id="term-blob"></a>`blob` | noun (plural blobs) | The object in which git holds the content of one file, named by its hash. | approved |
| <a id="term-builder"></a>`builder` | noun (plural builders) | Whoever writes the code that a spec asks for, a person or an agent. | approved |
| <a id="term-canonical-form"></a>`canonical form` | noun (plural canonical forms) | The one layout of a spec file that the tool writes: fields in the order of their type, two spaces for each level and a line break at the end. | approved |
| <a id="term-ceiling"></a>`ceiling` | noun (plural ceilings) | The highest rung that the setup allows for a write. | approved |
| <a id="term-check-in"></a>`check-in` | noun (plural check-ins) | A session in which the human says from memory what was built and why, and the agent gives the facts but not the answers. | approved |
| <a id="term-citation"></a>`citation` | noun (plural citations) | A link from one item to another by its id, holding the revision of the cited item at its last review. | approved |
| <a id="term-cite"></a>`cite` | verb (cites, cited, cited, citing) | To point to another item through its id. | approved |
| <a id="term-claim"></a>`claim` | noun (plural claims) | An assumption or a non-goal: a statement about the world that can stop being true. | approved |
| <a id="term-code"></a>`code` | noun | Any file in the repository outside the directories of the specs. | approved |
| <a id="term-concurrent-run"></a>`concurrent run` | noun (plural concurrent runs) | A run while another run of the tool or of git uses the same files. | approved |
| <a id="term-confidence"></a>`confidence` | noun | The IPCC measure of how strong the evidence for a statement is, and how much its sources agree on it: very low, low, medium, high or very high. | approved |
| <a id="term-construction"></a>`construction` | noun (plural constructions) | The enforcer class in which the shape of the code, such as a type, leaves no way to write the wrong state. | approved |
| <a id="term-content"></a>`content` | noun | What an anchor selects: a directory, a file, a range of lines, or a named part of a file. The files that hold it are content files. | approved |
| <a id="term-content-file"></a>`content file` | noun (plural content files) | A file of a repository other than a spec file: a file whose content an item governs, or one that no item governs yet. | approved |
| <a id="term-converter"></a>`converter` | noun (plural converters) | The program outside the product that moves this spec once from the format of toulmin to the format of spottor. | approved |
| <a id="term-criticality"></a>`criticality` | noun | What a failure of the product costs, as a spec says once. | approved |
| <a id="term-current-spec"></a>`current spec` | noun (plural current specs) | The spec that a file in the git directory names, to which the active time of a human counts. | approved |
| <a id="term-custom-parser"></a>`custom parser` | noun (plural custom parsers) | A parser that a user gives as a program, which the tool runs and speaks to in lines of JSON. | approved |
| <a id="term-cut-run"></a>`cut run` | noun (plural cut runs) | A run that stops before its writes finish. | approved |
| <a id="term-defer"></a>`defer` | verb (defers, deferred, deferred, deferring) | To leave an item for later, until a date or an event brings it back. | approved |
| <a id="term-deferral"></a>`deferral` | noun (plural deferrals) | A choice to leave an item for later, held with the date or the event that brings it back. | approved |
| <a id="term-diagnostic"></a>`diagnostic` | noun (plural diagnostics) | One finding of a check, with a code, a level, a message and the item or file it is about. | approved |
| <a id="term-dictionary"></a>`dictionary` | noun (plural dictionaries) | The list of the terms of a spec, where each term has one definition only. | approved |
| <a id="term-drift"></a>`drift` | noun | What has changed in anchored code, or in its requirement, since the last review. | approved |
| <a id="term-due"></a>`due` | adjective | Of an item: brought back for review, because a citation changed, a grade fell, or a review point or an event came. | approved |
| <a id="term-enforcer"></a>`enforcer` | noun (plural enforcers) | A thing that keeps a requirement true, such as a test or a type, in one of four classes. | approved |
| <a id="term-event"></a>`event` | noun (plural events) | Something that happens to the spec, such as a report being written, a grade that comes to a level or a date that passes, that a deferred item can wait on. | approved |
| <a id="term-git"></a>`git` | proper noun | The version control program that holds the history of a repository, whose objects and index the tool reads. | approved |
| <a id="term-govern"></a>`govern` | verb (governs, governed, governed, governing) | An item governs content when it says what the content does or holds, so that a change to either one is reported against the other. | approved |
| <a id="term-grade"></a>`grade` | noun (plural grades) | How sure the spec is of a statement about the world: an IPCC confidence and, at high confidence or above, an optional IPCC likelihood. | approved |
| <a id="term-grounds"></a>`grounds` | noun | The reports, assumptions and decisions that an item rests on. | approved |
| <a id="term-guard"></a>`guard` | noun (plural guards) | A sentence of a non-goal that names something a builder would likely add unasked, which the non-goal blocks. | approved |
| <a id="term-id"></a>`id` | noun (plural ids) | The short name that one item alone has in a spec, which other items use to cite it. | approved |
| <a id="term-kind"></a>`kind` | noun (plural kinds) | The type of an item, for example a decision, an assumption or a requirement. | approved |
| <a id="term-lifecycle"></a>`lifecycle` | noun (plural lifecycles) | The states that an item goes through, from proposed to retired, shared by every kind of item. | approved |
| <a id="term-lint-level"></a>`lint level` | noun (plural lint levels) | How a diagnostic counts in a run: allow, warning or deny. | approved |
| <a id="term-live"></a>`live` | adjective | Of an item: not retired. | approved |
| <a id="term-lone-run"></a>`lone run` | noun (plural lone runs) | A run while no other run of the tool or of git uses its files. | approved |
| <a id="term-main-branch"></a>`main branch` | noun (plural main branches) | The branch whose ids are final, by default the default branch of the repository. | approved |
| <a id="term-malformed-file"></a>`malformed file` | noun (plural malformed files) | A file that the tool reads and that is not in the form it expects. | approved |
| <a id="term-manifest"></a>`manifest` | noun (plural manifests) | The file at the root of a Rust package that names the package and what it depends on. | approved |
| <a id="term-measure"></a>`measure` | verb (measures, measured, measured, measuring) | To get a number from a record, by a method that anyone can run again. | approved |
| <a id="term-mode"></a>`mode` | noun (plural modes) | How an item, a write or the code of a requirement was written: the rung of the agent and the order in which the human and the agent answered. | approved |
| <a id="term-named-event"></a>`named event` | noun (plural named events) | An event that an author declares and fires by hand, with how the author knows of it and a backstop. | approved |
| <a id="term-one-way"></a>`one-way` | adjective | Of an item: fixed for good as soon as written data relies on it. | approved |
| <a id="term-parent"></a>`parent` | noun (plural parents) | A need or a requirement above another requirement, which says more about how to meet it. | approved |
| <a id="term-parser"></a>`parser` | noun (plural parsers) | What reads one type of content file for the tool: bytes, the built-in Rust parser or a custom parser. | approved |
| <a id="term-period"></a>`period` | noun (plural periods) | A time in which a human was active, from a toggle on to a toggle off or a timeout. | approved |
| <a id="term-petgraph"></a>`petgraph` | noun | The Rust crate for graphs that the code uses to hold items and their links. | approved |
| <a id="term-rest"></a>`rest` | verb (rests, rested, rested, resting) | To take a cited item as the grounds for a claim. | approved |
| <a id="term-review"></a>`review` | noun (plural reviews) | A record that someone read an item, or its anchored code, again and found that it still holds. | approved |
| <a id="term-revision"></a>`revision` | noun (plural revisions) | A hash over the parts of an item that hold its meaning, so that it changes whenever they do. | approved |
| <a id="term-rung"></a>`rung` | noun (plural rungs) | One step of the ladder of modes, from facts only to autonomous, that says how much the agent decided. | approved |
| <a id="term-setup"></a>`setup` | noun (plural setups) | The default mode and the ceilings that a spec sets for itself, its areas and its kinds of item. | approved |
| <a id="term-snooze"></a>`snooze` | verb (snoozes, snoozed, snoozed, snoozing) | To defer a review that is due, which the tool records as a deferral. | approved |
| <a id="term-spec"></a>`spec` | noun (plural specs) | A directory that holds the needs and the requirements of one product, with their grounds. | approved |
| <a id="term-spec-file"></a>`spec file` | noun (plural spec files) | A file that holds part of a spec, such as its items, its dictionary or its configuration. | approved |
| <a id="term-spottor"></a>`spottor` | proper noun | The program that this spec is about, written to take the place of toulmin. | approved |
| <a id="term-statement"></a>`statement` | noun (plural statements) | The single main sentence of an item: the demand, the act or the claim it makes. | approved |
| <a id="term-status"></a>`status` | noun (plural statuses) | The state of an item in its lifecycle. | approved |
| <a id="term-term"></a>`term` | noun (plural terms) | A word, or a group of words, whose single meaning a dictionary fixes. | approved |
| <a id="term-test"></a>`test` | noun (plural tests) | The enforcer class that runs the code and checks its output against the requirement. | approved |
| <a id="term-timeout"></a>`timeout` | noun (plural timeouts) | The time after which a period that nobody toggled off ends by itself. | approved |
| <a id="term-tool"></a>`tool` | noun (plural tools) | spottor, the program that this spec is about. Statements name it as the tool only while toulmin checks this spec; once spottor checks it, each statement names spottor. | approved |
| <a id="term-toulmin"></a>`toulmin` | proper noun | The program that came before spottor, and that checks this spec until spottor can. | approved |
| <a id="term-view"></a>`view` | noun (plural views) | A markdown file that the tool writes from a spec for a person to read. | approved |
| <a id="term-vocabulary"></a>`vocabulary` | noun (plural vocabularies) | The common words, outside any dictionary, that all specs use. | approved |
| <a id="term-well-formed-file"></a>`well-formed file` | noun (plural well-formed files) | A file in the form that the tool expects. | approved |
| <a id="term-whole-run"></a>`whole run` | noun (plural whole runs) | A run whose writes all finish. | approved |
| <a id="term-write-lock"></a>`write lock` | noun (plural write locks) | The file in the git directory that a run holds while it writes, so that a second writer is refused. | approved |
