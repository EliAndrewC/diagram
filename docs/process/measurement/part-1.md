# How the project measures its own work - part 1 of 4

Part 1 of [measurement.md](../measurement.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T33).

## 1. Why we measure
<!-- PROCESS: MEASURING_DESCRIBED_ONCE.one_document -->

The GM asks for measurements so that changes to the process are judged by what they did, not by impressions. He weighs tokens above
time, and both count (2026-12-28, the task S2622; `NO_SINGLE_MEASURE_IS_THE_AIM.tokens_above_time`); turns only as far as they move either
(2026-12-19, `F494/request/03-2026-12-17-a-hook-never-compiles-the.md`, whose order, time before tokens, this replaces). Over a week, tokens
are often the real limit on throughput (his fifth message, `docs/process/reviewer-notes.md`). Answers RN-214.

On how exact a figure must be: not 100% exact, only a broad understanding of where a task's time goes (his ruling on blocking
time, `F451/request.md`, "2026-11-25: the task time breakdown (451 T243)").

<!-- PROCESS: NO_SINGLE_MEASURE_IS_THE_AIM.evidence_never_aim -->
<!-- PROCESS: NO_SINGLE_MEASURE_IS_THE_AIM.tokens_above_time -->
<!-- PROCESS: NO_SINGLE_MEASURE_IS_THE_AIM.trade_stated -->
No single figure rules: each is evidence for a judgment, read beside the others and beside what no figure shows, such as whether the maps
look good. A choice that wins on one and plainly loses on another is written down as that trade, and not taken for its sum. The rule and its
reasons: `docs/process/NO_SINGLE_MEASURE_IS_THE_AIM/`. Answers RN-005.

And the project's own rule, from the root `CLAUDE.md`: "when stuck, the next step is a measurement" (and
`docs/process/feature-work.md`: "when stuck, the next step is a MEASUREMENT, not another speculative edit").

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
  - In `karo-gate measure turn-time`, a **turn** is an assistant reply that follows a tool result, timed from the tool result to the
    reply, with its context (the input tokens it read: cached, cache-written and fresh) and its output tokens
    (`rust/gate/crates/measure_session/src/measure/turn_time.rs`).
  - In the task time breakdown's turns and tokens table, the **turns** of a task are its **model calls**: its transcripts' distinct
    message ids (`task_time/turns.rs`).
- **Tokens**: read from Claude Code's transcripts, per model call, each message id counted once (its first usage row; a message is
  written once per content block with the same usage). Four kinds, four of the five fields of `Tok` (`where_time/columns/spent.rs`):
  **fresh** (input not read from the cache), **cached** (input read from the cache), **created** (input written to the cache) and
  **out** (output). An agent's advisor calls are counted apart (`Tok`'s fifth field, `adv`), since their usage sits in no top-level
  field. The model is each call's `message.model`. Outside the measure crate other readers read tokens too, among them `make
  review-cost` (one review agent's tokens for the review ledger: the command is `rust/gate/crates/review_ledger/src/reviews/ledger.rs`, the
  reading the guard's `rust/guard/shared/records/src/ledger/cost.rs`), `make agent-census`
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
counts as blocking time (decided 2026-11-25)"; his words are in `F451/request.md`, "2026-11-25: the task
time breakdown (451 T243)".

So blocking is a **dependency**: work blocks a task when that task's next step waits on its result.

<!-- PROCESS: GATE_TIME_ATTRIBUTED.blocking_told_apart -->
**Every report, checklist and audit entry that states time says which of its minutes block** (the GM,
`F516/request/01-2026-12-23-a-hand-in-confirms-it-does.md`, "2026-12-23: are plan reviews in builders worth it, and blocking against
parallel time in every report and checklist (RN-243)"). Each figure is one of three - the work waits on it, it runs beside the work,
or that was not measured - the rows go by the blocking minutes, and the kinds are never added. The list of the reports, each figure
with its kind, is `rust/gate/crates/core/src/measure/time_kind.rs`; each prints its own row above its figures, and a new subcommand
of `karo-gate measure` that is in neither of its two lists fails that crate's test.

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
- an `KARO_BLOCKS=<feature>:T<n>` (or `none`) variable on a make command, which the event-log writer records as the line's `blocks`
  field (`rust/guard/shared/event_log/src/guards/event_log_hooks/fields.rs`).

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
- **A Bash run, by its make target**: the guard's table `BUCKETS` (`rust/guard/shared/event_log/src/guards/event_log_hooks/buckets.rs`) puts
  each target in one of seven buckets: `tests`, `gate`, `land`, `review`, `docs`, `feature step` and `other`. Where a command runs
  several targets, the first in `PRECEDENCE` (`where_time/columns.rs`: land, gate, tests, review, docs, feature step, other) wins.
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


