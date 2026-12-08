# How the project measures its own work

**Load this file when:** you measure something, read a measurement, or judge the process.

This is the one place that says how this repository measures the time, turns, tokens and tool calls its work costs: what is
counted, how the data is captured, which report answers which question, what the figures are used for, where they are known to be
weak, and how to build the same thing in another workflow. It is written for three readers: a later session of this project, the
process reviewer (the planned reviewer of the process itself, which judges whether the process is getting better or worse; until it
is built, the self-assessment runs of `docs/process/process-idents.md` do that judging), and a Claude
from outside the project that wants to build the same kind of tracking at the level of merge requests. Every fact here was read from
the code as built (feature 479 T32, 2026-12-07) and read again against it, claim by claim, by a reader that did not write it (479
T34, `docs/process/audits/measurement-doc-reading.md`); where this file and the code differ, the code is right and this file is to be fixed, and
the reference table at the end names the module and a test for each concept.

**Words this file uses.** The project's own terms, defined once here:

- **The GM**: the human who owns the project and sets its goals; his rulings are quoted verbatim below.
- **Feature, task**: work is planned with spec-kit (a specification, a plan and a numbered task list, `tasks.md`, per feature,
  under `specs/<NNN-slug>/`). A task is one box of that list, named `<feature> T<n>`, for example `479 T32`. A task is the unit the
  time breakdown is keyed on.
- **Main session** (also the coordinating session): the Claude Code session the GM talks to. It hands tasks to builders and runs
  the landing; it rarely writes code itself.
- **Builder**: a subagent the main session dispatches to build one task, in a **pool tree** (one of a few long-lived git worktrees
  kept warm for builders). A builder ends by **handing in** its one commit (`make builder-done`).
- **Review agent**: a subagent dispatched to judge something (a plan review, a claims round, a record or pop-up check, the round
  arbiter and others; section 4 lists the kinds); its whole span is booked by its kind, never as building.
- **Page session**: a separate headless Claude session a runner script starts on a brief, outside the pool, mostly for research
  pages.
- **Landing**: taking handed-in commits through the full check (the **gate**) and on toward `main`. It runs in batches in its own tree
  (the **lane**). The checks a builder runs in its own tree are the **first tier**; the batch's full gate is the **second tier**
  (`docs/process/process-decisions.md`, "Two tiers of checking"). A **carry** applies a handed-in commit onto the batch; a **repair** or
  **fix-up** mends a batch whose gate went red.
- **Hook**: a program Claude Code runs on each tool call and each session event; this project's hooks are the guard
  (`rust/guard/`). One of them writes the event log (section 5).
- **Make target**: every action is a `make` target of the root `Makefile` (`make task-time`, `make land` and so on); a target runs
  the gate binary, `l7r-gate` (`rust/gate/`), through `scripts/gates/l7r-gate.sh`.
- **Clone**: a working tree of the repository (the main checkout, a pool tree, the lane's tree). All of them share one git common
  directory (`/diagram/.git`), which is where the measurement records live.


## 1. Why we measure

The GM asks for measurements so that changes to the process are judged by what they did, not by impressions, and he weighs token
cost as heavily as speed. His words, from the process reviewer's notes (`docs/process/reviewer-notes.md`, his fifth message,
2026-11-27):

<!-- SOURCE: GM NOTES -->
> Sure - something I didn't emphasize in my discussion of a process reviewer before but which is crucially important, is token cost.  That's just as important as task throughput, since over the course of a week, the real limit on throughput is often tokens.  So whatever metrics we gather must include token cost, such that our holistic assessment of whether things are getting better or worse includes the token costs of each task, ideally with some kind of breakdown.
<!-- END SOURCE -->

On how exact a figure must be, his ruling on blocking time (`docs/process/process-decisions.md`, "What counts as blocking time"):

<!-- SOURCE: GM NOTES -->
> it doesn't have to be 100% exact ... what we're looking for here is just a broad understanding of where our time goes when we are implementing tasks.
<!-- END SOURCE -->

On why no single figure rules (the same notes, `docs/process/reviewer-notes.md`, line 268):

<!-- SOURCE: GM NOTES -->
> This is why we are trying to collect a lot of metrics and not give any one of them supremacy
<!-- END SOURCE -->

And the project's own rule, from the root `CLAUDE.md`: "when stuck, the next step is a measurement" (and
`docs/process/spec-kit-and-reviews.md`: "when stuck, the next step is a MEASUREMENT, not another speculative edit").

The wider goal these serve is in `docs/process/efficiency-tooling.md`: iterations are expensive in wall-clock time, and a transcript profile
once put 78% of wall time in model turn latency, so the number of sequential turns is often the cost, not the speed of any one
command.


## 2. The units

Everything measured is built from a few units, each read by code named in the reference table.

- **An actor**: something that spends time. The task time breakdown (`make task-time`) books five kinds: each **main session**,
  each **builder**, each **review agent** (by its kind, section 4), each **Bash run** (a shell command, usually a make target, in the
  foreground or in the background) and each **page session**. A builder is any subagent no review kind claims
  (`task_time/book/cats.rs`, `review_cat`).
- **A tool call**: one use of a tool (Read, Edit, Bash, Agent and so on). Its **count** is its `PreToolUse` lines in the event log;
  its **duration** is the `ms` field of its `PostToolUse` line (Claude Code's own duration for the call). A backgrounded Bash call's
  `PostToolUse` carries `bg` (its run's id) and marks only the launch; the run's real end is a separate `BgEnd` line (section 5).
- **A turn**. The word is used three ways, and a figure must say which:
  - In the task time breakdown, a **model turn** is the gap from an actor's event-log line to its next tool call, booked by the tool
    that call is (`task_time/book.rs`'s module doc). It is the model's own time, thinking and writing the call.
  - In `l7r-gate measure turn-time`, a **turn** is an assistant reply that follows a tool result, timed from the tool result to the
    reply, with its context (the input tokens it read: cached, cache-written and fresh) and its output tokens
    (`rust/gate/crates/measure/src/measure/turn_time.rs`).
  - In the task time breakdown's turns and tokens table, the **turns** of a task are its **model calls**: its transcripts' distinct
    message ids (`task_time/turns.rs`).
- **Tokens**: read from Claude Code's transcripts, per model call, each message id counted once (its first usage row; a message is
  written once per content block with the same usage). Four kinds, four of the five fields of `Tok` (`where_time/columns/spent.rs`):
  **fresh** (input not read from the cache), **cached** (input read from the cache), **created** (input written to the cache) and
  **out** (output). An agent's advisor calls are counted apart (`Tok`'s fifth field, `adv`), since their usage sits in no top-level
  field. The model is each call's `message.model`. Outside the measure crate other readers read tokens too, among them `make
  review-cost` (one review agent's tokens for the review ledger: the command is `rust/gate/crates/reviews/src/reviews/ledger.rs`, the
  reading the guard's `rust/guard/shared/src/ledger/cost.rs`), `make agent-census`
  (`rust/gate/crates/trials/src/record/agent_census.rs`, every subagent check's cost by agent type, its usage summed by the trials
  crate's `model_trial::fold_usage`) and `make subagent-cache` (`rust/gate/crates/trials/src/measure/subagent_cache.rs`).
- **A make run and its phases**: a Bash call's first make target is its `make` field (every target where it runs more than one,
  `makes`); a long target splits its own time into timed **phases** (compile, tests, hook suites, map generation, a landing's gate)
  by writing `Phase` lines (section 5).
- **Minutes and blocking minutes**: every actor's time is counted twice, as **minutes** (machine time, which overlaps between actors)
  and as **blocking minutes** (section 3).


## 3. Minutes versus blocking minutes

Work runs in parallel (several builders, background runs, review agents), so summed machine minutes exceed the wall clock and say
nothing about what held a task up. The task time breakdown therefore reports each kind of work twice: its **minutes** and its
**blocking minutes**. What makes a minute blocking is the GM's ruling of 2026-11-25, recorded in `docs/process/process-decisions.md`, "What
counts as blocking time (decided 2026-11-25)":

<!-- SOURCE: GM NOTES -->
> a minute should count as blocking. When something else is waiting on it to be done before it can be started. because that is a different standard than whether or not a different unrelated piece of work is able to be done at the same time ... if we need to decide which of two implementations to perform, and then in order to do that, we must perform research in order to know what is even correct, such that that research must complete prior to us beginning our implementation work, then that research is blocking. And that research would be blocking even if there was a different unrelated task happening in a different subagent at the same time.
<!-- END SOURCE -->

So blocking is a **dependency**: work blocks a task when that task's next step waits on its result.

**The two definitions rejected** (the same section): a session's own idle waits summed (it booked a headless page session's turns as
blocking, 949 minutes, half the working time, and could exceed the clock); and the project's wall clock with nothing working anywhere
(it hides research a decision truly waits on whenever unrelated work runs elsewhere).

**How it is computed** (`task_time/book.rs`). The booking walks each main session's own clock. Its own turns and tool calls are its
own time; each moment it waits, the wait is booked to each task's work in flight that ends last (that task's critical piece), and the
walk descends into a builder's own time the same way (its turns, its foreground commands, its waits on its own background runs and
agents). Each task with blocking work in flight gets its own piece of each second, so the tasks' blocking minutes can sum past the
session's clock where tasks ran side by side. A wait with nothing in flight is booked as that, by name; work that blocks no task is
booked apart and never counted as blocking.

**The clue, and the defaults.** The tooling cannot tell a dependency from a make target, so the data carries a clue where the
session knows it:

- a `Blocks: <feature> T<n>`, `Blocks: T<n>` or `Blocks: none` line in a dispatch's prompt or a page session's brief (parsed by
  `task_time/book/clue.rs`; a bare `T<n>` is read under the work's own feature);
- an `L7R_BLOCKS=<feature>:T<n>` (or `none`) variable on a make command, which the event-log writer records as the line's `blocks`
  field (`rust/guard/shared/src/guards/event_log_hooks/fields.rs`).

Where none is given, stated **defaults** decide, each a GUESS held to the GM's "it doesn't have to be 100% exact" (`book.rs`): a main
session's own turns and waits block the task its lines carry; a builder's time (its turns, foreground commands and the review agents
it waits on) blocks the builder's own task, else its waiter's; a run or a review agent blocks its waiter's task, a background run only
from when its waiter waits on it; a page session or a research pass blocks nothing unless its brief names a task. A builder stopped
(from its `SubagentStop` to its next line) has no minutes; a wait on it is booked to its own work in flight, else to "builders:
stopped, waiting to be resumed".

**Waiting on the GM is out of the denominator.** Time the main session waits on the GM (his turn, or away) is reported with its share
of the whole, and left out of every other percentage's denominator: the others are of the WORKING time, the whole less the GM's
(`task_time.rs`, `is_gm`, which also leaves out the time the session sat stopped by the weekly usage cap, "waiting on the soft
cap"). In `make where-time`'s reading, the gap from a session's `Stop` to the next prompt the GM typed is "the GM" (waiting on him),
or "the GM away" when it passes an hour (`events.rs`, `IDLE_CAP_S`); a gap ended by a notification (a background run or agent
finishing) is "waiting on work".

**Landing time on its own side.** The landings are reported apart from the tasks (`task_time/tiers.rs`, `task_time/book/tier.rs`).
The window's table has two sides, each its own denominator: the **tasks' side** (every task's cells) and the **landings' side**
(every batch's and every carry's cells). A batch's gate in flight blocks no task; it blocks the batch where the session waits on it
alone, where it ran in the foreground, and through a repair. The second tier's blocking is expected near zero, since no new task waits
on the gate; a rise is the signal that something has begun to wait on it. The one figure that crosses between the sides is the
**cross-blocking** (`task_time/cross.rs`): the minutes a task waited because a landing held the session, from two sources (free pool
trees not handed out while a landing ran, and a handout refused while its task's handed-in commit was not yet carried), the larger
of the two counted for each second.

**Working at once.** The task time breakdown's "Working at once" line gives the window's seconds with 0, 1, 2, and 3 or more actors
working together (`task_time/book/window.rs`, `at_once`): a main session in its own turn or run (never a wait), an agent inside one
of its spans, a page session in one of its phases.

**The falsifier** of the whole scheme (`docs/process/process-decisions.md`, the same section): a sample of tasks read by hand where the
booked blocking disagrees with what actually waited more than about one time in ten; then the clues or the defaults are wrong.


## 4. Categories

Every second of an actor's time is booked to a **category**, and categories are grouped for the summary.

- **A model turn, by the tool it ends in** (`task_time/book/cats.rs`, `tool_cat`): Read, Grep and Glob are "reading code"; Edit,
  Write, NotebookEdit and MultiEdit "writing code"; Bash "running a command (the model's turn)"; Agent and Task "dispatching an
  agent"; a gap ending at a `Stop` "writing its reply"; any other tool "other tools (<tool>)". The main session's and the builders'
  are kept apart ("main session: reading code", "builders: reading code"). A tool's own run joins its turn's category.
- **A Bash run, by its make target**: the guard's table `BUCKETS` (`rust/guard/shared/src/guards/event_log_hooks/buckets.rs`) puts
  each target in one of seven buckets: `tests`, `gate`, `land`, `review`, `docs`, `spec-kit step` and `other`. Where a command runs
  several targets, the first in `PRECEDENCE` (`where_time/columns.rs`: land, gate, tests, review, docs, spec-kit step, other) wins.
  A run's own `Phase` lines then split out its compile, hook suites and map generation, and a landing's gate.
- **A run with no make target, by its program** (`task_time/program.rs`): a wait loop (`sleep`, `until`/`while` with `sleep`) is
  "wait loops (held open, no work)", or "wait loops on page sessions (held open, no work)" where it waits on a page session's run
  log; a builder's scratch `run.sh` sweep is "map generation"; otherwise cargo, the hamlet binary, the gate binary called directly,
  python3, git, fetching and extracting sources, or "shell reads and file edits" - ten classes in all.
- **A review agent, by its kind** (`task_time/book/cats.rs`, `review_cat`): plan review, claims round, record and pop-up checks, the
  GM's filter (`escalation-check`), research and page sessions, map and building reviews, the arbiter, and other review agents. A
  subagent no kind claims is a builder.
- **The waits** (`task_time/book.rs`, `task_time/book/cats.rs`): a wait on work in flight is booked to that work's own categories,
  never to a wait category of its own; a wait with nothing in flight is "waiting: nothing in flight", split by what came before and
  after it (a page session running with no monitor, after the work its `Stop` named had ended, until a notification or reminder woke
  it, until the session started again, else "unexplained, then a <event> line"), or "waiting: a monitor alone"; a stopped builder's
  is "builders: stopped, waiting to be resumed"; a wait loop is its program class above; the GM's rows are "the GM", "the GM away"
  (past an hour) and "waiting on the soft cap"; and a gap of over an hour with nothing open is "idle (over an hour)". `make
  where-time`'s columns name a wait on work "waiting on work".

The summary **groups** (`task_time/beside.rs`, `GROUPS`, pinned by `every_category_has_its_group`): builder thinking, code
read/write, tests, compile, review, session, other; the GM's rows and a carry belong to no group.

`make where-time` and `make feature-report` use the older per-feature columns (`where_time.rs`: `BUCKET` maps each category to a
column, `COLUMNS` lists the 24 columns, from "model", "tests" and "compile" to "waiting on work", "the GM", "the GM away", "idle" and
"another feature").


## 5. How the data is captured

Nothing is remembered; four sources are written as the work happens, and every report reads them after the fact.

**The hook event log.** The guard's `event-log-hooks` (`rust/guard/shared/src/guards/event_log_hooks.rs`) writes ONE JSON line a
hook event (`PreToolUse`, `PostToolUse`, `PostToolUseFailure`, `SubagentStart`, `SubagentStop`, `UserPromptSubmit`, `Stop`; `ev`
is the payload's own event name) to
`<git common dir>/l7r-events/<feature dir>.jsonl` (`_unassigned.jsonl` with no feature). It never refuses and never prints: a hook on
every tool call must not be able to stop one. The GM's reason for it (2026-10-10, quoted in that module): *"maybe the actual solution
here is that we have hooks built into our tooling which will save off timestamps that allow us to mechanically and trivially calculate
these numbers"*. A line's fields, where they apply:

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
(`rust/gate/crates/measure/src/measure/event_log.rs`) is the hook's entry point (`hook`), prints a transcript as the same events
(`from-transcript`), re-files old lines (`refile`, `make events-refile`) and writes Phase lines (`phase`).

**Phase lines, written by make recipes.** A long target times its own steps and writes them through
`l7r-gate measure event-log phase --root <tree> --src <tool> [--make <target>] [--task <T>] [--nested] <step>:<t0>:<t1>:<code>...`
(`event_log/phase.rs`). Each `Phase` line holds its `src`, `step`, start `t0`, end `t1`, exit `code`, `make` target, `task`, and where
they apply `nested` (a span its holder's own step already holds, so never counted twice), `findings` and `crates`. The checks'
wrapper, `make land`, `make hooks-test` (one line a hook suite) and other recipes write them. A second writer, the guard's
`wake-calls-hooks` (`rust/guard/src/guards/wake_calls_hooks.rs`), writes one `coordinator-wake` Phase line at each main-session
wake's end, with the wake's kind and its `turns` and `calls`, read by `task_time/wakes.rs`.

**Transcripts.** Claude Code writes every session's transcript (`~/.claude/projects/<project>/<session>.jsonl`) and every subagent's
(`<session>/subagents/agent-<id>.jsonl`, with `agent-<id>.meta.json` naming its type). They hold each model call's message id, model,
time and usage, the one source of **tokens** and of **model calls**; the readers read them back after the fact, so no new writer is
needed (`task_time/turns.rs`, `where_time/columns/spent.rs`).

**The records and git.** The gate's run log (`<git common dir>/l7r-records/run-log/`: every gate run with its elapsed seconds, scope,
result and commit) and bypass log; the guard log (`~/.claude/guard-log/`, every block, rewrite, reminder and escape of every guard);
the review ledger (`docs/records/review-ledger.md`, each review's cost cells); the lane's log (`<git common dir>/l7r-lane/`); the pool's log
(`<git common dir>/builder-pool.log`); the memory and load sampler's samples (`<git common dir>/l7r-events/samples/`); and git
itself, for when a task's box was ticked and what a landing carried.


## 6. The reports

One line each on the question it answers, from its help line (`make help`) and its module's doc. The text
says so where writing is the target's work (`make coordinator-handover`, `make sampler-start`, `make step-back`); a few others
write only on an option: `make task-time SINCE=last` marks where its report ended, `make feature-report WRITE=1` writes the report
to a file, `make agent-census OUT=` writes JSON and `turn-time --record` records its figure. Paths of the measure crate's modules
are given whole; the reference table gives their tests.

**Time and blocking**

| report | the question it answers | code |
|---|---|---|
| `make task-time` | THE TASK TIME BREAKDOWN: for each task landed in the window, across features, where its time went by category and by make target or program, in minutes and blocking minutes, each as a share of the task and of the window; the landings' side apart; turns and tokens per task by model | `rust/gate/crates/measure/src/measure/task_time.rs` |
| `make task-progress` | the tasks in flight NOW: each pool tree's builders with task, minutes since dispatch, context against the cap, the open step and minutes so far by category; machine minutes, no blocking | `rust/gate/crates/measure/src/measure/task_time/progress.rs` |
| `make measure-compare` | two windows of the task time breakdown side by side: tasks landed per pool tree-hour, each side's minutes and blocking, the cross-blocking, each side's blocking by category | `rust/gate/crates/measure/src/measure/task_time/compare.rs` |
| `make where-time` | where one feature's time went, by task and bucket, with each agent's minutes and tokens; `BY=tick` books each tick-to-tick window instead | `rust/gate/crates/measure/src/measure/where_time.rs` |
| `make feature-report` | where a feature's time and dispatches went, as a table from the event log, the run log and git, with its review rounds and its regression rate | `rust/gate/crates/measure/src/measure/feature_report.rs` |
| `l7r-gate measure turn-time <transcript> [--record <measurements.json> --key <key>]` | how long the model takes per turn against the context it reads: a least-squares fit of seconds on context and output size, and how much of the model time the context explains (no make target runs it; the subcommand is kept as the command it was) | `rust/gate/crates/measure/src/measure/turn_time.rs` |
| `make tree-idle` | each builder tree's busy and idle minutes over a window, the idle classed by what the main session was doing | `rust/gate/crates/measure/src/measure/tree_idle.rs` |
| `make pool-count` | the builders' trees held against the builder count, replayed from the pool's log | `rust/gate/crates/measure/src/measure/pool_count.rs` |
| `make tier-counts` | the same counts under both settings of the hand-in-base knob (where a builder's commit is applied): hand-in to develop, develop to main, hand-in to main, conflicts, the minutes main waited behind a hold, trees held and load | `rust/gate/crates/measure/src/measure/tier_counts.rs` |
| `make fixup-builders` | each lane fix-up builder in the window: its briefed, dispatched and fixed times and its make runs | `rust/gate/crates/measure/src/measure/fixup_builders.rs` |
| `make fixup-prewarm` | each lane fix-up and its pre-warm: which coverage builds the pre-warm moved and what its builder's runs then cost | `rust/gate/crates/measure/src/measure/fixup_prewarm.rs` |
| `make fixup-reruns` | the partial re-run's table, one lane batch with a fix-up at a time: the red attempt's and the re-run's minutes | `rust/gate/crates/measure/src/measure/fixup_reruns.rs` |
| `make coordinator-handover` | writes the state a fresh main session restarts from (owed items, builders in flight, the lane, the GM's last words) to `<git common dir>/l7r-handover/` | `rust/gate/crates/measure/src/measure/handover.rs` |

**Tokens, turns and tool calls**

| report | the question it answers | code |
|---|---|---|
| `make agent-census` | what each subagent check has cost, by agent type and model, from the session transcripts | `rust/gate/crates/trials/src/record/agent_census.rs` |
| `make review-cost` | one finished review agent's wall time and tokens, the review ledger's cost cells | `rust/gate/crates/reviews/src/reviews/ledger.rs` |
| `make subagent-cache` | what subagents write to the prompt cache fresh, per agent type, and the repeated text in their bundles | `rust/gate/crates/trials/src/measure/subagent_cache.rs` |
| `make wave-report` | a workflow wave's cost (each agent's first-request cache read and write, the main session's wakes) against the last hand-launched wave | `rust/gate/crates/measure/src/measure/wave_report.rs` |
| `make hook-output` | a session's hook-output firings and bytes per window: the notes added to prompts and the Stop holds (each an extra turn) | `rust/gate/crates/measure/src/measure/hook_output.rs` |
| `make spent` | a pass's spent tokens, checked against its token budget: its transcripts' assistant records folded by message id, input, cache creation, cache read and output summed, one JSON line | `rust/gate/crates/measure/src/measure/spent.rs` |
| `make reads` | the bytes builders' tool calls return from named files, by day; with `RANK=1`, every transcript's reads of every `.md` file ranked by token cost | `rust/gate/crates/measure/src/measure/reads.rs` |
| `make tool-yield` | every tool of the project (guard, check, target, review, step): how often it runs, how often it changed something, its likely misfires | `rust/gate/crates/measure/src/measure/tool_yield.rs` |
| `make guard-log` | the guard firings, listed and filtered | `rust/gate/crates/measure/src/measure/guard_log.rs` |
| `make audit` | how the gate has actually been used: every gate run and bypass, the guard firings with their escape rates, the claimed feature numbers | `rust/gate/crates/measure/src/measure/audit.rs` |

**Reviews and fixes**

| report | the question it answers | code |
|---|---|---|
| `make review-census` | is each review check pulling its weight: the review ledger's totals by check | `rust/gate/crates/reviews/src/reviews/census.rs` |
| `make review-yield` | each review check's passes, findings acted on, dismissed or deferred, findings its author missed, hours and tokens | `rust/gate/crates/measure/src/measure/review_yield.rs` |
| `make reviewer-calibration` | each reviewer's calibration, one measure for every reviewer: runs, pass rate, wording-only fixes, capped rounds | `rust/gate/crates/reviews/src/reviews/calibration.rs` |
| `make tier-findings` | the tier review's findings a class at a time, and how many a dependent had to change for | `rust/gate/crates/measure/src/measure/tier_findings.rs` |
| `make fix-yield` | is each tooling fix doing anything: its tools' uses, interventions and likely misfires since the fix was made, read as too new to say, doing something, no outcome record, record too new, or doing nothing | `rust/gate/crates/measure/src/measure/fix_yield.rs` |

**Builds, tests, memory and the machine**

| report | the question it answers | code |
|---|---|---|
| `make test-times` | each test of a crate timed alone, those over a tenth of a second listed | `rust/gate/crates/rustc/src/rustc/times.rs` |
| `make cover-builds` | the workspace coverage builds of a window, each with its wall time, peak memory and tree, and the kills | `rust/gate/crates/measure/src/measure/cover_builds.rs` |
| `make holder-peaks` | each build-slot holder kind's memory over its base, read alone, beside no other wide holder, and as an upper bound | `rust/gate/crates/measure/src/measure/holders.rs` |
| `make census` | a live census of every compiler process for some seconds: each one's tree, profile, crate, build slot and origin | `rust/gate/crates/measure/src/measure/census.rs` |
| `make sampler`, `make sampler-start`, `make sampler-stop` | the one memory and load sampler: its state, start it (a JSON line every ten seconds into `<git common dir>/l7r-events/samples/`), stop it | `rust/gate/crates/measure/src/measure/sampler.rs` |
| `make sampler-report` | the samples of a window as a table, a row for each count of pool trees held: memory, stalls, load, compilers, OOM kills | `rust/gate/crates/measure/src/measure/sampler.rs` (its `report`, `rust/gate/crates/measure/src/measure/sampler/report.rs`) |
| `make callgrind` | a gate tool under valgrind's callgrind at a given commit: its total instructions | `scripts/measure/callgrind.sh` |
| `make inline-census` | every inline Python site left under the hook scripts and tests, each under a named group | `scripts/measure/inline-census.sh` |

**The engine's counted work and the maps**

| report | the question it answers | code |
|---|---|---|
| `make work-budget` | the counted work of the reference hamlet per stage against its budget at 10, 20, 40 and 80 households | `rust/gate/crates/trials/src/measure/work_budget.rs` |
| `make work-budget-review` | the push's ratchet: every accepted stage held to its accepted figure and to twice its budget | `rust/gate/crates/measure/src/measure/work_budget_review.rs` |
| `make budget-sheets` | a building-plan stage's counted operations against its per-sheet budget, and those past twice it | `rust/gate/crates/trials/src/measure/budget_change/` |
| `make fresh-tally` | seeds nobody has used: the failed share, by settlement form and by cause | `rust/gate/crates/measure/src/measure/fresh_tally.rs` |
| `make maps-moved` | which live maps' drawings moved against HEAD's, else NOT COMPARED with why | `rust/gate/crates/measure/src/measure/maps_moved.rs` |

**The docs tree**

| report | the question it answers | code |
|---|---|---|
| `make docs-audit` | is each `docs/` path still live: one keep or delete verdict a path (a measurement unit or process ident folder as one), with its evidence - code, the Makefile, an agent, a reviewed doc or an open task's line naming it; a closed task's files and `docs/records/` are history | `rust/gate/crates/measure/src/measure/docs_audit.rs` |

**Re-running recorded measurements**

| report | the question it answers | code |
|---|---|---|
| `make figures` | re-run every recorded measurement (each feature's `measurements.json`) and report what moved: a moved count fails, a timing only reported | `rust/gate/crates/measure/src/measure/figures.rs` |

`make figures` re-runs, among others, two commands no target runs directly: `l7r-gate measure push-check-times` (each of the push's
checks timed, `rust/gate/crates/measure/src/measure/push_check_times.rs`) and `l7r-gate measure spec <feature> <name>` (the past
features' ported measurement scripts, `rust/gate/crates/measure/src/measure/spec.rs`).

**Targets that call a measurement only beside their own work.** Each of these acts first; the measurement is a side line:

- `make done` (the whole gate, tier 3): records the run's host snapshot, failures and phases (`l7r-gate measure runstats`,
  `rust/gate/crates/measure/src/measure/runstats.rs`) and holds the run to its runtime ratchet, the median of its recorded green runs
  (`l7r-gate measure gatecost`, `rust/gate/crates/measure/src/measure/gatecost.rs`, and `measure ratchet`,
  `rust/gate/crates/tree/src/measure/ratchet.rs`).
- `make help`: lists every target, then prints `make done`'s median time over its recent recorded runs (`measure gatecost`).
- `make map`: draws one pool map, then says whether its drawing moved (`measure maps-moved`).
- `make hooks-test`: runs every hook suite and writes one Phase line a suite (`measure event-log phase`).
- `make events-refile`: rewrites the event logs, re-filing the lines written before 451 T26 under the feature of their task, and
  prints its counts.
- `make coordinator-handover`: in the first table above.

`make step-back` writes the round arbiter's step-back bundle, the hour's time, dispatches, refusals and fix yields
(`rust/gate/crates/measure/src/measure/stepback_bundle.rs`).

**Helpers the reports share** (no command of their own): `rust/gate/crates/measure/src/measure/events.rs` (the event log for
a feature, the one log in the git common directory that every tree writes to, and any transcript, deduplicated and in time
order), `rust/gate/crates/measure/src/measure/lean.rs` (reads a few fields of a JSON line without building the whole value, for
transcripts and event logs), `rust/gate/crates/measure/src/measure/task_phases.rs` (tells the session's
tool calls from its subagents', for `make feature-report` and `make where-time`), and
`rust/gate/crates/measure/src/measure/regressions.rs` (the regression rate: tasks filed with `REGRESSES=` per task landed, for
`make task-time` and `make feature-report`).


## 7. What we use them for

- **A process ident's MEASURED label and its falsifiers.** Each process decision is an ident (`docs/process/process-idents.md`,
  `docs/process/<IDENT>/`) whose value is labeled MEASURED, RULED, CONVENTION, GUESS or UNMEASURED. MEASURED means a dated line of its
  `measurements.jsonl`, with the `command` that produced it, backs the current value. A self-assessment run measures again with
  those commands (`make self-assessment-bundle IDENT=<ident> ROLE=measurer`) and judges the result; an adopted decision's audit entry (for
  example `docs/process/audits/builder-count.md`) states the falsifier and threshold that would undo it.
- **A performance task's BENEFIT.** A performance task is filed with its expected benefit, `make task-add BENEFIT="<n> min/day|turns/day,
  <source>"` (or `BENEFIT_OK=` for an unknown, written `[benefit: unknown, GUESS]`), its rank within its class (`make task-add`'s help
  line, 461 T220), the source being where the figure came from, for example one of these reports. A task's plan section states
  whether it was decided by a measurement (`docs/process/performance-checklist.md`, question 7).
- **The builder count.** How many builders run at once is set from these measurements (`docs/process/audits/builder-count.md`): the sampler's
  memory by trees held, hand-ins per clock hour, the lane's queue wait and `make task-time`'s tokens per landed task by model.
- **Whether a tool earns its place.** `make tool-yield`, `make fix-yield`, `make review-census` and `make review-yield` say whether a
  guard, a check or a review catches enough to be worth its cost (`docs/process/efficiency-tooling.md`, section 8: does it cost less than
  what it saves).
- **Decisions on the record.** A measurement behind a decision is kept under `docs/records/measurements/<date>/` and the decision in
  `docs/process/process-decisions.md` with its falsifier; `make figures` re-runs the recorded ones.


## 8. Known limits

- **The blocking defaults are GUESSES.** Every default of section 3 is a GUESS at about 90% accuracy, held to the GM's "it doesn't have
  to be 100% exact"; the clue overrides it only where a dispatch or command gives one. A carry held behind a running gate and a build
  slot the gate holds are not yet told apart (451 T319, `docs/process/process-decisions.md`).
- **Knobs called a GUESS in the measure crate** (each in its module's doc or the constant's comment): how far back `make task-time`
  reads before its window (`--back`, 48 hours, `task_time.rs`); `make task-progress`'s read-back (`BACK_H`, 2 hours,
  `task_time/progress.rs`); a lint red's longest booked wait (`CAP_S`, an hour, `task_time/lints.rs`); the transcript read-back slack
  (`SLACK_S`, an hour, `where_time/columns.rs`); the span under which a compile counts as a no-op check (`NOOP_BELOW_S`, 1 second,
  `where_time/columns/ran.rs`); a batch's gate in flight with no line yet held for its whole span (`task_time/tiers.rs`); a task's
  table ending where its batch's first attempt starts when no carry is found (`task_time/book/tier.rs`); the pairing of a warm
  builder's later briefs (`task_time/warm.rs`, measured on no warm window yet); the rows a rate is given over in `make audit`
  (`TOLD_ENOUGH`, 20); the sampler's run length (`MAX_H`, 12 hours) and memory margin (`MARGIN_GIB`, 7 GiB); a census's longest run
  (`MAX_S`, 4 hours); the handover's section length and GM messages kept (`SECTION_LINES`, `GM_MESSAGES`). Every one is a knob, not a
  target to defend.
- **"Turn" means three things** (section 2): the breakdown's model turn (a gap before a tool call), `measure turn-time`'s reply after a
  tool result, and the turns table's model calls. Compare only like with like.
- **A stop's own token sum is short.** A `SubagentStop`'s `tok` sum fell short of its transcript's rows on 16 of the 17 stops that
  carried one (measured 2026-11-21), so the transcripts are read and the stop's sum is only a fallback where a transcript has no row;
  a stop written before 451 T69 carries no advisor tokens, so such an agent's advisor tokens go uncounted there
  (`where_time/columns/spent.rs`). Main-session calls that name no task are counted apart, by why (`task_time/turns.rs`).
- **Lines written before a field existed** carry no value for it (`blocks`, `by`, `bg`, the main session's `names`): a reader falls
  back: for `blocks` and `bg` to the defaults (no clue; a foreground run), for `by` to the transcript's call id or else the
  subagent's time window (`task_phases.rs`), and for `names` to the transcript's own tool call (`task_time/turns.rs`).
- **The drift check's known limit** (spec FR-034): 479 T33 builds the check that every measurement make target is named here
  (`l7r-gate check measurement-doc`), which places each target by two rules or by a ruled-out list with a reason each,
  `docs/records/measurement-ruled-out.jsonl`. A target wrongly recorded as ruled out is caught by no check, since whether a target reports a
  figure is a judgment no check can make.


## 9. Porting to another workflow

This section is for a team that does not use spec-kit and wants the same breakdown at the level of merge requests. The concepts carry
over; the project's names do not.

**The mapping.**

| here | there |
|---|---|
| a task (`<feature> T<n>`) | a merge request |
| a landing (the handed-in commit carried, gated and pushed to `main`) | a merge |
| a `Blocks:` clue (this work's result is what that task's next step waits on) | a dependency between merge requests (and the clue an agent's dispatch gives) |
| a builder in a pool tree | an agent session working one merge request, in its own branch or worktree |
| the first tier (a builder's own checks) | the checks run locally before pushing |
| the second tier (the batch's gate in the lane) | the CI pipeline or merge queue |
| the main session | whichever session or human hands out and merges the work |

The rows past the first three are this file's proposal, not the GM's.

**The least capture to start with** (a proposal: the fewest records from which the merge request time breakdown, turns, tokens and
tool calls can be computed again later, all read after the fact):

1. **One JSON line per hook event**, appended by a hook that never fails the call: `t`, the session id, the event (`PreToolUse`,
   `PostToolUse`, `SubagentStart`, `SubagentStop`, `UserPromptSubmit`, `Stop`), the tool and its tool-use id, `PostToolUse`'s
   duration, an agent's type and id, the subagent a call belongs to, the merge request the work is for (from the branch, the dispatch
   or a mark), its blocking clue, and whether a prompt was typed by a human or was a notification. From these: the tool call
   **count** (`PreToolUse` lines) and **duration** (`ms`), the model's time (each gap from a `PostToolUse` to the next `PreToolUse`),
   the waits, and each agent's span.
2. **The transcripts Claude Code already writes**, kept: each model call's message id, model, time and usage. From these: **turns**
   (distinct message ids) and **tokens** (fresh, cache read, cache written, output), each message id counted once.
3. **Timed phases of long commands**: a line per step with its start, end, exit code and the command it belongs to, so a slow
   command's compile, tests and other steps can be told apart.
4. **The forge's own record**: when each merge request was opened and merged, and which merge requests it depended on.

With those four, minutes are every actor's time summed by category; blocking minutes are found by walking the main session's clock
and booking each wait to the merge request whose next step waited on the thing in flight that ends last (section 3). Start with the
defaults of section 3 and the clue in dispatches; add categories only once a question needs them.


## Reference implementations

One row a concept of sections 2 to 5: where it is built, and one test, by its function name, that pins it. Paths are from the
repository root; a test is in its module's `tests.rs` or the `*_tests.rs` file named.

| concept | module | the test that pins it |
|---|---|---|
| an actor's time booked by category, every second once | `rust/gate/crates/measure/src/measure/task_time/book.rs` | `every_second_of_the_day_is_booked_by_what_it_was` (`task_time/book/tests.rs`) |
| a model turn's category by its tool; a review agent's kind | `rust/gate/crates/measure/src/measure/task_time/book/cats.rs` | `the_kinds_and_the_runs_are_named` (`task_time/book/tests.rs`) |
| a run's category by its make target (`BUCKETS`) | `rust/guard/shared/src/guards/event_log_hooks/buckets.rs` | `the_category_table_books_a_target_by_its_bucket` (`event_log_hooks/tests.rs`) |
| a run with no make target, by its program | `rust/gate/crates/measure/src/measure/task_time/program.rs` | `each_measured_kind_is_named` (in `program.rs`) |
| the summary groups | `rust/gate/crates/measure/src/measure/task_time/beside.rs` | `every_category_has_its_group` (`task_time/sized_tests.rs`) |
| the per-feature buckets and the gap's task | `rust/gate/crates/measure/src/measure/where_time.rs` | `categories_go_to_buckets_and_gaps_to_tasks` (`where_time/tests.rs`) |
| the blocking clue and the defaults | `rust/gate/crates/measure/src/measure/task_time/book/clue.rs` | `blocking_follows_each_default_and_each_clue` (`task_time/book/blocking_tests.rs`) |
| a page session blocks only the task its brief names; working at once | `rust/gate/crates/measure/src/measure/task_time/book/window.rs` | `a_page_session_blocks_only_the_task_its_brief_names` (`task_time/book/blocking_tests.rs`) |
| the clue carried on a dispatch's or a command's line (`blocks`) | `rust/guard/shared/src/guards/event_log_hooks/fields.rs` | `a_dispatch_or_a_command_carries_its_blocks_clue` (`event_log_hooks/tests.rs`) |
| waiting on the GM out of every other percentage | `rust/gate/crates/measure/src/measure/task_time.rs` | `waiting_on_the_gm_is_out_of_every_other_percentage` (`task_time/tests.rs`) |
| the tasks' side and the landings' side, each its own denominator | `rust/gate/crates/measure/src/measure/task_time/cross.rs` | `the_window_s_table_is_in_two_parts_each_its_own_denominator` (`task_time/cross_tests.rs`) |
| the cross-blocking and its two sources | `rust/gate/crates/measure/src/measure/task_time/cross.rs` | `a_task_s_wait_on_a_landing_names_each_source` (`task_time/cross_tests.rs`) |
| the second tier's blocking (a batch's landing) | `rust/gate/crates/measure/src/measure/task_time/book/tier.rs` | `the_session_waiting_on_the_gm_inside_a_batch_is_the_gm_s_row` (`task_time/tier_tests.rs`) |
| a task's turns: the main session's calls booked by the task they name | `rust/gate/crates/measure/src/measure/task_time/turns.rs` | `a_session_call_books_to_the_task_its_own_tool_calls_name` (`task_time/turns_tests.rs`) |
| tokens per agent, each message id once, advisor apart | `rust/gate/crates/measure/src/measure/where_time/columns/spent.rs` | `an_advisor_calls_tokens_are_booked_beside_the_builders_own` (`where_time/columns/spent_tests.rs`) |
| an agent's minutes and tokens under its task, overlapping waits once | `rust/gate/crates/measure/src/measure/where_time/columns/spent.rs` | `two_agents_over_one_wait_are_booked_once_and_spent_under_their_tasks` (`where_time/columns/spent_tests.rs`) |
| a turn as a reply after a tool result, against its context | `rust/gate/crates/measure/src/measure/turn_time.rs` | `a_turn_is_a_reply_after_a_tool_result` (`turn_time/tests.rs`) |
| a review agent's cost from its transcript | `rust/gate/crates/reviews/src/reviews/ledger.rs` | `a_reviews_cost_is_its_transcripts_one_line_a_return` (`reviews/ledger/tests.rs`) |
| each subagent check's cost by agent type | `rust/gate/crates/trials/src/record/agent_census.rs` | `the_census_renders_each_agent_with_its_means_and_the_adhoc_block` (`agent_census/tests.rs`) |
| the event-log line, appended and never refused | `rust/gate/crates/measure/src/measure/event_log.rs` (the line itself: `rust/guard/shared/src/guards/event_log_hooks.rs`) | `a_hook_payload_is_appended_and_never_refused` (`event_log/tests.rs`) |
| a Phase line, one a timed step | `rust/gate/crates/measure/src/measure/event_log/phase.rs` | `each_span_writes_its_phase_line` (`event_log/phase/tests.rs`) |
| the event log read back, deduplicated and in time order | `rust/gate/crates/measure/src/measure/events.rs` | `events_load_deduplicated_and_in_time_order` (`events/tests.rs`) |
| a transcript or log row read by its few fields | `rust/gate/crates/measure/src/measure/lean.rs` | `a_usage_row_takes_the_message_fields_and_content_only_where_asked` (`lean/tests.rs`) |
| a tool call told the session's or a subagent's | `rust/gate/crates/measure/src/measure/task_phases.rs` | `a_subagent_call_is_told_by_its_transcript_hook_or_window` (`task_phases/tests.rs`) |
| a tool's uses against its interventions and misfires | `rust/gate/crates/measure/src/measure/tool_yield.rs` | `every_tool_is_counted_and_reported` (`tool_yield/tests.rs`) |
| the tasks in flight now | `rust/gate/crates/measure/src/measure/task_time/progress.rs` | `a_builder_mid_compile_shows_its_open_run_its_last_phase_and_its_categories` (`task_time/progress/tests.rs`) |
| two windows compared | `rust/gate/crates/measure/src/measure/task_time/compare.rs` | `the_table_sets_each_figure_beside_the_other_and_each_share_of_its_side` (`task_time/compare_tests.rs`) |

The measure crate's other modules that section 6 names, those the table above does not, each with a test of its own (modules of
other crates are not listed here):

| module | its test |
|---|---|
| `rust/gate/crates/measure/src/measure/audit.rs` | `the_gate_runs_and_the_bypasses_print_as_the_recipe_printed_them` |
| `rust/gate/crates/measure/src/measure/census.rs` | `each_compiler_is_named_by_the_first_ancestor_that_names_it` |
| `rust/gate/crates/measure/src/measure/cover_builds.rs` | `the_workspace_builds_their_peaks_and_the_kills_are_counted` |
| `rust/gate/crates/measure/src/measure/feature_report.rs` | `a_feature_reports_where_its_time_went` |
| `rust/gate/crates/measure/src/measure/figures.rs` | `a_moved_count_fails_and_a_timing_is_reported` |
| `rust/gate/crates/measure/src/measure/fix_yield.rs` | `the_readings_in_their_order` |
| `rust/gate/crates/measure/src/measure/fixup_builders.rs` | `the_report_reads_each_builder` |
| `rust/gate/crates/measure/src/measure/fixup_prewarm.rs` | `the_report_reads_each_fixup` |
| `rust/gate/crates/measure/src/measure/fixup_reruns.rs` | `the_report_reads_each_batch` |
| `rust/gate/crates/measure/src/measure/fresh_tally.rs` | `fresh_seeds_are_pooled_by_form_and_cause_and_fixed_and_pinned_seeds_are_left_out` |
| `rust/gate/crates/measure/src/measure/gatecost.rs` | `the_median_ignores_short_circuits_failures_and_other_scopes` |
| `rust/gate/crates/measure/src/measure/guard_log.rs` | `filters_by_guard_since_and_event` |
| `rust/gate/crates/measure/src/measure/handover.rs` | `the_handover_holds_every_section_the_briefs_and_the_gm_s_words_and_is_logged` |
| `rust/gate/crates/measure/src/measure/holders.rs` | `the_readings_tables_name_each_kind_by_what_it_added_alone_beside_others_and_any` |
| `rust/gate/crates/measure/src/measure/hook_output.rs` | `the_window_counts_notes_holds_and_their_forms` |
| `rust/gate/crates/measure/src/measure/maps_moved.rs` | `a_hamlet_whose_drawing_changed_is_reported_moved` |
| `rust/gate/crates/measure/src/measure/pool_count.rs` | `the_takes_are_counted_against_the_count_each_read` |
| `rust/gate/crates/measure/src/measure/push_check_times.rs` | `each_row_reports_its_last_run_and_its_exit` |
| `rust/gate/crates/measure/src/measure/reads.rs` | `the_lines_known_are_the_files_now_and_their_history` |
| `rust/gate/crates/measure/src/measure/regressions.rs` | `the_window_classes_each_filing_and_drops_none` |
| `rust/gate/crates/measure/src/measure/review_yield.rs` | `each_column_is_counted_from_its_cells` |
| `rust/gate/crates/measure/src/measure/runstats.rs` | `end_without_a_start_is_empty_and_end_reports_both_ends_and_the_deltas` |
| `rust/gate/crates/measure/src/measure/sampler.rs` | `a_second_start_says_one_is_running_and_a_stop_ends_it` |
| `rust/gate/crates/measure/src/measure/sampler/report.rs` | `a_row_for_each_count_of_trees_at_work` |
| `rust/gate/crates/measure/src/measure/spec.rs` | `an_unknown_measurement_is_refused_with_the_list` |
| `rust/gate/crates/measure/src/measure/stepback_bundle.rs` | `the_bundle_holds_every_file` |
| `rust/gate/crates/measure/src/measure/tier_counts.rs` | `the_window_is_cut_at_each_knob_line_and_its_first_piece_is_what_the_first_knob_moved_from` |
| `rust/gate/crates/measure/src/measure/tier_findings.rs` | `the_figures_are_a_row_a_class_and_a_directory_in_no_repository_is_said` |
| `rust/gate/crates/measure/src/measure/tree_idle.rs` | `each_tree_is_busy_from_its_builders_start_to_their_stop_and_its_idle_is_classed` |
| `rust/gate/crates/measure/src/measure/wave_report.rs` | `a_workflow_wave_against_the_last_hand_launched_one` |
| `rust/gate/crates/measure/src/measure/work_budget_review.rs` | `an_accepted_stage_over_its_figure_is_refused_with_the_fix` |
