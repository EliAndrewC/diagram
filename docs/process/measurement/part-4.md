# How the project measures its own work - part 4 of 4

Part 4 of [measurement.md](../measurement.md), which lists every part; the end of section 6, moved here when part 2 passed the 20,000-byte bar, and its reports from Tokens, turns and tool calls on, moved when part 2 neared it again (500 T10).

## 6. The reports, continued

**Tokens, turns and tool calls**

| report | the question it answers | code |
|---|---|---|
| `make agent-census` | what each subagent check has cost, by agent type and model, from the session transcripts | `rust/gate/crates/trials/src/record/agent_census.rs` |
| `make review-cost` | one finished review agent's wall time and tokens, the review ledger's cost cells | `rust/gate/crates/review_ledger/src/reviews/ledger.rs` |
| `make subagent-cache` | what subagents write to the prompt cache fresh, per agent type, and the repeated text in their bundles | `rust/gate/crates/trials/src/measure/subagent_cache.rs` |
| `make wave-report` | a workflow wave's cost (each agent's first-request cache read and write, the main session's wakes) against the last hand-launched wave | `rust/gate/crates/measure_session/src/measure/wave_report.rs` |
| `make hook-output` | a session's hook-output firings and bytes per window: the notes added to prompts and the Stop holds (each an extra turn) | `rust/gate/crates/measure_session/src/measure/hook_output.rs` |
| `make spent` | a pass's spent tokens, checked against its token budget: its transcripts' assistant records folded by message id, input, cache creation, cache read and output summed, one JSON line; `TASK="<feature> T<n>"` finds a conversion's own and prints its tables | `rust/gate/crates/measure_time/src/measure/spent.rs` |
| `make prompt-head` | a transcript's path and its task's first two lines, past the workflow harness's frame (495 T51) | `rust/gate/crates/measure_time/src/measure/prompt_head.rs` |
| `make reads` | the bytes builders' tool calls return from named files, by day; with `RANK=1`, every transcript's reads of every `.md` file ranked by token cost | `rust/gate/crates/measure_session/src/measure/reads.rs` |
| `make builder-turns` | where a fix builder's turns go, at the mean, small tasks beside all: before the first edit, to the first `make decide`, to the last hand-in and after it, and the calls our own tools refused | `rust/gate/crates/measure_session/src/measure/builder_turns.rs` |
| `make standard-change` | the standard 4-line change built by real builders (`RUNS=<n>` starts them): each step's seconds from the tree's taking to `staging`, each run, the middle one and the spread; `TASKS=` the same of any finished standalone tasks | `rust/gate/crates/measure_session/src/measure/standard_change.rs` |
| `make tool-yield` | every tool of the project (guard, check, target, review, step): how often it runs, how often it changed something, its likely misfires | `rust/gate/crates/measure_session/src/measure/tool_yield.rs` |
| `make guard-log` | the guard firings, listed and filtered | `rust/gate/crates/measure_session/src/measure/guard_log.rs` |
| `make call-cost` | what the shipped guard spends on one ordinary tool call, in millions of instructions, so that load does not move it; and what share of the last two hours' calls read no task start again (S2299) | `docs/process/STOP_HOOKS_TIME_BUDGET/measurements/call-instructions.sh`, `docs/process/STOP_HOOKS_TIME_BUDGET/measurements/kept-share.sh` |
| `make watchdog-report` | does the coordinator watchdog wake the session when it should: the share of its wakes the session acted on within `LANE_WATCHDOG_ACT_S` (an owed item closed, a builder briefed, a filing, or the owed dispatch made), by condition (477 T398) | `rust/gate/crates/lane_watch/src/watchdog/judge.rs` |
| `make session-turns` | the coordinating session's turns, a row a day: what started each, the tokens read, and the words and lines written to the GM in turns they did not start | `rust/gate/crates/lane_watch/src/turns.rs` |
| `make screen-turns` | how many turns an hour that the GM did not start drew a line on their screen, the number of the complaint that the session is chatty (S1842) | `rust/gate/crates/lane_watch/src/turns/screen.rs` |
| `make screen-drawn` | how many things an hour were drawn on the GM's screen that they did not ask for, news too: notices, Stop hook labels, lines of text, tool calls and a hook's own lines (S1877) | `rust/gate/crates/lane_watch/src/turns/drawn.rs` |
| `make passed-over` | how often a task was started while a weightier one stood free in the queue: each one passed over, and the percent of the starts (S2455) | `rust/gate/crates/lane_watch/src/passed_over.rs` |
| `make builder-steps-cost DAY=` | what did each step every builder pays for take on a day, all builders together, against what its row states (516 T08) | `rust/gate/crates/checks/src/checks/builder_steps/cost.rs` |
| `make work-price` | what has each priced feature spent of the week, with what came of it, beside its price and the share of its work done (S2865) | `rust/gate/crates/lane_dispatch/src/dispatch/run/priced.rs` |
| `make restart-reviews` | does the restart reviewer stop the right tasks: how many reviews of a run-list task's restart gave each verdict, how many the session overrode, and each one's reasons (489 T98) | `rust/gate/crates/lane_dispatch/src/dispatch/run/restart/over.rs` |
| `make audit` | how the gate has actually been used: every gate run and bypass, the guard firings with their escape rates, the claimed feature numbers | `rust/gate/crates/measure/src/measure/audit.rs` |

**Reviews and fixes**

| report | the question it answers | code |
|---|---|---|
| `make review-census` | is each review check pulling its weight: the review ledger's totals by check | `rust/gate/crates/review_ledger/src/reviews/census.rs` |
| `make review-yield` | each review check's passes, findings acted on, dismissed or deferred, findings its author missed, hours and tokens | `rust/gate/crates/measure_session/src/measure/review_yield.rs` |
| `make reviewer-calibration` | each reviewer's calibration, one measure for every reviewer: runs, pass rate, wording-only fixes, capped rounds | `rust/gate/crates/review_ledger/src/reviews/calibration.rs` |
| `make tier-findings` | the tier review's findings a class at a time, and how many a dependent had to change for | `rust/gate/crates/measure/src/measure/tier_findings.rs` |
| `make bug-origins` | which commit brought each bug that was mended, and whether that change had a plan review: a small file a mend, caught up from the last run (`SINCE=<day>` the first time) | `rust/gate/crates/measure/src/measure/bug_origins.rs` |
| `make pre-review-figures` | the builder pre-review trial's five figures over a window: follow-up tasks filed and tier-review findings a landed change, changes reaching main an hour, builder wall minutes and tokens a task | `rust/gate/crates/measure_session/src/measure/pre_review.rs` |
| `make fix-yield` | is each tooling fix doing anything: its tools' uses, interventions and likely misfires since the fix was made, read as too new to say, doing something, no outcome record, record too new, or doing nothing | `rust/gate/crates/measure_session/src/measure/fix_yield.rs` |
| `make process-looks` | did a process change do what it was for: each look's figures run when it is due and recorded in its decision's `measurements/looks.jsonl`; `COUNT=1` prints the looks on record (529 T06) | `rust/gate/crates/process_checks/src/checks/process_idents/looks.rs` |
| `make process-changes` | how the changes to our process went: how many answered the six questions, how many were tried again and why, what the questions cost, and what the plan reviewer's blocks on the rule were worth (529 T15) | `rust/gate/crates/measure/src/measure/process_changes.rs` |
| `make past-cases` | whether the changes to a process rule say how many past cases they would have caught: how many say nothing, the percent refused for it twice, and how many give counts (S2302) | `rust/gate/crates/process_checks/src/checks/process_idents/past_cases.rs` |
| `make speed-aims COUNT=1` | whether the sums of the speed-ups hold: the percent nobody but the author judged, how many passed ones a second reader refused, the percent refused more than once, and how many were judged (S2303) | `rust/gate/crates/plan/src/plan/speed_aims.rs` |
| `make trials`, `make trial-figures`, `make trial-look` | did a setting's new value do what it was set for: its figures of the hours before and after, judged by the setting's sheet (529 T11) | `rust/gate/crates/trials/src/measure/setting_trials.rs` |
| `make settled` | what trials and measurements have settled already, and which answers are owed again since their figures moved (S2518) | `rust/gate/crates/trials/src/measure/setting_trials/settled.rs` |
| `make complaints` | the GM's complaints, each with the numbers it is judged by and what makes it up (S1842) | `rust/guard/questions/src/guards/escalation_hooks/complaint.rs` |
| `make filing-labels` | how rightly new tasks are typed: a sample typed again by a reader who sees no label, and the shares that differ (S1711) | `rust/gate/crates/measure_where/src/measure/filing_labels.rs`; the looks kept, `rust/gate/crates/measure_where/src/measure/filing_look.rs` |
| `make open-tasks` | how many tasks are open, and for each category on hold how many wait, why and what lifts it (S1565) | `rust/gate/crates/task_brief/src/pool_hold/category.rs` |

**Builds, tests, memory and the machine**

| report | the question it answers | code |
|---|---|---|
| `make pace` (kept only as the runner starts it, by `KEEP=1`), `make pace-report`, `make pace-answered` | what each finished task compiled, waited and turned beyond what its own change needed, with promotion's minutes, each figure held to its limit; how long promotion stood in the day before and what its snapshots were red in (S2465); the last looks and what was answered to them (S1927) | `rust/gate/crates/pace/src/pace.rs` |
| `make slow-run` | why a flagged slow run was slow: a figure for each question of `docs/process/question-lists/slow-run.md` (S1639) | `rust/gate/crates/lane_watch/src/watchdog/flag/figures.rs` |
| `make test-times` | each test of a crate timed alone, those over a tenth of a second listed; with `GIT=1`, a crate's modules with more than 5 tests that start the real git (S2428) | `rust/gate/crates/rustc/src/rustc/times.rs` |
| `make split-count` | how many tracked files are the factory's, the map project's and the project settings, by the lists of `.settings/split/`, and how many are unplaced (F532); `TIES=one-project`: the places in factory code that take it there is one project | `rust/gate/crates/split/src/count.rs` |
| `make test-starts` | the most real git processes that the tests of three mended crates started in one run of the last three days, and their mean seconds at promotion (S2301, S2313) | `rust/gate/crates/pace/src/pace/starts.rs` |
| `make crate-users` | how many crates are built on each crate named, by their libraries or their tests, at HEAD: those compiled again at its every edit (S2393) | `rust/gate/crates/pace/src/pace/crates.rs` |
| `make cover-builds` | the workspace coverage builds of a window, each with its wall time, peak memory and tree, and the kills | `rust/gate/crates/measure_lane/src/measure/cover_builds.rs` |
| `make tool-builds` | the builder trees' tool builds of a window and their slot waits by binary and make, the paperwork and `karo-rust` builds (rows D and E) classed by the task's edited crates, why each build with only a built-on crate edited found no kept build, and the kept-build runs the transcripts carry (499 T79) | `rust/gate/crates/measure_lane/src/measure/tool_builds.rs` |
| `make slot-tell` | the slot telling of the pool trees' one-crate builds and checks over a window, by telling and crates compiled with their slot-wait minutes, the told-wide-compiled-one by the reasons the `wide` field names; `REPLAY=1` the telling replayed from each tree's reflog, as told before 497 T46 and by its rule (499 T46) | `rust/gate/crates/measure_lane/src/measure/slot_tell.rs` |
| `make holder-peaks` | each build-slot holder kind's memory over its base, read alone, beside no other wide holder, and as an upper bound | `rust/gate/crates/measure_lane/src/measure/holders.rs` |
| `make census` | a live census of every compiler process for some seconds: each one's tree, profile, crate, build slot and origin | `rust/gate/crates/measure_lane/src/measure/census.rs` |
| `make sampler`, `make sampler-start`, `make sampler-stop` | the one memory and load sampler: its state, start it (a JSON line every ten seconds into `<git common dir>/karo-events/samples/`), stop it | `rust/gate/crates/measure_sampler/src/measure/sampler.rs` |
| `make sampler-report` | the samples of a window as a table, a row for each count of pool trees held: memory, stalls, load, compilers, OOM kills; beneath it the processor's speed, temperature, power limit and throttled time | `rust/gate/crates/measure_sampler/src/measure/sampler.rs` (its `report`, `rust/gate/crates/measure_sampler/src/measure/sampler/report.rs`) |
| `make callgrind` | a gate tool under valgrind's callgrind at a given commit: its total instructions | `scripts/gates/callgrind.sh` |

**The engine's counted work and the maps**

| report | the question it answers | code |
|---|---|---|
| `make work-budget` | the counted work of the reference hamlet per stage against its budget at 10, 20, 40 and 80 households | `rust/maps/measures/src/measure/work_budget.rs` |
| `make work-budget-review` | the push's ratchet: every accepted stage held to its accepted figure and to twice its budget | `rust/maps/measures/src/measure/work_budget_review.rs` |
| `make budget-sheets` | a building-plan stage's counted operations against its per-sheet budget, and those past twice it | `rust/maps/measures/src/measure/budget_change.rs`, its `sheets` |
| `make fresh-tally` | seeds nobody has used: the failed share, by settlement form and by cause | `rust/maps/measures/src/measure/fresh_tally.rs` |
| `make maps-moved` | which live maps' drawings moved against HEAD's, else NOT COMPARED with why | `rust/maps/measures/src/measure/maps_moved.rs` |

**The docs tree**

| report | the question it answers | code |
|---|---|---|
| `make docs-audit` | is each `docs/` path still live: one keep or delete verdict a path (a measurement unit or process ident folder as one), with its evidence - code, the Makefile, an agent, a reviewed doc or an open task's line naming it; a closed task's files, `.tooling/logs/` and saved measurements are history | `rust/gate/crates/measure/src/measure/docs_audit.rs` |

The report that re-runs recorded measurements, the targets that measure only beside their own work, and the helpers the reports share, are in [part-4.md](part-4.md).

**Re-running recorded measurements**

| report | the question it answers | code |
|---|---|---|
| `make figures` | re-run every recorded measurement (each feature's `measurements.json`) and report what moved: a moved count fails, a timing only reported | `rust/gate/crates/measure_time/src/measure/figures.rs` |

**Splitting a crate**

| report | the question it answers | code |
|---|---|---|
| `make crate-split-build` | what splitting a crate buys in compile memory and time: each workspace rustc's peak memory and wall, warm, clean and after one body edit, pass by pass | `rust/gate/crates/measure_lane/src/measure/crate_split.rs` `rust/gate/crates/measure_lane/src/measure/crate_split/build.rs` |
| `make crate-split-report` | the same table again from a build's work directory's logs | `rust/gate/crates/measure_lane/src/measure/crate_split/build.rs` |
| `make crate-split-replay` | what each past commit to a crate compiles before and after its split: the crates holding its files and every crate built on them, their mean count and lines | `rust/gate/crates/measure_lane/src/measure/crate_split/replay.rs` |

`make figures` re-runs, among others, two commands no target runs directly: `karo-gate measure push-check-times` (each of the push's
checks timed, `rust/gate/crates/measure/src/measure/push_check_times.rs`) and `karo-gate measure spec <feature> <name>` (the past
features' ported measurement scripts, `rust/gate/crates/measure/src/measure/spec.rs`).

**Targets that call a measurement only beside their own work.** Each of these acts first; the measurement is a side line:

- `make done` (the whole gate, tier 3): records the run's host snapshot, failures and phases (`karo-gate measure runstats`,
  `rust/gate/crates/measure/src/measure/runstats.rs`) and holds the run to its runtime ratchet, the median of its recorded green runs
  (`karo-gate measure gatecost`, `rust/gate/crates/measure/src/measure/gatecost.rs`, and `measure ratchet`,
  `rust/gate/crates/tree/src/measure/ratchet.rs`).
- `make quick`: holds a run that built no tool to its ceiling, net of the host's load (`measure ratchet`, the same file).
- `make help`: lists every target, then prints `make done`'s median time over its recent recorded runs (`measure gatecost`).
- `make map`: draws one pool map, then says whether its drawing moved (`measure maps-moved`).
- `make hooks-test`: runs every hook suite and writes one Phase line a suite (`measure event-log phase`).
- `make events-refile`: rewrites the event logs, re-filing the lines written before 451 T26 under the feature of their task, and
  prints its counts.
- `make coordinator-handover`: in section 6's first table ([part-2.md](part-2.md)).

`make step-back` writes the round arbiter's step-back bundle, the hour's time, dispatches, refusals and fix yields
(`rust/gate/crates/measure_session/src/measure/stepback_bundle.rs`).

`make work-budget-bundle` writes what the `work-budget` agent judges a stage's budget from
(`rust/maps/measures/src/measure/work_budget_bundle.rs`).

**Measurements no target runs**, each asked as `karo-gate measure <name>`, all of what a review check costs:

- `model-trial`: a review check run again on another model against a recorded run, its reply and its cost beside the old one's
  (`rust/gate/crates/trials/src/measure/model_trial.rs`).
- `popup-rounds`: how many rounds a clone's pop-up checks took, from its dispatch records
  (`rust/maps/measures/src/measure/popup_rounds.rs`).
- `depiction-replay`: how many past pop-up edits owed the `modal-depiction` check under its present rule and the one before
  (`rust/maps/measures/src/measure/depiction_replay.rs`).

**Helpers the reports share** (no command of their own): `rust/gate/crates/measure_where/src/measure/events.rs` (the event log for
a feature, the one log in the git common directory that every tree writes to, and any transcript, deduplicated and in time
order), `rust/gate/crates/measure_where/src/measure/lean.rs` (reads a few fields of a JSON line without building the whole value, for
transcripts and event logs), `rust/gate/crates/measure_where/src/measure/task_phases.rs` (tells the session's
tool calls from its subagents', for `make feature-report` and `make where-time`), and
`rust/gate/crates/measure_where/src/measure/regressions.rs` (the regression rate: tasks filed with `REGRESSES=` per task landed, for
`make task-time` and `make feature-report`). `rust/gate/crates/measure_where/src/measure/shared.rs` holds what the task times share with
the other reports: the categories, the pool's holds, the ticks, the `SINCE=last` marker and the samples' files.
`rust/gate/crates/measure_where/src/measure/spec_figures.rs` finds a past feature's file and writes its figures beside the command that takes
them again, for the `measure spec` commands.
`rust/gate/crates/core/src/measure/tool_inventory.rs` lists the project's tools from the code (guards, checks, targets, steps), for
`make tool-yield` and `make fix-yield`.
