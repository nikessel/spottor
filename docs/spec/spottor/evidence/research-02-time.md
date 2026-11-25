# Research: measuring time, focus and churn

Gathered 2026-11-25 for session 2. Facts only; nothing here is a decision for spottor.

Items marked *(unverified)* come from a search summary or memory, not from a page that was read.
Numbers in section 3 were computed for this report from local files; the method is given with them.

## 1. Prior art: measuring developer time and focus

- **WakaTime.** Editor plugins send "heartbeat events" on user actions: when the file changes, on
  save, and "every 2 mins of typing in the same file". Heartbeats are joined into durations using a
  keystroke timeout, default 15 minutes. A gap shorter than the timeout counts in full; a longer gap
  counts as nothing. The FAQ's example: 2 min coding, a 13 min break, 1 min coding gives 16 min at a
  15 min timeout and 3 min at a 10 min timeout. Reading without moving the cursor may send no
  heartbeat, depending on the plugin.
- **ActivityWatch.** Open source, local-first: data sits in a local SQLite database and "Nothing is
  sent to any cloud service". Watchers record the active window, browser tabs and editor activity.
  The AFK watcher polls keyboard and mouse every 5 s and marks the user away after 180 s without
  input; it stores "just that it happened", not what was typed.
- **RescueTime.** Tracks the active window only ("Only one activity is tracked at a time"). "After
  5 minutes of inactivity, the app stops logging time"; time away from the computer counts only if
  logged by hand. It says users log "4 to 5 active hours during an 8-hour workday". Apps are mapped
  to levels such as Focus Work and Distracting *(unverified: levels from a search summary)*.
- **Manual timers (Toggl).** The user starts and stops a timer per task. The desktop app can detect
  idle time (off by default; threshold 1 to 480 min, default 10) and asks whether to discard or
  keep it.
- **git-hours (commit gaps).** Commits closer than `--max-commit-diff` (default 120 min) form one
  session; each session adds `--first-commit-add` (default 120 min) for the work before its first
  commit. The README warns the result "might not be accurate enough to be used in billing".
- **Editor and agent telemetry.** Claude Code can export OpenTelemetry metrics, including
  `claude_code.active_time.total`: time "actively using Claude Code, excluding idle time", split by
  `type` into `user` (keyboard interactions) and `cli` (tools and responses). Its `user_prompt`
  event carries `event.timestamp` and `prompt_length`. This is off unless
  `CLAUDE_CODE_ENABLE_TELEMETRY=1` and an exporter are set. Research tools such as
  PersonalAnalytics log active applications locally and add short self-reports at intervals
  *(unverified)*; Meyer et al. (2017) studied 43 developers using it for three weeks *(unverified)*.
- **DORA.** Change lead time runs from "committed to version control to deployed in production".
  DORA warns against using the metrics as goals (citing Goodhart's law), against comparing very
  different applications, and against "one metric to rule them all".
- **Flow metrics.** Cycle time is the time from started to finished for one item. Flow efficiency
  is active time divided by total flow time; Tasktop calls more than 15% "pretty good", and a
  Scrum.org post puts most teams at 15 to 25% *(unverified)*.
- **SPACE (Forsgren et al., 2021).** Five dimensions: satisfaction and well-being, performance,
  activity, communication and collaboration, efficiency and flow. It advises measuring at least
  three dimensions, including at least one perception measure such as a survey *(unverified: paper
  page returned 403; from search summaries)*.
- **Context switching and interruptions.**
  - Leroy (2009): after switching away from an unfinished task, part of the attention stays with it
    ("attention residue") and performance on the next task suffers *(unverified)*.
  - Mark, Gudith and Klocke (CHI 2008): interrupted people finished email tasks faster with no loss
    of quality, but reported "more stress, higher frustration, time pressure and effort"
    *(unverified)*.
  - Parnin and Rugaber (2011), 86 programmers' interaction logs: "only 10% of the sessions have
    programming activity resume in less than 1 min after an interruption" *(unverified: abstract
    seen in a search summary; the page redirected to a login)*.

## 2. Prior art: forecasts from statistics instead of judgement

- **Evidence-Based Scheduling (Spolsky, 2007).** Needs each developer's estimate and actual time per
  task; velocity = estimate / actual. A Monte Carlo run divides each remaining estimate by a
  velocity drawn at random from that developer's history, about 100 times, giving a distribution of
  ship dates. Tasks must be "Nothing longer than 16 hours". Interruptions are not logged apart:
  "keep the clock running", so they appear as low velocities at their real frequency. Drop
  velocities older than about six months; give a new person a wide fake history "until they've
  finished a half-dozen real tasks". EBS still needs a human estimate per task.
- **Throughput Monte Carlo (Magennis, Vacanti).** No estimates: sample past throughput (items done
  per day or week) at random to simulate how long a backlog takes. Magennis recommends "7 to 11
  samples" *(unverified: from his slides via a search summary)*. The chance that the next sample
  falls inside the range of n earlier samples is (n-1)/(n+1): 75% at 7, 83.3% at 11, 90.5% at 20.
- **Cycle-time percentiles and splitting (Vacanti).** The Service Level Expectation is "a forecast
  of how long it should take a single work item to flow from started to finished", given as a time
  and a probability (for example 85%) and taken from historical cycle times. Items are right-sized
  if they fit it: if the 85th percentile is 12 days, "the right size ... is 12 days or less". Size
  is only known once work starts; when an item's age passes the 50th percentile the team asks "Do we
  need to break it up?". The Open Guide to Kanban calls splitting oversized items "rightsizing"
  *(unverified)*.
- **#NoEstimates (Duarte).** Count items instead of summing story points, and forecast from items
  done per week; this needs items of roughly similar size. In one 24-sprint project a count-based
  forecast from the first 3 sprints was 4% off, the story-point one 20% off *(unverified)*.
- **Reference class forecasting (Kahneman and Tversky; Flyvbjerg).** Three steps: pick a class of
  similar past projects, build the distribution of the outcome in that class, place the new project
  in it. It counters the "planning fallacy" of the inside view. Choosing the class is itself
  contested ("reference class tennis").
- **Small samples.** Hubbard's "rule of five": the median of a population lies between the minimum
  and maximum of any random sample of five with probability 93.75%, for any distribution
  *(unverified)*. This holds only for random samples; consecutive items from one project are not.
- **Self-assessment is unreliable.** In METR's 2025 trial (16 experienced developers, 246 issues),
  tasks with AI allowed took 19% longer, while the developers expected a 24% speedup and afterwards
  believed AI had sped them up by 20%. METR now calls these results out of date.

## 3. What this setup already records

**Claude Code transcripts** (`~/.claude/projects/-workspace/<id>.jsonl`, one JSON object per line;
subagents in `<id>/subagents/agent-*.jsonl`). Fields seen in this project (format undocumented):

- Every entry: `type`, `timestamp` (ISO 8601, UTC), `sessionId`, `uuid`, `parentUuid`, `gitBranch`.
- Human prompt: `type: "user"`, `message.content` a string, `origin.kind: "human"`,
  `promptSource: "typed"`. A message typed while the agent works is an `attachment` entry with
  `attachment.type: "queued_command"`. Tool output is also `type: "user"`, with `tool_result`
  content. Background-task results have `origin.kind: "task-notification"`.
- Not from the human, though some carry `origin.kind: "human"`: `/clear`, `/effort` and
  `/resume-from-handoff` sent by the dashboard during `peer-cli self clear`, "Context was cleared"
  prompts, and `[from coordinator ...]` relays. They must be filtered by text.
- Agent: `type: "assistant"` (text, tool calls, `thinkingDurationMs`). A turn end is
  `type: "system", subtype: "turn_duration"` with `durationMs`. A `cost-state` entry (seen once
  in a conversation) holds `totalDuration`, `totalAPIDuration`, `totalToolDuration` and lines
  added and removed.
- Nothing records keyboard or mouse input, which window has focus, or whether a prompt was dictated.

**peer-cli observe** (no channel needed): `transcripts` lists every conversation with `first`/`last`
timestamps; `read-transcript --kind human --since ...` returns human entries marked `mid_turn` or
`hands_free` (voice); `status` gives `recent_drivers` (time and kind: dashboard, coordinator), the
zellij sessions with attached client counts, and the agent's current activity; `plan-history` gives
plan change times; `read-screen` shows the screen. It covers every container on the host, so it can
show when the human was writing to other sessions. None of the 159 human messages in the fleet over
these three days was marked `hands_free`, although this user dictates by speech-to-text.

**Git**: author and commit times; 49 commits on this branch since 2026-11-23.

### Worked example: 2026-11-23 to 2026-11-25 11:10 (Danish time, UTC+1)

Method: 12 main conversations in two zellij sessions (session 1 ran in parallel on 11-23
afternoon). After the filters above, 54 human prompts (plus 5 mid-turn ones, not used). For each
prompt, gap = prompt time minus the end of the previous agent turn in the same session; this is
time to read, think and dictate, or time away. 11-25 is a partial day.

- Gaps: median 11.7 min, quartiles 4.8 and 30.1 min, 90th percentile 49.7 min; then 148, 833 and
  840 min (lunch and nights). Between 10 and 56 min the gaps are spread out, with no natural break
  that separates "thinking" from "away".
- Human prompts: median 222 words, longest 2,160, 18,339 words in total.
- Agent turn time (main sessions): 2.15 / 0.80 / 0.30 h on 11-23 / 11-24 / 11-25. Subagents ran
  3.0 / 0.16 / 0.04 agent-hours (0.95 / 0.16 / 0.04 h wall clock). The agent is fast; the human is
  the slow part.
- Span from first to last human prompt: 6.9 h (11:23-18:16), 10.0 h (08:11-18:10), 2.9 h (partial).

Hours per day by threshold T. "Think": sum of gaps no longer than T. "Engaged": union, across both
sessions, of agent turns and gaps no longer than T. "WakaTime-like": all prompt and agent entries,
joined when closer than T.

| T (min) | Think 11-23 / 24 / 25 | Engaged 11-23 / 24 / 25 | WakaTime-like 11-23 / 24 / 25 |
|---------|-----------------------|-------------------------|-------------------------------|
| 5       | 0.3 / 0.1 / 0.4       | 2.2 / 0.8 / 0.7         | 1.6 / 0.7 / 0.7               |
| 10      | 0.5 / 0.8 / 0.9       | 2.4 / 1.6 / 1.2         |                               |
| 15      | 0.6 / 2.0 / 1.1       | 2.5 / 2.8 / 1.4         | 2.8 / 2.8 / 1.4               |
| 30      | 1.7 / 2.8 / 1.8       | 3.6 / 3.6 / 2.1         |                               |
| 60      | 7.2 / 4.3 / 2.6       | 7.3 / 5.1 / 2.9         |                               |

At T = 60, "think" on 11-23 counts parallel gaps in both sessions twice. Counting long gaps as T
instead of zero (neither WakaTime nor RescueTime does this) gives 3.4 / 3.5 / 2.1 h at T = 15.
git-hours on the commits gives 8.4 / 11.0 / 4.9 h with its defaults, 5.4 / 6.5 / 3.4 h with
60/30 min, and 2.6 / 4.6 / 2.6 h with 30/15 min. Depending on the rule, the same days come out
between about 1 and 11 hours.

**Parallel work.** Across all containers on the host, the human sent prompts to 4, 7 and 6
containers on the three days. Of the 31 clock hours with any human prompt, 19 had prompts to two or
more containers (mean 1.84). In 11 of the 51 spottor gaps up to 60 min, the human sent a prompt to
another container; those gaps hold 239 of 846 gap minutes (28%). That is a lower bound on time
spent elsewhere: reading another session leaves no trace.

**Reading and dictation load.** At 238 words/min silent reading (Brysbaert 2019 meta-analysis)
*(unverified)* and an assumed 130 words/min dictation (conversation is usually given as 120-150
*(unverified)*), the agent text before each prompt plus the prompt itself explains 272 of the 847
gap minutes up to 60 min (32%). The correlation between gap and this load is 0.50. Files the agent
wrote and the human read (briefings, option batches) are not counted, so real load is higher.

What these signals cannot tell: reading the screen versus being away; thinking about spottor versus
another session; time spent in a file viewer or browser; whether a long prompt was spoken in 4 min
or typed in 20. One prompt says the human "didn't have time to read your answer". A long gap
before a long, careful answer may be the most focused time of the day.

## 4. Attributing time to spec items

- **Ways to attribute:**
  - Items a session or commit touched (files changed, items read by the agent). In this project 6
    of 49 commits touched item files, two of them 28 and 33 files; 37 touched one draft file
    (`docs/drafts/old-tool-findings.md`). Early spec work is in drafts and question batches.
  - Item ids in text: 11 of 49 commit subjects name an id (F, N or Q); none of the 54 human
    prompts does. Answers refer to question numbers within a batch, and dictated ids are easily
    misheard.
  - Explicit start/stop per item (Toggl style), or an item recorded per agent turn by a hook.
  - Item state changes: time from created to settled, or from settled to implemented, from the
    item's own history (git or a log). This is cycle time, not effort.
- **Pitfalls:**
  - Parallel work: one human hour shared by two sessions; one session touching ten items in one
    batch. Splitting time evenly, by words or by edits, are all assumptions.
  - Elapsed time is not effort: an item can wait days for an answer. Flow efficiency separates the
    two only if waiting is recorded.
  - Item size differs; averages per item mix small and large ones. Percentiles and medians are less
    sensitive to outliers than means.
  - Goodhart: "When a measure becomes a target, it ceases to be a good measure" (Strathern). A
    focus score shown to the person measured, or to an agent, can change behaviour, for example
    shorter answers to look faster.
  - Privacy: focus data says when a person works and stops. ActivityWatch and PersonalAnalytics keep
    it local. Data committed to git is shared with everyone who clones the repo, and history keeps
    it after deletion.
  - Rewritten history: rebase and squash change commit times and drop intermediate commits.
  - Transcript retention: Claude Code removes old transcripts after a period set by
    `cleanupPeriodDays` *(unverified)*.
- **Churn by autonomy mode.** Code churn is usually measured as lines changed or reverted soon after
  being written. GitClear defines it as lines "reverted or updated less than two weeks after being
  written" and reports it roughly doubling (about 3% to about 6%) between 2021 and 2024, a period of
  AI-assistant uptake; the study is observational and does not label AI-written lines
  *(unverified)*. Nagappan and Ball (2005) found relative churn (normalised by size and time)
  predicted defect density far better than absolute churn *(unverified)*. For items, revision and
  deletion counts per item can be compared by the mode in force when the item was written; the mode
  is usually chosen by how hard the item is, so the comparison is confounded.

## 5. Design options for spottor (unranked, no recommendation)

- **A. Read Claude Code transcripts on demand.** No new data; covers human and agent time. The
  format is undocumented and may change; only on this machine; deleted after a while; ties spottor
  to one agent tool.
- **B. Read Claude Code OpenTelemetry.** Documented metric for active time, split user/cli. Needs a
  collector to be set up; "active" is defined by Claude Code, not by spottor.
- **C. spottor's own event log, committed in the repo** (for example one JSON-lines file, or a
  history inside each item). Travels with the spec and is reviewable; merge conflicts and growth;
  timestamps of when people work become public to anyone with the repo.
- **D. The same log, not committed** (in `.git/`, or in the user's data directory). Private and
  conflict-free; lost on a fresh clone and not shared with other people or containers.
- **E. Git history only.** Item created, changed, settled from commit times. No new data; commit
  time is not work time; rewritten by rebase and squash.
- **F. Explicit start/stop per item.** Exact attribution; one more thing to remember, and people
  forget to stop. An idle prompt (Toggl) reduces but does not remove this.
- **G. Agent records items per turn** (a hook or spottor command notes which item ids a turn read or
  wrote). Automatic; human time between turns must still be split among the items of the turns
  around it.
- **H. Input-device focus signal** (ActivityWatch-style AFK). Separates away from present at the
  keyboard; runs on the host, not in the container; cannot see reading or which session is watched.
- **What the tool could compute from any of these:** cycle-time percentiles per item kind (time to
  settle a need, time to implement a requirement); an SLE-like percentile for flagging items to
  split; Monte Carlo forecasts from throughput, with a minimum sample count before showing one;
  active and engaged time under a stated threshold, shown with its sensitivity; churn and deletion
  counts per item grouped by autonomy mode. Each can be shown only to the user, or written into the
  spec.

## Sources

- https://wakatime.com/faq
- https://docs.activitywatch.net/en/latest/configuration.html
- https://docs.activitywatch.net/en/latest/faq.html
- https://help.rescuetime.com/article/245-how-rescuetime-works
- https://help.rescuetime.com/article/456-managing-your-activities-categories-and-productivity-levels
- https://docs.toggl.com/toggl-2-0-desktop-app
- https://github.com/kimmobrunfeldt/git-hours
- https://code.claude.com/docs/en/monitoring-usage
- https://thomas-zimmermann.com/publications/files/meyer-cscw-2018.pdf (Meyer et al., not read)
- https://github.com/HASEL-UZH/PersonalAnalytics
- https://dora.dev/guides/dora-metrics/
- https://blog.planview.com/flow-efficiency/
- https://www.scrum.org/resources/blog/flow-efficiency-hidden-metric-exposing-your-product-bottlenecks
- https://queue.acm.org/detail.cfm?id=3454124 (SPACE, returned 403)
- https://people.uncw.edu/vetterr/classes/csc550-spring2023/The%20SPACE%20of%20Developer%20Productivity.pdf
- https://ideas.repec.org/a/eee/jobhdp/v109y2009i2p168-181.html (Leroy 2009)
- https://dl.acm.org/doi/10.1145/1357054.1357072 (Mark et al. 2008)
- https://link.springer.com/article/10.1007/s11219-010-9104-9 (Parnin and Rugaber 2011, not read)
- https://www.joelonsoftware.com/2007/10/26/evidence-based-scheduling/
- https://slideshare.net/FocusedObjective/i-love-the-smell-of-data-in-the-morning-getting-started-with-data-science-troy-magennis
- https://www.rpherbig.com/2021/05/25/forecasting-my-process.html
- https://www.prokanban.org/blog/https-prokanban-org-blog-the-kanban-pocket-guide-chapter-2-the-service-level-expectation
- https://kanbanguides.org/open-guide-to-kanban/2025.7/pdf/open-guide-to-kanban.en.pdf (not read)
- https://www.slideshare.net/duartevasco/no-estimates-a-controversial-way-to-improve-estimation-with-resultshandouts
- https://en.wikipedia.org/wiki/Reference_class_forecasting
- https://github.com/pmdartus/rule-of-five (Hubbard's rule of five)
- https://metr.org/blog/2025-07-10-early-2025-ai-experienced-os-dev-study/
- https://en.wikipedia.org/wiki/Goodhart%27s_law
- https://www.gitclear.com/coding_on_copilot_data_shows_ais_downward_pressure_on_code_quality
- https://www.semanticscholar.org/paper/Use-of-relative-code-churn-measures-to-predict-Nagappan-Ball/b65c215021f062ad66e1c5080d762f589b0dbbf4
- https://www.researchgate.net/publication/332380784_How_many_words_do_we_read_per_minute_A_review_and_meta-analysis_of_reading_rate
- https://virtualspeech.com/blog/average-speaking-rate-words-per-minute
