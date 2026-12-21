# How the project measures its own work - part 2 of 4

Part 2 of [measurement.md](../measurement.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T33).

## 5. How the data is captured

Nothing is remembered; four sources are written as the work happens, and every report reads them after the fact.

**The hook event log.** The guard's `event-log-hooks` (`rust/guard/shared/queue/src/guards/event_log_hooks.rs`) writes ONE JSON line a
hook event (`PreToolUse`, `PostToolUse`, `PostToolUseFailure`, `SubagentStart`, `SubagentStop`, `UserPromptSubmit`, `Stop`; `ev`
is the payload's own event name) to
`<git common dir>/l7r-events/<feature dir>.jsonl` (`_unassigned.jsonl` with no feature). It never refuses and never prints: a hook on
every tool call must not be able to stop one. The GM's reason for it (2026-10-10, quoted in that module), `specs/375-enforced-wave-process/request.md`, "Feature 375 - the GM's request". A line's fields, where they apply:

| field | holds |
|---|---|
| `t` | the time, UTC |
| `sid` | the session id (a builder's lines carry its parent session's) |
| `ev` | the hook event |
| `tool`, `id` | the tool and its `tool_use_id`, pairing a `PreToolUse` with its `PostToolUse` |
| `ms` | a `PostToolUse`'s duration |
| `cat` | the category (a Bash call's by `BUCKETS`) |
| `make`, `makes` | a Bash call's first make target, and every target where it runs more than one |
| `task` | the task the line belongs to (named by the command, else the dispatch's brief, else the session's `make task-start` mark) |
| `fallback` | the line's feature came only from the session, nothing on the line naming one |
| `by` | the subagent whose tool call it is |
| `agent`, `aid`, `manifest`, `unit`, `waiver` | a dispatched agent's type, id, the bundle its prompt names, its unit, a round on the GM's waiver |
| `gm` | a prompt the GM typed, not a notification |
| `verdict` | a returned agent's verdict word, or `clean` / `findings` |
| `blocks` | the `Blocks:` clue (section 3) |
| `bg` | a backgrounded call's run id |
| `inflight` | on a `Stop` or `SubagentStop`: the background runs still in flight |
| `tok`, `ctx` | on a `SubagentStop`: the agent's tokens and its last call's context |
| `path`, `old`, `new`, `heading` | an edit's path, digests of its old and new strings, and `heading` true where the new string is a heading alone |

Two line kinds are no hook event's own: **`BgEnd`**, a background shell's end (its `status`, `exit`, start `t0`, and its launch's
`make`, `cat` and `task`), written when the main session is notified the run finished; and **`Phase`**, below. The model's own time is
the gap from one `PostToolUse` to the next `PreToolUse`. The command `l7r-gate measure event-log`
(`rust/gate/crates/measure_session/src/measure/event_log.rs`) is the hook's entry point (`hook`), prints a transcript as the same events
(`from-transcript`), re-files old lines (`refile`, `make events-refile`) and writes Phase lines (`phase`).

**Phase lines, written by make recipes.** A long target times its own steps and writes them through
`l7r-gate measure event-log phase --root <tree> --src <tool> [--make <target>] [--task <T>] [--nested] <step>:<t0>:<t1>:<code>...`
(`event_log/phase.rs`). Each `Phase` line holds its `src`, `step`, start `t0`, end `t1`, exit `code`, `make` target, `task`, and where
they apply `nested` (a span its holder's own step already holds, so never counted twice), `findings` and `crates`. The checks'
wrapper, `make land`, `make hooks-test` (one line a hook suite) and other recipes write them. A second writer, the guard's
`wake-calls-hooks` (`rust/guard/session/src/guards/wake_calls_hooks.rs`), writes one `coordinator-wake` Phase line at each main-session
wake's end, with the wake's kind and its `turns` and `calls`, read by `task_time/wakes.rs`.

**Transcripts.** Claude Code writes every session's transcript (`~/.claude/projects/<project>/<session>.jsonl`) and every subagent's
(`<session>/subagents/agent-<id>.jsonl`, with `agent-<id>.meta.json` naming its type). They hold each model call's message id, model,
time and usage, the one source of **tokens** and of **model calls**; the readers read them back after the fact, so no new writer is
needed (`task_time/turns.rs`, `where_time/columns/spent.rs`).

**The records and git.** The gate's run log (`<git common dir>/l7r-records/run-log/`: every gate run with its elapsed seconds, scope,
result and commit) and bypass log; the guard log (`~/.claude/guard-log/`, every block, rewrite, reminder and escape of every guard);
the review ledger (`docs/records/review-ledger/`, each review's cost cells); the lane's log (`<git common dir>/l7r-lane/`); the pool's log
(`<git common dir>/builder-pool.log`); the memory and load sampler's samples (`<git common dir>/l7r-events/samples/`); and git
itself, for when a task's box was ticked and what a landing carried.

**The usage log.** `<git common dir>/l7r-events/usage/usage.jsonl`, never committed. Its lines, written by rule and by no agent
(`rust/gate/crates/measure_time/src/measure/usage_log.rs`, whose header defines each field):

- a line for each finished task, written by `make builder-done`: the weekly usage percentage, when its week resets, when it was
  read, the account (its name and 8 characters of its id), the task's whole turns and tokens, and what they went on - a part for
  each agent that worked on it, the turns and tokens by activity (the table below), and the minutes by `make task-time`'s
  categories, which with `unattributed` sum to the wall time;
- an `after` line for the work done since a task's line (its builder's report, a close-out and its steps), written by the sampler
  once the task's transcripts have stood still for ten minutes. It holds that work alone, so a task's whole is its last line
  without `after` plus the `after` lines that follow it. A repair or a fix round is a task of its own, its `for` naming the tasks
  it mended;
- a line without a task, from the sampler, each time the percentage moves;
- a line for each finished hour, from the sampler ten minutes past its end: its turns and tokens by kind, by model and by source -
  the coordinating session, the builders, the subagents, the close-outs, and `other`, a session that is none of them
  (`usage_log/sources.rs`). It is the one record of the coordinating session's tokens, which no task's line holds;
- a `filled` line, written later by `make usage-fill` from the transcripts that still stand (Claude Code keeps them 10 days). It
  stands in place of the line with the same task and `utc`, where there is one.

What could not be read is `unknown`. The minutes here are booked once each, where `make task-time`'s may overlap, so the two reports'
minutes for a task differ.

**What a turn was for.** Each model turn is put in one class by its tool calls alone (`usage_log/activity.rs`, changed with this
table). A turn that answers a refused or failed call is `after a refusal or a red`, whatever it does. Any other is the first class
below that one of its calls falls in; a turn of no call is `words alone`.

| class | a tool call that puts a turn in it |
|---|---|
| `hand-in` | `make builder-done` |
| `review` | an agent started or written to; a `make` target of the review kind, `make wait-reply`, `make guard-messages` |
| `filing` | a `make` target of the feature-step kind (`make task-add` and its kin); a report or a handoff written |
| `builds and tests` | a test, gate or landing target, a first-tier check, a map's, `cargo` called directly, a wait on a process (`tail --pid`) |
| `editing` | a file edited or written, by the tools or by a command that writes one (`sed -i`, a heredoc, a patch) |
| `reading` | every other call |


## 6. The reports

One line each on the question it answers, from its help line (`make help`) and its module's doc. The text
says so where writing is the target's work (`make coordinator-handover`, `make sampler-start`, `make step-back`); a few others
write only on an option: `make task-time SINCE=last` marks where its report ended, `make feature-report WRITE=1` writes the report
to a file, `make agent-census OUT=` writes JSON and `turn-time --record` records its figure. Paths of the measure crate's modules
are given whole; the reference table gives their tests.

**Time and blocking**

| report | the question it answers | code |
|---|---|---|
| `make task-time` | THE TASK TIME BREAKDOWN: for each task landed in the window, across features, where its time went by category and by make target or program, in minutes and blocking minutes, each as a share of the task and of the window; the landings' side apart; turns and tokens per task by model | `rust/gate/crates/measure_time/src/measure/task_time.rs` |
| `make task-progress` | the tasks in flight NOW: each pool tree's builders with task, minutes since dispatch, context against the cap, the open step and minutes so far by category; machine minutes, no blocking | `rust/gate/crates/measure_time/src/measure/task_time/progress.rs` |
| `make task-time-turns-and-tokens` | what each task done on develop in the window took in time, tokens and turns, and what used the week: the window's tokens weighted by price, by the hour and by source, beside the weekly percentage | `rust/gate/crates/measure_time/src/measure/usage_log/report.rs` |
| `make usage-fill` | none: it writes the usage log's missing lines from the transcripts that still stand, each marked `filled`, and names the tasks briefed with no finished hand-in | `rust/gate/crates/measure_time/src/measure/usage_log/after.rs` |
| `make measure-compare` | two windows of the task time breakdown side by side: tasks landed per pool tree-hour, each side's minutes and blocking, the cross-blocking, each side's blocking by category | `rust/gate/crates/measure_time/src/measure/task_time/compare.rs` |
| `make where-time` | where one feature's time went, by task and bucket, with each agent's minutes and tokens; `BY=tick` books each tick-to-tick window instead | `rust/gate/crates/measure_time/src/measure/where_time.rs` |
| `make feature-report` | where a feature's time and dispatches went, as a table from the event log, the run log and git, with its review rounds and its regression rate | `rust/gate/crates/measure_time/src/measure/feature_report.rs` |
| `l7r-gate measure turn-time <transcript> [--record <measurements.json> --key <key>]` | how long the model takes per turn against the context it reads: a least-squares fit of seconds on context and output size, and how much of the model time the context explains (no make target runs it; the subcommand is kept as the command it was) | `rust/gate/crates/measure_session/src/measure/turn_time.rs` |
| `make tree-idle` | each builder tree's busy and idle minutes over a window, the idle classed by what the main session was doing | `rust/gate/crates/measure_lane/src/measure/tree_idle.rs` |
| `make pool-count` | the builders' trees held against the builder count, replayed from the pool's log | `rust/gate/crates/measure_lane/src/measure/pool_count.rs` |
| `make tier-counts` | the same counts under both settings of the hand-in-base knob (where a builder's commit is applied): hand-in to develop, develop to main, hand-in to main, conflicts, the minutes main waited behind a hold, trees held and load | `rust/gate/crates/measure_lane/src/measure/tier_counts.rs` |
| `make check-changes` | staging's changes per correctness-tier snapshot by kind (hand-in, merge, refs.json, revert, other) and the tier minutes each kind cost, the no-hand-in snapshots, each bisection against its bound | `rust/gate/crates/measure_lane/src/measure/check_changes.rs` |
| `make fixup-builders` | each lane fix-up builder in the window: its briefed, dispatched and fixed times and its make runs | `rust/gate/crates/measure_lane/src/measure/fixup_builders.rs` |
| `make fixup-prewarm` | each lane fix-up and its pre-warm: which coverage builds the pre-warm moved and what its builder's runs then cost | `rust/gate/crates/measure_lane/src/measure/fixup_prewarm.rs` |
| `make fixup-reruns` | the partial re-run's table, one lane batch with a fix-up at a time: the red attempt's and the re-run's minutes | `rust/gate/crates/measure_lane/src/measure/fixup_reruns.rs` |
| `make coordinator-handover` | writes the coordinating session's state, run by hand (owed items, builders in flight, the lane, the GM's last words) to `<git common dir>/l7r-handover/` | `rust/gate/crates/measure_session/src/measure/handover.rs` |

**Tokens, turns and tool calls**

| report | the question it answers | code |
|---|---|---|
| `make agent-census` | what each subagent check has cost, by agent type and model, from the session transcripts | `rust/gate/crates/trials/src/record/agent_census.rs` |
| `make review-cost` | one finished review agent's wall time and tokens, the review ledger's cost cells | `rust/gate/crates/reviews/src/reviews/ledger.rs` |
| `make subagent-cache` | what subagents write to the prompt cache fresh, per agent type, and the repeated text in their bundles | `rust/gate/crates/trials/src/measure/subagent_cache.rs` |
| `make wave-report` | a workflow wave's cost (each agent's first-request cache read and write, the main session's wakes) against the last hand-launched wave | `rust/gate/crates/measure_session/src/measure/wave_report.rs` |
| `make hook-output` | a session's hook-output firings and bytes per window: the notes added to prompts and the Stop holds (each an extra turn) | `rust/gate/crates/measure_session/src/measure/hook_output.rs` |
| `make spent` | a pass's spent tokens, checked against its token budget: its transcripts' assistant records folded by message id, input, cache creation, cache read and output summed, one JSON line | `rust/gate/crates/measure_time/src/measure/spent.rs` |
| `make prompt-head` | a transcript's path and its task's first two lines, past the workflow harness's frame (495 T51) | `rust/gate/crates/measure_time/src/measure/prompt_head.rs` |
| `make reads` | the bytes builders' tool calls return from named files, by day; with `RANK=1`, every transcript's reads of every `.md` file ranked by token cost | `rust/gate/crates/measure_session/src/measure/reads.rs` |
| `make tool-yield` | every tool of the project (guard, check, target, review, step): how often it runs, how often it changed something, its likely misfires | `rust/gate/crates/measure_session/src/measure/tool_yield.rs` |
| `make guard-log` | the guard firings, listed and filtered | `rust/gate/crates/measure_session/src/measure/guard_log.rs` |
| `make watchdog-report` | does the coordinator watchdog wake the session when it should: the share of its wakes the session acted on within `LANE_WATCHDOG_ACT_S` (an owed item closed, a builder briefed, a filing, or the owed dispatch made), by condition (477 T398) | `rust/gate/crates/lane_watch/src/watchdog/judge.rs` |
| `make restart-reviews` | does the restart reviewer stop the right tasks: how many reviews of a run-list task's restart gave each verdict, how many the session overrode, and each one's reasons (489 T98) | `rust/gate/crates/lane_dispatch/src/dispatch/run/restart/over.rs` |
| `make audit` | how the gate has actually been used: every gate run and bypass, the guard firings with their escape rates, the claimed feature numbers | `rust/gate/crates/measure/src/measure/audit.rs` |

**Reviews and fixes**

| report | the question it answers | code |
|---|---|---|
| `make review-census` | is each review check pulling its weight: the review ledger's totals by check | `rust/gate/crates/reviews/src/reviews/census.rs` |
| `make review-yield` | each review check's passes, findings acted on, dismissed or deferred, findings its author missed, hours and tokens | `rust/gate/crates/measure_session/src/measure/review_yield.rs` |
| `make reviewer-calibration` | each reviewer's calibration, one measure for every reviewer: runs, pass rate, wording-only fixes, capped rounds | `rust/gate/crates/reviews/src/reviews/calibration.rs` |
| `make tier-findings` | the tier review's findings a class at a time, and how many a dependent had to change for | `rust/gate/crates/measure/src/measure/tier_findings.rs` |
| `make pre-review-figures` | the builder pre-review trial's five figures over a window: follow-up tasks filed and tier-review findings a landed change, changes reaching main an hour, builder wall minutes and tokens a task | `rust/gate/crates/measure_session/src/measure/pre_review.rs` |
| `make fix-yield` | is each tooling fix doing anything: its tools' uses, interventions and likely misfires since the fix was made, read as too new to say, doing something, no outcome record, record too new, or doing nothing | `rust/gate/crates/measure_session/src/measure/fix_yield.rs` |

**Builds, tests, memory and the machine**

| report | the question it answers | code |
|---|---|---|
| `make test-times` | each test of a crate timed alone, those over a tenth of a second listed | `rust/gate/crates/rustc/src/rustc/times.rs` |
| `make cover-builds` | the workspace coverage builds of a window, each with its wall time, peak memory and tree, and the kills | `rust/gate/crates/measure_lane/src/measure/cover_builds.rs` |
| `make holder-peaks` | each build-slot holder kind's memory over its base, read alone, beside no other wide holder, and as an upper bound | `rust/gate/crates/measure_lane/src/measure/holders.rs` |
| `make census` | a live census of every compiler process for some seconds: each one's tree, profile, crate, build slot and origin | `rust/gate/crates/measure_lane/src/measure/census.rs` |
| `make sampler`, `make sampler-start`, `make sampler-stop` | the one memory and load sampler: its state, start it (a JSON line every ten seconds into `<git common dir>/l7r-events/samples/`), stop it | `rust/gate/crates/measure_time/src/measure/sampler.rs` |
| `make sampler-report` | the samples of a window as a table, a row for each count of pool trees held: memory, stalls, load, compilers, OOM kills | `rust/gate/crates/measure_time/src/measure/sampler.rs` (its `report`, `rust/gate/crates/measure_time/src/measure/sampler/report.rs`) |
| `make callgrind` | a gate tool under valgrind's callgrind at a given commit: its total instructions | `scripts/measure/callgrind.sh` |
| `make inline-census` | every inline Python site left under the hook scripts and tests, each under a named group | `scripts/measure/inline-census.sh` |

**The engine's counted work and the maps**

| report | the question it answers | code |
|---|---|---|
| `make work-budget` | the counted work of the reference hamlet per stage against its budget at 10, 20, 40 and 80 households | `rust/gate/crates/trials/src/measure/work_budget.rs` |
| `make work-budget-review` | the push's ratchet: every accepted stage held to its accepted figure and to twice its budget | `rust/gate/crates/measure/src/measure/work_budget_review.rs` |
| `make budget-sheets` | a building-plan stage's counted operations against its per-sheet budget, and those past twice it | `rust/gate/crates/trials/src/measure/budget_change/` |
| `make fresh-tally` | seeds nobody has used: the failed share, by settlement form and by cause | `rust/gate/crates/measure_session/src/measure/fresh_tally.rs` |
| `make maps-moved` | which live maps' drawings moved against HEAD's, else NOT COMPARED with why | `rust/gate/crates/measure/src/measure/maps_moved.rs` |

**The docs tree**

| report | the question it answers | code |
|---|---|---|
| `make docs-audit` | is each `docs/` path still live: one keep or delete verdict a path (a measurement unit or process ident folder as one), with its evidence - code, the Makefile, an agent, a reviewed doc or an open task's line naming it; a closed task's files and `docs/records/` are history | `rust/gate/crates/measure/src/measure/docs_audit.rs` |

The report that re-runs recorded measurements, the targets that measure only beside their own work, and the helpers the reports share, are in [part-4.md](part-4.md).
