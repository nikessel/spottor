# spottor: decisions

<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->

## [ANCHOR](areas/ANCHOR.md) Governed content

| decision | ruling | chosen | status | taken on behalf |
|---|---|---|---|---|
| [ANCHOR-D001](areas/ANCHOR.md#anchor-d001) What an anchor selects (retired) | An anchor selects a directory, a file, some lines or a named part of a file, and the anchors of an item form a tree. | `four` | retired |  |
| [ANCHOR-D002](areas/ANCHOR.md#anchor-d002) How anchored content is hashed (retired) | Content is hashed with the blob and tree hashes of git, and the reviewed hash is held in the spec file. | `git` | retired |  |
| [ANCHOR-D003](areas/ANCHOR.md#anchor-d003) What happens when an anchored range no longer matches | When a range does not match, its block is searched for in the file, and a block found once is reported as moved. | `search` | active |  |
| [ANCHOR-D004](areas/ANCHOR.md#anchor-d004) What a heading anchor selects | A heading anchor selects the heading and the text up to the next heading of the same or a higher level. | `section` | active | nikessel (medium) |
| [ANCHOR-D005](areas/ANCHOR.md#anchor-d005) How a requirement records what implements and enforces it | A requirement anchors what implements it and, apart from that, what enforces it, in classes from construction to inspection. | `classes` | active | nikessel (high/likely) |
| [ANCHOR-D006](areas/ANCHOR.md#anchor-d006) How a spec says which content must be governed | The configuration names the directories a spec governs, and each content file in them is governed or excluded with a reason. | `config` | active | nikessel (medium) |
| [ANCHOR-D007](areas/ANCHOR.md#anchor-d007) Whether content files may name spec items by id | A spec id written in a content file is an error, and the way from a file to its items is a command. | `ban` | active | nikessel (medium) |
| [ANCHOR-D008](areas/ANCHOR.md#anchor-d008) How a person gets from a file to its items | A command lists the items that govern a file or a line, and for a file with none, the items of the files beside it. | `which` | active | nikessel (high/likely) |
| [ANCHOR-D009](areas/ANCHOR.md#anchor-d009) What a drift report shows | Where git holds the reviewed content, the drift report shows the diff from it to the current content. | `diff` | active | nikessel (medium) |
| [ANCHOR-D010](areas/ANCHOR.md#anchor-d010) How code records are stored and named | The code records of a spec are kept in one file, keyed by selector. | `file` | active |  |
| [ANCHOR-D011](areas/ANCHOR.md#anchor-d011) Where the reason of a weaker enforcer is written | A weaker enforcer gives its reason written out, or names a shared reason of the spec by its key. | `shared` | active | nikessel (medium) |
| [ANCHOR-D012](areas/ANCHOR.md#anchor-d012) How a requirement built in part is marked | A requirement built in part keeps a note on its anchors of what is not built. Check warns about it until the rest is built or its build is deferred. | `note` | active | nikessel (medium) |
| [ANCHOR-D013](areas/ANCHOR.md#anchor-d013) What an anchor selects | An anchor selects a directory, a file, some lines or a named part of a file. | `four` | active |  |
| [ANCHOR-D014](areas/ANCHOR.md#anchor-d014) How the anchors of one item are hashed together | The anchors of an item form a tree, with a hash for each anchor and one for the item. | `tree` | active |  |
| [ANCHOR-D015](areas/ANCHOR.md#anchor-d015) Which hash an anchor holds for its content | Content is hashed with the blob and tree hashes of git. | `git` | active |  |
| [ANCHOR-D016](areas/ANCHOR.md#anchor-d016) Where the reviewed hash of an anchor is kept | The reviewed hash of an anchor is held in the committed spec files. | `spec` | active |  |

## [AUTO](areas/AUTO.md) Automation

| decision | ruling | chosen | status | taken on behalf |
|---|---|---|---|---|
| [AUTO-D001](areas/AUTO.md#auto-d001) How spottor learns when the human is active | The human toggles whether the human is active, and the tool logs each period. | `toggle` | active |  |
| [AUTO-D002](areas/AUTO.md#auto-d002) What ends a period the human forgot to end | A period ends after a timeout that the configuration sets, thirty minutes by default, and records how it ended. | `timeout` | active |  |
| [AUTO-D003](areas/AUTO.md#auto-d003) How the activity log is kept in git | The activity log is one file in the spec, one line for each period, merged by union. | `one-file` | active |  |
| [AUTO-D004](areas/AUTO.md#auto-d004) Whether a write needs an active human | While tracking is enforced and no human is active, a write at a mode other than autonomous is refused or given a warning. | `enforce` | active |  |
| [AUTO-D005](areas/AUTO.md#auto-d005) Which spec active time belongs to | A file in the git directory names the current spec, and a write to another spec is refused or switches it. | `file` | active |  |
| [AUTO-D006](areas/AUTO.md#auto-d006) Where the rules of autonomy sit in the spec | Automation is an area of its own, and the item model holds only the place for the mode and the author of each write. | `area` | active | nikessel (medium) |
| [AUTO-D007](areas/AUTO.md#auto-d007) Which rungs a mode is made of (retired) | The rungs are facts only, options, recommend, autonomous and unknown, with the order agent first or human first. | `ladder` | retired | nikessel (medium) |
| [AUTO-D008](areas/AUTO.md#auto-d008) What carries a mode, and who is recorded beside it (retired) | Each write records its mode, its author, and for an agent the human it wrote for and whether that human delegated the choice. | `each-write` | retired | nikessel (medium) |
| [AUTO-D009](areas/AUTO.md#auto-d009) Code carries its mode for each requirement (retired) | The code of a requirement carries one mode, declared when it is built. | `requirement` | retired | nikessel (low) |
| [AUTO-D010](areas/AUTO.md#auto-d010) What the autonomy setup holds | The setup holds a default rung and a ceiling for the spec, which an area or a kind may change, and the strictest ceiling holds. | `default-ceiling` | active | nikessel (medium) |
| [AUTO-D011](areas/AUTO.md#auto-d011) How a decision taken for a human is recorded | A decision the agent takes for a human holds the human it was for, a grade that the human agrees, and a reason. | `field` | active | nikessel (medium) |
| [AUTO-D012](areas/AUTO.md#auto-d012) What risk changes | A spec states its criticality, an area has risk relative to its spec and an item relative to its area, and risk sets ceilings. | `binding` | active | nikessel (low) |
| [AUTO-D013](areas/AUTO.md#auto-d013) Whether spottor compares modes by their later cost (retired) | A report totals, for each rung, the items written, how many were amended or retired later, and the active time of the human. | `report` | retired | nikessel (medium) |
| [AUTO-D014](areas/AUTO.md#auto-d014) How the agent disagrees, and how check-ins are kept (retired) | Disagreement is a setting that the guide reads, and each check-in is recorded, with a reminder after a number of writes. | `setting` | retired | nikessel (low) |
| [AUTO-D015](areas/AUTO.md#auto-d015) Where the mode of code is recorded | The code mode is a property of the anchored code, held once for each piece of code. | `code` | active |  |
| [AUTO-D016](areas/AUTO.md#auto-d016) Which mode and ceiling govern a write of context | The autonomy setup holds a default and a ceiling for writes of context, apart from those of the kind, and the default is autonomous. | `own` | active |  |
| [AUTO-D017](areas/AUTO.md#auto-d017) What carries a mode | Each write records its mode, and the mode of an item or of a part of it is read from its writes. | `each-write` | active | nikessel (very_high/virtually_certain) |
| [AUTO-D018](areas/AUTO.md#auto-d018) Who is recorded beside a mode | Each write records its author, and for an agent the human it wrote for. | `acting-for` | active | nikessel (very_high/virtually_certain) |
| [AUTO-D019](areas/AUTO.md#auto-d019) How the way to disagree is kept | The way to disagree is a setting that the guide reads. | `setting` | active | nikessel (low) |
| [AUTO-D020](areas/AUTO.md#auto-d020) How check-ins are kept | Each check-in is recorded in the activity log, and spottor gives a note after a set number of writes above recommend since the last one. | `log` | active | nikessel (low) |
| [AUTO-D021](areas/AUTO.md#auto-d021) Whether spottor reports the later cost of each mode | spottor makes no report of what each mode cost later; the write records and the activity log stay for a study made outside it. | `none` | active |  |
| [AUTO-D022](areas/AUTO.md#auto-d022) Where a write of unknown mode stands against a ceiling | Under a ceiling below autonomous, a write of unknown mode is a warning, which the lint levels can make an error that refuses it. | `setting` | active |  |
| [AUTO-D023](areas/AUTO.md#auto-d023) What a mode records | A mode is one value that says what the human saw and how they answered; writes made before keep their old value, marked as old. | `enum` | active |  |

## [CLI](areas/CLI.md) Command line

| decision | ruling | chosen | status | taken on behalf |
|---|---|---|---|---|
| [CLI-D001](areas/CLI.md#cli-d001) Which item keeps an id that two branches both gave (retired) | The main branch holds the final ids, and an item from a merged branch whose id collides gets the next free id. | `main` | retired |  |
| [CLI-D002](areas/CLI.md#cli-d002) How this spec moves from toulmin 0.6.0 to spottor | A converter outside the product moves this spec from the format of toulmin 0.6.0 to the format of spottor once. | `converter` | active |  |
| [CLI-D003](areas/CLI.md#cli-d003) How many commands spottor has, and how they are cut | The product has about twenty commands, merged from the forty of the old tool, with one for each act of an author. | `twenty` | active | nikessel (medium) |
| [CLI-D004](areas/CLI.md#cli-d004) What happens to a write that would add an error | Each write is checked before it is written, and one that adds an error writes nothing. | `refuse` | active | nikessel (high/likely) |
| [CLI-D005](areas/CLI.md#cli-d005) How the command that creates items takes the fields of each kind | Each kind has its own subcommand of new, with only the flags that kind has. | `per-kind` | active | nikessel (high/likely) |
| [CLI-D006](areas/CLI.md#cli-d006) How the level of each diagnostic is set | Each diagnostic has a code, a name and a default level, and the configuration sets the level by code, name or group. | `levels` | active | nikessel (medium) |
| [CLI-D007](areas/CLI.md#cli-d007) Output for people and for agents (retired) | Diagnostics print as rustc prints them, as JSON lines on request, and long output goes to a file. | `both` | retired | nikessel (medium) |
| [CLI-D008](areas/CLI.md#cli-d008) What a command's exit code says | A command exits with 0 when nothing denies, 1 when something denies, and 2 when it is unable to run. | `three` | active | nikessel (high/likely) |
| [CLI-D009](areas/CLI.md#cli-d009) The name of the command that rewords an item | The command that rewords an item or adds to it, with no change to what it is for, is called amend. | `amend` | active | nikessel (medium) |
| [CLI-D010](areas/CLI.md#cli-d010) What a move does to an item's id | Moving an item gives it a new id, rewrites each mention, and records the old id so it still leads to the item. | `record` | active | nikessel (high/likely) |
| [CLI-D011](areas/CLI.md#cli-d011) Which errors a check against a base commit reports | A check against a base commit reports only the errors that are new, matched by their code and their item. | `new` | active | nikessel (medium) |
| [CLI-D012](areas/CLI.md#cli-d012) What spottor needs git for | The tool checks a spec with no git, and asks for git only for history. | `history` | active | nikessel (high/likely) |
| [CLI-D013](areas/CLI.md#cli-d013) Whether spottor installs git hooks | The tool installs no hook unless the user agrees, and the guide shows a hook and a step for CI. | `documented` | active | nikessel (medium) |
| [CLI-D014](areas/CLI.md#cli-d014) When spottor supports writing a spec for code that already exists | A spec for content that exists is written like any other spec, with no flow of its own in the first release. | `later` | active | nikessel (medium) |
| [CLI-D015](areas/CLI.md#cli-d015) When spottor takes over its own spec | The first goal of the build is spottor holding its own spec, after which toulmin 0.6.0 leaves it. | `self-first` | active | nikessel (medium) |
| [CLI-D016](areas/CLI.md#cli-d016) Which tool gates this spec while it moves to spottor | Until the switch, toulmin 0.6.0 is the gate, and at the switch the hooks and CI move to spottor in one commit. | `one` | active | nikessel (high/likely) |
| [CLI-D017](areas/CLI.md#cli-d017) How spottor's code is split into packages | The product is one package with a library and a thin binary, with one module for each area. | `one` | active | nikessel (high/likely) |
| [CLI-D018](areas/CLI.md#cli-d018) How each kind of requirement is shown to hold | Each diagnostic has a fixture that triggers it, writes are tested by injected faults, and hashes are compared with those of git. | `fixtures` | active | nikessel (high/likely) |
| [CLI-D019](areas/CLI.md#cli-d019) Where a path typed on the command line is read from | A path typed on the command line is read from the directory where spottor runs, and stored from the root of the repository. | `here` | active |  |
| [CLI-D020](areas/CLI.md#cli-d020) Whether spottor prints JSON for programs as well as text for people | Diagnostics print as rustc prints them, and as JSON lines on request. | `both` | active | nikessel (medium) |
| [CLI-D021](areas/CLI.md#cli-d021) What spottor does with output too long for its caller | Long output goes to a file, and spottor prints a line that says where. | `file` | active | nikessel (medium) |
| [CLI-D022](areas/CLI.md#cli-d022) Whether ids are made so that two branches never give the same one | Ids follow in order, and an item whose id collides across two branches gets a new id when they merge. | `settle` | active |  |
| [CLI-D023](areas/CLI.md#cli-d023) Which item keeps an id that two branches both give | The main branch holds the final ids, and an item from a merged branch whose id collides gets the next free id. | `main` | active |  |

## [GUIDE](areas/GUIDE.md) Guidance

| decision | ruling | chosen | status | taken on behalf |
|---|---|---|---|---|
| [GUIDE-D001](areas/GUIDE.md#guide-d001) Where the text of the guides is kept | The guides are markdown files in the repository, built into the binary, and each section is anchored by the requirement it carries out. | `files` | active | nikessel (medium) |
| [GUIDE-D002](areas/GUIDE.md#guide-d002) The method guide (retired) | The method guide gives principles, not lists of cases, and holds the rules of how an agent and a human work together. | `principles` | retired | nikessel (high/likely) |
| [GUIDE-D003](areas/GUIDE.md#guide-d003) How the rules for each kind of item are given | Each kind has a guide that says what it is and the rules for writing one, read before writing one. | `per-kind` | active | nikessel (high/likely) |
| [GUIDE-D004](areas/GUIDE.md#guide-d004) Where spottor says when it pays off | The readme says when spottor pays off, and on a demo the agent says once that it may not, then does what the user asks. | `readme` | active | nikessel (very_high/very_likely) |
| [GUIDE-D005](areas/GUIDE.md#guide-d005) How the amount the agent asks at once is set | How many questions to ask at once is guidance with things to weigh, which the human overrides. | `guidance` | active | nikessel (high/likely) |
| [GUIDE-D006](areas/GUIDE.md#guide-d006) Where the rules for writing context are given | spottor prints a guide on writing context, and the method guide points to it. | `guide` | active |  |
| [GUIDE-D007](areas/GUIDE.md#guide-d007) What form the method guide takes | The method guide gives principles, not lists of cases. | `principles` | active | nikessel (high) |
| [GUIDE-D008](areas/GUIDE.md#guide-d008) Where the rules of working with a human are kept | The method guide holds the rules of how an agent and a human work together. | `guide` | active | nikessel (high) |
| [GUIDE-D009](areas/GUIDE.md#guide-d009) An agent runs spottor | spottor is run by an agent. The guides say that a write by hand can leave a wrong record, and that a person who writes by hand names its mode. | `say-agent-runs-it` | active |  |
| [GUIDE-D010](areas/GUIDE.md#guide-d010) A spec is read through any viewer | A spec stays JSON. The guides say that any program can read it, and that an agent can write a viewer for a person on request. | `agent-viewer` | active |  |

## [LANG](areas/LANG.md) Controlled language

| decision | ruling | chosen | status | taken on behalf |
|---|---|---|---|---|
| [LANG-D001](areas/LANG.md#lang-d001) Which terms the texts of an area read | An area reads its own terms and the terms of the spec, and a dependency on another area brings in none of its terms. | `own` | active |  |
| [LANG-D002](areas/LANG.md#lang-d002) Which words a statement may use | Each word of a statement is a term of a dictionary, a built-in word, or a plain word of the vocabulary of the repository. | `both` | active | nikessel (high/likely) |
| [LANG-D003](areas/LANG.md#lang-d003) Whether a spec can give a built-in term its own meaning | A spec can give a built-in term its own definition, recorded as its own, so that its statements read by that meaning. | `override` | active | nikessel (medium) |
| [LANG-D004](areas/LANG.md#lang-d004) Which subjects a requirement may name (retired) | A spec declares its subjects, the product by its name and each system as a term, and each requirement names one of them. | `declared` | retired | nikessel (medium) |
| [LANG-D005](areas/LANG.md#lang-d005) The shape of a need's statement (retired) | Needs keep the shape of a requirement, with the product as the subject that lets a user act. | `keep` | retired | nikessel (low) |
| [LANG-D006](areas/LANG.md#lang-d006) How a response that joins two acts is reported | A response that joins acts is a warning, unless an allow on the item gives the reason. | `warn` | active | nikessel (high/likely) |
| [LANG-D007](areas/LANG.md#lang-d007) How the length and the wording of a statement are held | A statement has at most the words its spec allows and no modal word, and each vague word in it is a warning. | `checked` | active | nikessel (high/likely) |
| [LANG-D008](areas/LANG.md#lang-d008) What a new definition of a term does to the items that use it | Each item records the revision of each term it uses, and a new definition makes those items due. | `due` | active | nikessel (high/likely) |
| [LANG-D009](areas/LANG.md#lang-d009) Whether a non-goal says that the check of statements reads English alone | The tool checks statements in English only, and the spec holds no non-goal for it. | `english` | active | nikessel (medium) |
| [LANG-D010](areas/LANG.md#lang-d010) Which subjects a requirement may name | `spec.json` names the subjects of every area, each `area.json` adds the subjects of its own area, and a requirement names one of them. | `spec-and-area` | active |  |
| [LANG-D011](areas/LANG.md#lang-d011) The shape of a need's statement | A need names a declared user group, then `needs`, the product or a declared system, `to` and its response, and has no `SHALL`. | `stakeholder-needs` | active |  |

## [MODEL](areas/MODEL.md) Item model

| decision | ruling | chosen | status | taken on behalf |
|---|---|---|---|---|
| [MODEL-D001](areas/MODEL.md#model-d001) Which kinds of item a spec holds | The kinds of item are need, non-goal, user group, requirement, decision, question, assumption, spike, report, finding and dimension; an area is not one. | `twelve` | active |  |
| [MODEL-D002](areas/MODEL.md#model-d002) How the code represents each kind of item and link | Each kind of item, and each kind of link, has its own type in the code. | `own-type` | active |  |
| [MODEL-D003](areas/MODEL.md#model-d003) Whether every kind shares a lifecycle | Every kind shares one lifecycle, and a state that only one kind has is held as data beside it. | `one` | active |  |
| [MODEL-D004](areas/MODEL.md#model-d004) Which items leave the main files | An item is hidden from the main files once a reader no longer needs to see it as the project moves on. | `reader-test` | active |  |
| [MODEL-D005](areas/MODEL.md#model-d005) How a retired item records why it retired | A retired item records why, as one of a typed list of causes, or as free text where none fits. | `typed-text` | active |  |
| [MODEL-D006](areas/MODEL.md#model-d006) How many parents a requirement may refine | A requirement can refine more than one need, non-goal or requirement, and the parent links form a graph with no cycle. | `several` | active |  |
| [MODEL-D007](areas/MODEL.md#model-d007) Which parent links carry a reason | The first parent link needs no reason, and each later parent link holds its own reason, in its type. | `typed` | active |  |
| [MODEL-D008](areas/MODEL.md#model-d008) Whether a parent requirement may be broad | A requirement is specific and can be verified at every level, and a parent covers a larger part, not a more vague one. | `precise` | active |  |
| [MODEL-D009](areas/MODEL.md#model-d009) Which file holds a link | Each link is held in the file of the item that cites, with the revision of its target. | `citing` | active |  |
| [MODEL-D010](areas/MODEL.md#model-d010) What code holds the graph of items and links | The code holds the graph of items and links with the petgraph crate. | `petgraph` | active |  |
| [MODEL-D011](areas/MODEL.md#model-d011) How a claim is graded (retired) | A grade uses the two IPCC measures, confidence and likelihood, with their definitions written down and explained in the guide. | `ipcc-both` | retired |  |
| [MODEL-D012](areas/MODEL.md#model-d012) At which confidence a likelihood may be given | A likelihood is given only at high confidence or above, and is left out where the evidence allows none. | `high` | active |  |
| [MODEL-D013](areas/MODEL.md#model-d013) Which items and links carry a grade | A statement about the world that the spec relies on carries a grade, and a choice, a definition or a plan does not. | `world` | active |  |
| [MODEL-D014](areas/MODEL.md#model-d014) Whether a graded claim may be left ungraded | A graded kind is always graded, and knowing nothing is very low confidence. | `very-low` | active |  |
| [MODEL-D015](areas/MODEL.md#model-d015) Where a need's grade is judged against its users (retired) | A user group is a kind, each need serves one or more groups, and each link from a need to a group holds a grade. | `link-grade` | retired |  |
| [MODEL-D016](areas/MODEL.md#model-d016) Which kinds of item sit in an area, and which in the whole spec | Needs and non-goals belong to the spec, requirements always belong to an area, and decisions and questions can be either. | `by-kind` | active |  |
| [MODEL-D017](areas/MODEL.md#model-d017) How a spec gets its first area | The first requirement is refused until the spec has an area, and the refusal says how to add one. | `refuse` | active |  |
| [MODEL-D018](areas/MODEL.md#model-d018) Which links between areas are checked | An item can cite an item of another area only when its own area can depend on that area. | `declared` | active |  |
| [MODEL-D019](areas/MODEL.md#model-d019) How the spec holds a report | A report is an item with an id and a status, active once written, and a review records each change to it. | `item` | active |  |
| [MODEL-D020](areas/MODEL.md#model-d020) How a finding is kept, and whether it has an id (retired) | A finding is a kind with no id, kept until it is done with and then deleted, with git as the record. | `no-id` | retired |  |
| [MODEL-D021](areas/MODEL.md#model-d021) The risk of the MODEL and REVIEW areas before spottor has users | The item model and review stay at low risk until users show uses of spottor where a bug costs more. | `low` | active |  |
| [MODEL-D022](areas/MODEL.md#model-d022) Which groups of users this spec names | The spec has two user groups: its author, who designs software with it, and anyone who uses it as an open source tool. | `two` | active | nikessel (very_high/very_likely) |
| [MODEL-D023](areas/MODEL.md#model-d023) Which items carry an account of why, and where it is kept (retired) | Every item holds a context of levels, references and reviews, kept outside its meaning. | `core` | retired |  |
| [MODEL-D024](areas/MODEL.md#model-d024) How a decision holds its options against its answer | A decision holds its question and its options apart from its choice, and a question holds options of the same shape. | `apart` | active |  |
| [MODEL-D025](areas/MODEL.md#model-d025) How the text of a context is divided | A context is written in four levels, summary, overview, detail and record, each adding to the one before. | `levels` | active |  |
| [MODEL-D026](areas/MODEL.md#model-d026) How the length of a context is bounded (retired) | The configuration bounds the words each level adds for each kind, with no minimum by default. | `level-kind` | retired |  |
| [MODEL-D027](areas/MODEL.md#model-d027) At which level a shape is shown | An option holds shapes, each at a level its writer chooses, and a context holds its shapes as code blocks in its levels. | `levelled` | active |  |
| [MODEL-D028](areas/MODEL.md#model-d028) How a context points into a report | A reference names an item with a pin, and may carry a sentence quoted from a report, which check holds to the report. | `quote` | active |  |
| [MODEL-D029](areas/MODEL.md#model-d029) What scale a grade uses | A grade uses the words of the IPCC, with their definitions written down and explained in the guide. | `ipcc` | active |  |
| [MODEL-D030](areas/MODEL.md#model-d030) Which measures a graded claim carries | A grade holds the two IPCC measures, confidence and likelihood, as types reused wherever something is graded. | `both` | active |  |
| [MODEL-D031](areas/MODEL.md#model-d031) Where a need names the users it serves | A user group is a kind, and each need serves one or more groups. | `groups` | active |  |
| [MODEL-D032](areas/MODEL.md#model-d032) Where the grade of a need is held | Each link from a need to a user group holds a grade. | `link-grade` | active |  |
| [MODEL-D033](areas/MODEL.md#model-d033) How a finding is kept until it is done with | A finding is kept until it is done with and then deleted, with git as the record. | `deleted` | active |  |
| [MODEL-D034](areas/MODEL.md#model-d034) Whether a finding has an id | A finding has no id. | `no-id` | active |  |
| [MODEL-D035](areas/MODEL.md#model-d035) Which items carry a context | Every item holds a context. | `every` | active |  |
| [MODEL-D036](areas/MODEL.md#model-d036) Where the context of an item is kept | The context of an item is kept in its file, outside its meaning, in levels with references and reviews. | `core` | active |  |
| [MODEL-D037](areas/MODEL.md#model-d037) What the bounds on the length of a context are set for | The configuration bounds the words each level adds for each kind, with no minimum by default. | `level-kind` | active |  |
| [MODEL-D038](areas/MODEL.md#model-d038) What bounds the other kinds take by default | A kind other than a decision or a question takes half of each default maximum of a decision. | `half` | active |  |
| [MODEL-D039](areas/MODEL.md#model-d039) Requirements of the whole spec | Every requirement belongs to an area, a requirement about the whole product included. | `area-only` | active |  |
| [MODEL-D040](areas/MODEL.md#model-d040) Whether an area has a lifecycle | An area groups items and is not an item, so it has no state in the lifecycle. | `container` | active |  |

## [PARSE](areas/PARSE.md) Parsers

| decision | ruling | chosen | status | taken on behalf |
|---|---|---|---|---|
| [PARSE-D001](areas/PARSE.md#parse-d001) How spottor reads the parts of files in each language (retired) | The configuration maps file extensions to parsers: bytes, a built-in parser, or a custom program, with Rust built in. | `map` | retired |  |
| [PARSE-D002](areas/PARSE.md#parse-d002) What change to a Rust part counts as drift | A Rust symbol has drift when its tokens change, and a change by rustfmt, to a comment or to a lint level is no drift. | `tokens` | active |  |
| [PARSE-D003](areas/PARSE.md#parse-d003) Whether spottor runs a formatter before it hashes | The tool runs no formatter, and the guide recommends one before the tool reads a file as bytes. | `none` | active |  |
| [PARSE-D004](areas/PARSE.md#parse-d004) How spottor tells test code from product code | The tool has no logic of its own for which files hold tests or which features a test needs. | `none` | active |  |
| [PARSE-D005](areas/PARSE.md#parse-d005) What reads Rust files | The built-in Rust parser reads each file with syn, once for each run, cached by content hash. | `syn` | active | nikessel (high/likely) |
| [PARSE-D006](areas/PARSE.md#parse-d006) What counts as a test and a lint (retired) | A test enforcer is a function with an attribute whose last segment is test, and a lint enforcer is a lint the manifest denies. | `attribute` | retired | nikessel (high/likely) |
| [PARSE-D007](areas/PARSE.md#parse-d007) How a custom parser runs (retired) | A custom parser runs once for each run, after the user allowed it, and is stopped after it fails on several files in a row. | `once` | retired | nikessel (medium) |
| [PARSE-D008](areas/PARSE.md#parse-d008) What a Rust part must be to count as a test enforcer | A named Rust part counts as a test enforcer when it is a function with an attribute whose last path segment is test. | `attribute` | active | nikessel (high/likely) |
| [PARSE-D009](areas/PARSE.md#parse-d009) Where a lint must be denied to count as an enforcer | A lint counts as an enforcer when the manifest denies it. | `manifest` | active | nikessel (high/likely) |
| [PARSE-D010](areas/PARSE.md#parse-d010) How long a process of a custom parser lives | A custom parser runs as one process for each run of spottor, kept open for the rest of it. | `once` | active | nikessel (medium) |
| [PARSE-D011](areas/PARSE.md#parse-d011) Whether the user must allow a custom parser before it runs | spottor runs a custom parser named in a repository only after the user has allowed it, and again after its program changes. | `allow` | active | nikessel (medium) |
| [PARSE-D012](areas/PARSE.md#parse-d012) How spottor reads the parts of files in each language | A file is read as bytes, by the parser built into spottor for Rust, or by a custom program that the configuration names. | `map` | active |  |
| [PARSE-D013](areas/PARSE.md#parse-d013) What picks the parser of a file | The configuration maps file extensions to parsers. | `extension` | active |  |

## [REVIEW](areas/REVIEW.md) Review

| decision | ruling | chosen | status | taken on behalf |
|---|---|---|---|---|
| [REVIEW-D001](areas/REVIEW.md#review-d001) How much of a spec can be deferred (retired) | Most items can be deferred, for as long as the author says, and each deferral comes back at a date or on an event. | `most` | retired |  |
| [REVIEW-D002](areas/REVIEW.md#review-d002) Whether waits share one kind of event | An event is one concept, reused wherever something waits. | `generic` | active |  |
| [REVIEW-D003](areas/REVIEW.md#review-d003) How a wait on an event is kept from waiting for good (retired) | Events can form a chain with no cycle, and every chain ends in a backstop that fires by itself at a date. | `backstop` | retired |  |
| [REVIEW-D004](areas/REVIEW.md#review-d004) Which changes to a cited item bring its citing items back | An item comes back for review when an item it cites changes, or when the grade of a cited item falls. | `either-falls` | active |  |
| [REVIEW-D005](areas/REVIEW.md#review-d005) Which grades have a review point | Every grade comes back for review at a point, and the chain of that point ends at a date. | `every` | active |  |
| [REVIEW-D006](areas/REVIEW.md#review-d006) Whether an item on weak grounds has to wait or say why (retired) | An item that rests on weak grounds waits for them to grow more sure, or records why it does not. | `enforced` | retired |  |
| [REVIEW-D007](areas/REVIEW.md#review-d007) Whether code can start before the spec is reviewed | Code can start on an area before a review of the spec, and spottor advises settling a requirement and its grounds first. | `advise` | active |  |
| [REVIEW-D008](areas/REVIEW.md#review-d008) How a deferral relates to the later state | Later is a state of an item that is not needed now, and a deferral waits on one act of an item in any state. | `two` | active |  |
| [REVIEW-D009](areas/REVIEW.md#review-d009) Which events a wait can name | A wait names what the tool sees in the spec, or a named event that an author fires by hand, with a backstop. | `named` | active |  |
| [REVIEW-D010](areas/REVIEW.md#review-d010) Which kinds of grounds an item can rest on | An item rests on reports, assumptions, decisions and other items, and the spec has no measurements and no waivers. | `no-waivers` | active | nikessel (high/likely) |
| [REVIEW-D011](areas/REVIEW.md#review-d011) Whether a rephrase brings citing items back | A new revision brings back each citing item, and the due item says when only the wording changed. | `marked` | active | nikessel (medium) |
| [REVIEW-D012](areas/REVIEW.md#review-d012) How many commands record a review | One review command records the revisions an item now rests on, its next review point and a note. | `one` | active | nikessel (medium) |
| [REVIEW-D013](areas/REVIEW.md#review-d013) Where review points come from | The author sets each review point, and where none is given, the configuration gives one for the kind and its confidence. | `config` | active | nikessel (medium) |
| [REVIEW-D014](areas/REVIEW.md#review-d014) What a deferral can apply to | Any item, an area as a whole, and a due review can be deferred, and each deferral is recorded. | `all` | active | nikessel (medium) |
| [REVIEW-D015](areas/REVIEW.md#review-d015) What happens when a deferral comes back | When a deferral reaches its point, its item is due until someone acts on it or defers it again. | `due` | active | nikessel (high/likely) |
| [REVIEW-D016](areas/REVIEW.md#review-d016) What check reports about an act while it is deferred | While an act of an item is deferred, the warnings about that act are held back, and every other check holds. | `hold-back` | active | nikessel (medium) |
| [REVIEW-D017](areas/REVIEW.md#review-d017) What a deferral records | A deferral records its point, a reason of one sentence, and the mode and author of its write. | `full` | active | nikessel (high/likely) |
| [REVIEW-D018](areas/REVIEW.md#review-d018) How due items weigh on a check | A check reports each due item as a warning, and the configuration sets whether it fails a gate. | `warn` | active | nikessel (high/likely) |
| [REVIEW-D019](areas/REVIEW.md#review-d019) How a person's review of an item is held (retired) | An item is taken without a human until a person reviews it, and the person, date, outcome and note of the review join its context. | `entry` | retired |  |
| [REVIEW-D020](areas/REVIEW.md#review-d020) Who records the review a person gives | The agent records a review for a person who gives feedback on an item. A later change by the agent stays unreviewed until that person agrees. | `agent` | active |  |
| [REVIEW-D021](areas/REVIEW.md#review-d021) When a human last saw an item (retired) | A human last saw an item at the latest write by a person, write by an agent below autonomous, or review by a person. If there is none, no human has seen it. | `recorded` | retired |  |
| [REVIEW-D022](areas/REVIEW.md#review-d022) What brings a context back for another look | A context records the revision, the anchored code and the references it explains, and is due when one of them changes. | `pinned` | active |  |
| [REVIEW-D023](areas/REVIEW.md#review-d023) How much of a spec can be deferred | Most items can be deferred, and each deferral is recorded. | `most` | active |  |
| [REVIEW-D024](areas/REVIEW.md#review-d024) How long a deferral waits | A deferral waits for as long as the author says, and comes back at a date or on an event. | `point` | active |  |
| [REVIEW-D025](areas/REVIEW.md#review-d025) Where the bound of a wait sits | Events can form a chain with no cycle, and every chain ends in a backstop. | `backstop` | active |  |
| [REVIEW-D026](areas/REVIEW.md#review-d026) What counts as a backstop at the end of a chain | A backstop fires by itself at a date: a fixed date, or a review on a schedule. | `date` | active |  |
| [REVIEW-D027](areas/REVIEW.md#review-d027) Whether spottor checks items that rest on weak grounds | An item on weak grounds waits for them to grow more sure or records why not, and check reports it otherwise. | `enforced` | active |  |
| [REVIEW-D028](areas/REVIEW.md#review-d028) Which kinds the weak-grounds check covers | The configuration sets which kinds the weak-grounds check covers. | `configured` | active |  |
| [REVIEW-D029](areas/REVIEW.md#review-d029) When an item counts as taken without a human | An item is taken without a human until a person reviews it. | `until-review` | active |  |
| [REVIEW-D030](areas/REVIEW.md#review-d030) How a person's review of an item is held | The person, date, outcome and note of a review join the context of the item. | `entry` | active |  |
| [REVIEW-D031](areas/REVIEW.md#review-d031) What counts as a human having seen an item | A human last saw an item at the latest write by a person, write by an agent below autonomous, or review by a person. If there is none, no human has seen it. | `recorded` | active |  |
| [REVIEW-D032](areas/REVIEW.md#review-d032) How a change by the agent alone after a human saw an item counts | A change by an agent at autonomous after a human last saw an item keeps the date, and marks the item changed since. | `marked` | active |  |

## [STORE](areas/STORE.md) Storage

| decision | ruling | chosen | status | taken on behalf |
|---|---|---|---|---|
| [STORE-D001](areas/STORE.md#store-d001) The format each item is written in | Each item is a JSON file of its own, in canonical form. | `json` | active |  |
| [STORE-D002](areas/STORE.md#store-d002) How a write survives a crash or a second run | Each file is written beside the old one, synced, and renamed over it, under a lock that refuses a second writer. | `git` | active |  |
| [STORE-D003](areas/STORE.md#store-d003) How a spec records its format and moves to a newer one (retired) | A spec records the version of its format, and a check with the fix flag moves it to the version of the binary. | `record` | retired |  |
| [STORE-D004](areas/STORE.md#store-d004) A run covers the specs below it (retired) | A repository may hold several specs, and a run covers each spec at or below the directory where it runs. | `below` | retired |  |
| [STORE-D005](areas/STORE.md#store-d005) Where each item's file sits in a spec | A spec is a directory with its settings, its dictionary, a directory for each kind and area, and a file of retired items. | `by-kind` | active | nikessel (very_high/virtually_certain) |
| [STORE-D006](areas/STORE.md#store-d006) Where spottor keeps its lock and caches | The write lock, the index and the caches live in a directory of their own inside the git directory. | `git-dir` | active | nikessel (high/likely) |
| [STORE-D007](areas/STORE.md#store-d007) How a run avoids repeating work on unchanged files | Each parsed file is cached by its content hash, so a run parses again only what changed. | `hash` | active | nikessel (high/likely) |
| [STORE-D008](areas/STORE.md#store-d008) Whether spec files may be edited by hand | A spec file may be edited by hand, and the check reports what a hand edit got wrong. | `allowed` | active | nikessel (medium) |
| [STORE-D009](areas/STORE.md#store-d009) How the configuration is found and combined | The configuration is a TOML file at the root or in each directory below it, where nearer files win key by key. | `cascade` | active | nikessel (medium) |
| [STORE-D010](areas/STORE.md#store-d010) Which spec a run uses, given where it runs | A run uses the spec around the place where it runs, else the specs at or below it, else the one spec in the repository. | `around` | active |  |
| [STORE-D011](areas/STORE.md#store-d011) Where a user reads the default of every option | The repository of spottor holds an example configuration that sets every option to its default, held to the code by a test. | `example` | active |  |
| [STORE-D012](areas/STORE.md#store-d012) How a spec records the format it is written in | A spec records the version of its format. | `record` | active |  |
| [STORE-D013](areas/STORE.md#store-d013) How a spec moves to a newer format | A check with the fix flag moves a spec to the format version of the binary. | `fix` | active |  |

## [VIEW](areas/VIEW.md) Views

| decision | ruling | chosen | status | taken on behalf |
|---|---|---|---|---|
| [VIEW-D001](areas/VIEW.md#view-d001) How fast a check has to be | A check of a spec of 500 items in a repository of 10,000 files finishes within one second warm and within ten when cold. | `loose` | active |  |
| [VIEW-D002](areas/VIEW.md#view-d002) In what form a person reads a spec | The tool writes markdown views and nothing else, and a viewer in a browser is outside it. | `markdown` | active | nikessel (high/likely) |
| [VIEW-D003](areas/VIEW.md#view-d003) Whether the rendered views are kept in git | The views are committed beside the spec, and a check reports a view that is out of step. | `committed` | active | nikessel (medium) |
| [VIEW-D004](areas/VIEW.md#view-d004) Which pages the views are made of | The views are an index, a page for each area, the needs, the decisions, the dictionary and a trace table, each id with its title. | `pages` | active | nikessel (high/likely) |
| [VIEW-D005](areas/VIEW.md#view-d005) What the output of a run may depend on | The same spec and content give the same views and diagnostics, and the only outside input is the date. | `deterministic` | active | nikessel (high/likely) |
| [VIEW-D006](areas/VIEW.md#view-d006) Which crates spottor may depend on | The product depends on a short list of crates, with no async runtime, no network crate and no code in another language. | `budget` | active | nikessel (medium) |
| [VIEW-D007](areas/VIEW.md#view-d007) What a decision shows first | A decision no human has seen shows its context, question and options first, with its choice, reasons and reviews folded after them. | `follow` | active |  |
| [VIEW-D008](areas/VIEW.md#view-d008) How deep a context is shown, and who picks | The views print every level, and show prints up to the level asked for, so the reader chooses the depth. | `asked` | active |  |
