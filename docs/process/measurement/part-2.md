# How the project measures its own work - part 2 of 4

Part 2 of [measurement.md](../measurement.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T33).

## 5. How the data is captured

Nothing is remembered; four sources are written as the work happens, and every report reads them after the fact.

**The hook event log.** The guard's `event-log-hooks` (`rust/guard/shared/event_log/src/guards/event_log_hooks.rs`) writes ONE JSON line a
hook event (`PreToolUse`, `PostToolUse`, `PostToolUseFailure`, `SubagentStart`, `SubagentStop`, `UserPromptSubmit`, `Stop`; `ev`
is the payload's own event name) to
`<git common dir>/karo-events/<feature dir>.jsonl` (`_unassigned.jsonl` with no feature). It never refuses and never prints: a hook on
every tool call must not be able to stop one. The GM's reason for it (2026-10-10, quoted in that module), `F375/request.md`, "Feature 375 - the GM's request". A line's fields, where they apply:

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
the gap from one `PostToolUse` to the next `PreToolUse`. The command `karo-gate measure event-log`
(`rust/gate/crates/measure_session/src/measure/event_log.rs`) is the hook's entry point (`hook`), prints a transcript as the same events
(`from-transcript`), re-files old lines (`refile`, `make events-refile`) and writes Phase lines (`phase`).

**Phase lines, written by make recipes.** A long target times its own steps and writes them through
`karo-gate measure event-log phase --root <tree> --src <tool> [--make <target>] [--task <T>] [--nested] <step>:<t0>:<t1>:<code>...`
(`event_log/phase.rs`). Each `Phase` line holds its `src`, `step`, start `t0`, end `t1`, exit `code`, `make` target, `task`, and where
they apply `run` (the pid of the outermost make it ran under: steps of one run go side by side, so their minutes overlap), `nested` (a span its holder's own step already holds, so never counted twice), `findings` and `crates`. The checks'
wrapper, `make land`, `make hooks-test` (one line a hook suite) and other recipes write them. A second writer, the guard's
`wake-calls-hooks` (`rust/guard/questions/src/guards/wake_calls_hooks.rs`), writes one `coordinator-wake` Phase line at each main-session
wake's end, with the wake's kind and its `turns` and `calls`, read by `task_time/wakes.rs`.

**Transcripts.** Claude Code writes every session's transcript (`~/.claude/projects/<project>/<session>.jsonl`) and every subagent's
(`<session>/subagents/agent-<id>.jsonl`, with `agent-<id>.meta.json` naming its type). They hold each model call's message id, model,
time and usage, the one source of **tokens** and of **model calls**; the readers read them back after the fact, so no new writer is
needed (`task_time/turns.rs`, `where_time/columns/spent.rs`).

**The records and git.** The gate's run log (`<git common dir>/karo-records/run-log/`: every gate run with its elapsed seconds, scope,
result and commit) and bypass log; the guard log (`~/.claude/guard-log/`, every block, rewrite, reminder and escape of every guard);
the review ledger (`.tooling/logs/review-ledger/`, each review's cost cells); the lane's log (`<git common dir>/karo-lane/`); the pool's log
(`<git common dir>/builder-pool.log`); the memory and load sampler's samples (`<git common dir>/karo-events/samples/`); and git
itself, for when a task's box was ticked and what a landing carried.

**Who reads the run records.** `<git common dir>/karo-records/` holds six logs (2026-12-27: `find` for the files, a search of `rust/` and
`scripts/` for the readers). The first two are still written:

| log | files | newest record | read by |
|---|---|---|---|
| `bypass-log` | 6,696 | 2026-12-27 | `make audit`, `make tool-yield` |
| `run-log` | 3,419 | 2026-12-22 | `make audit`, `make feature-report`, the round arbiter's bundle, the check that a run's time is plausible, the hook on measurements |
| `cohort-log` | 860 | 2026-11-06 | `karo-gate cohort check`, the count of fresh seeds; nothing writes it now |
| `perf-log` | 1,023 | 2026-11-06 | the work-budget bundle, which opens one file, the newest call-chain report; nothing writes it now |
| `rust-gate` | 95 | 2026-11-06 | `karo-gate cohort check`; nothing writes it now |
| `idle-log` | 17 | 2026-09-04 | the hook that runs the tests in an idle session, which writes it too |

So nobody reads 1,022 files of the `perf-log`, and they could go. They are 7.7 MB outside the repository, where no search passes over
them, and `LOG_ENTRY_IN_ITS_OWN_FILE.never_edited` keeps every record: taking them out is a change of that rule. Answers RN-050.

**A script that reads git asks it once.** A script written for one measurement asks for all its objects in one `git cat-file --batch`, and
for a history in one `git log`, never one git an object. 500 objects took 1.06 s one at a time and 0.05 s together, and such scripts were
20% of all git calls in 30 minutes of 2026-12-25, one of them starting git more than 33,000 times (S1573,
`specs/open/standalone-tasks/measurements/2026-12-25/standalone-s1573-git-processes/results.md`).

<!-- PROCESS: TASK_USAGE_LOGGED -->
**The usage log.** `<git common dir>/karo-events/usage/usage.jsonl`, never committed. Its lines, written by rule and by no agent
(`rust/gate/crates/measure_usage/src/measure/usage_log.rs`, whose header defines each field):

- a line for each finished task, written by `make builder-done` with no more than the task, the time, the percentage and the account, and
  ten minutes later by the sampler, whole (`filled`, its `whole` the time it did so): the weekly usage percentage, when its week resets, when it was
  read, the account (its name and 8 characters of its id), the task's whole turns and tokens, and what they went on - a part for
  each agent that worked on it, with its own turns by activity; the turns and tokens of them all by activity (the table below); and the minutes by `make task-time`'s
  categories, `idle: between two builders` among them, which with `unattributed` sum to the wall time;
- an `after` line for the work done since a task's line (its builder's report, a close-out and its steps), written by the sampler
  once the task's transcripts have stood still for ten minutes. It holds that work alone, so a task's whole is its last line
  without `after` plus the `after` lines that follow it. A repair or a fix round is a task of its own, its `for` naming the tasks
  it mended;
- a line without a task, from the sampler, each time the percentage moves;
- a line for each finished hour, from the sampler ten minutes past its end: its turns and tokens by kind, by model and by source -
  the coordinating session, the builders, the subagents, the close-outs, and `other`, a session that is none of them
  (`usage_log/sources.rs`). It is the one record of the coordinating session's tokens, which no task's line holds;
- any other `filled` line, written later by `make usage-fill` from the transcripts that still stand (Claude Code keeps them 10 days). It
  stands in place of the line with the same task and `utc`, where there is one.

What could not be read is `unknown`. The minutes here are booked once each, where `make task-time`'s may overlap, so the two reports'
minutes for a task differ.

<!-- PROCESS: TASK_USAGE_LOGGED.spend_by_rule -->
**What a turn was for.** Each model turn is put in one class by its tool calls alone (`usage_log/activity.rs`, changed with this
table). A turn that answers a refused or failed call is `after a refusal or a red`, whatever it does; a call that only stopped waiting, its
check, hand-in or review still going, is no failed one. Any other is the first class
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
| `make task-time-turns-and-tokens` | what held the median task up and what ran beside it (`T=<task>`: one task's), what each task done on develop in the window took in time, tokens and turns, and what used the week: the window's tokens weighted by price, by the hour and by source, beside the weekly percentage | `rust/gate/crates/measure_usage/src/measure/usage_log/report.rs` |
| `make usage-fill` | none: it writes the usage log's missing lines from the transcripts that still stand, each marked `filled`, and names the tasks briefed with no finished hand-in | `rust/gate/crates/measure_usage/src/measure/usage_log/after.rs` |
| `make week-usage` | how many points of the week's usage rose an hour over a stretch, every account's added: a line for each hour with the tasks finished and the tokens weighted by price, how far off the rate can be, and where the week would stand at its reset (S2584) | `rust/gate/crates/measure_usage/src/measure/usage_log/report/rate.rs` |
| `make token-spend` | the tokens the project spent an hour over a stretch, weighted by price, whichever account or API key paid: a line for each whole clock hour, each source's share, the builders started on a key, and the tokens a point of the week went with on the days before (S2733) | `rust/gate/crates/measure_usage/src/measure/usage_log/report/token_spend.rs` |
| `make throttle-spend` | the tokens spent in every six hours of builders' work, which idle hours cannot lower: a line for each whole clock hour with the builders at work on average, each source's share, the light builders' hours, and how much of the figure the hours with hardly a builder make (S2780) | `rust/gate/crates/measure_usage/src/measure/usage_log/report/throttle_spend.rs` |
| `make busy-spend` | the tokens spent an hour in the six busiest clock hours of a stretch, which neither idle hours nor waiting builders lower, beside the lesser of two paces of work: tasks finished an hour, and what their changed lines bear out (S2823) | `rust/gate/crates/measure_usage/src/measure/usage_log/report/busy_spend.rs` |
| `make tasks-landed` | the figures most settings are judged by, over one window: tasks landed an hour in all and for compiled, documentation and research work, the middle minutes of a compiled task, the price of a finished task and the reds of a hundred handed in, and how far each moves from hour to hour (529 T10, S2626) | `rust/gate/crates/trials/src/measure/tasks_landed.rs` |
| `make how-sure` | how sure a comparison is: two periods of hand-ins or two lists of figures, the difference with its range, and BETTER, WORSE, THE SAME or CANNOT TELL; before a trial, how long it must run (S1861) | `rust/gate/crates/trials/src/measure/how_sure.rs` |
| `make measure-compare` | two windows of the task time breakdown side by side: tasks landed per pool tree-hour, each side's minutes and blocking, the cross-blocking, each side's blocking by category | `rust/gate/crates/measure_time/src/measure/task_time/compare.rs` |
| `make where-time` | where one feature's time went, by task and bucket, with each agent's minutes and tokens; `BY=tick` books each tick-to-tick window instead | `rust/gate/crates/measure_where/src/measure/where_time.rs` |
| `make feature-report` | where a feature's time and dispatches went, as a table from the event log, the run log and git, with its review rounds and its regression rate | `rust/gate/crates/measure_where/src/measure/feature_report.rs` |
| `karo-gate measure turn-time <transcript> [--record <measurements.json> --key <key>]` | how long the model takes per turn against the context it reads: a least-squares fit of seconds on context and output size, and how much of the model time the context explains (no make target runs it; the subcommand is kept as the command it was) | `rust/gate/crates/measure_session/src/measure/turn_time.rs` |
| `make tree-idle` | each builder tree's busy and idle minutes over a window, the idle classed by what the main session was doing | `rust/gate/crates/measure_lane/src/measure/tree_idle.rs` |
| `make pool-count` | the builders' trees held against the builder count, replayed from the pool's log | `rust/gate/crates/measure_lane/src/measure/pool_count.rs` |
| `make tier-counts` | the same counts apart for hand-ins onto `origin/main` and onto `staging`, the window cut where the lane's log says that choice changed (last on 2026-11-29; it is no setting now): hand-in to develop, develop to main, hand-in to main, conflicts, the minutes main waited behind a hold, trees held and load | `rust/gate/crates/measure_lane/src/measure/tier_counts.rs` |
| `make builders-table` | a row for each task a pool tree held in a window: minutes, turns, output tokens, changed lines, compile requests beside compiler runs, compile minutes with waits (and the longest), minutes waiting for a compiler place, crates rebuilt beside those its change called for, minutes building our own tools and the hand-in's (S1274) | `rust/gate/crates/measure/src/measure/builders_table.rs` |
| `make tool-builds` | the builder trees' tool builds over a window and their slot waits by binary and make; the gate builds of a paperwork make and the karo-rust builds classed by the task's edited crates and the tree's HEAD on develop, why each build with only a built-on crate edited found no kept build, and the kept-build runs the transcripts carry | `rust/gate/crates/measure_lane/src/measure/tool_builds.rs` |
| `make slot-tell` | the pool trees' one-crate builds and checks over a window joined to the slot-tell line that told each, by telling and crates compiled with their slot-wait minutes, and why the told-wide-compiled-one were told wide; with `REPLAY=1` the telling replayed from each tree's reflog, as told before 497 T46 and by its rule | `rust/gate/crates/measure_lane/src/measure/slot_tell.rs` |
| `make check-changes` | staging's changes per correctness-tier snapshot by kind (hand-in, merge, refs.json, revert, other) and the tier minutes each kind cost, the no-hand-in snapshots, each bisection against its bound | `rust/gate/crates/measure_lane/src/measure/check_changes.rs` |
| `make fixup-builders` | each lane fix-up builder in the window: its briefed, dispatched and fixed times and its make runs | `rust/gate/crates/measure_lane/src/measure/fixup_builders.rs` |
| `make fixup-reruns` | the partial re-run's table, one lane batch with a fix-up at a time: the red attempt's and the re-run's minutes | `rust/gate/crates/measure_lane/src/measure/fixup_reruns.rs` |
| `make coordinator-handover` | writes the coordinating session's state, run by hand (owed items, builders in flight, the lane, the GM's last words) to `<git common dir>/karo-handover/` | `rust/gate/crates/measure_session/src/measure/handover.rs` |
