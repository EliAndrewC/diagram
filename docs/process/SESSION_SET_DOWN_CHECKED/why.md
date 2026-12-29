A turn that ends with work left and nothing running leaves the session idle until somebody looks, overnight at worst. The
check speaks once the session is idle, so a session that is rightly waiting spends no turn on it.

- **`idle_check_says`: the check has to be able to say nothing.** A background Stop hook wakes the
  session only when it exits with a refusal, so it can look and stay silent. Each idle stretch begins at a Stop, so one check a Stop
  covers them all.
  - The 300 s is a GUESS, from the GM's suggestion of a check every five minutes. `KARO_IDLE_CHECK_SECS` sets it for a test.
  - The check reads open tasks alone. What else the session owes is `COORDINATOR_KEPT_AWAKE`'s (`docs/process/COORDINATOR_KEPT_AWAKE/`).
- **`open_work_told`: the reason is recorded, not only the stop.** A set-down is a row with its reason, and a wait on the GM is one too:
  `WHY="awaiting the GM on <what>"`.
  - The two-word minimum is a GUESS, the count asked of every escape's reason. For a shorter reason `make set-down` prints its usage
    line, exits 2 and records nothing, so the feature is not set down.
  - It covers the feature of the last `make task-start` by any session in any tree of the repository, a builder's included, since all of
    them write one log in the shared git directory; a start taken back by `make task-unstart` does not count. A feature its status
    line closes is not covered, and the GM's own review box is no open task. A repository where nothing was started is told nothing. Why
    the line is drawn at the last start is unexplained.
  - Which task is named is the scheduling policy's pick (`docs/process/BUILDER_SCHEDULING_POLICY/`), else the feature's first that can start.
  - What may refuse a set-down is not this decision's; the usage cap's hold is `FEATURE_RUN_UNATTENDED.set_down_held`.
- **`active_silent`: whatever runs will wake the session when it ends**, and that turn's Stop starts the next check. The harness's own
  list of running work is taken at its word, an empty one too, and is read again after the wait, since a shell may have ended meanwhile.
  A listed shell or monitor that waits on a producer already dead is the exception: what it waits for will never be written, so it may
  never end and wake the session. The producer is known to be dead where the entry's process is a loop holding a `sleep` and a file it
  names has no live writer, by `WAIT_BOUNDED_BY_PRODUCER.dead_waiter_reported` (`docs/process/WAIT_BOUNDED_BY_PRODUCER/`). Where the
  process table cannot be read, every entry counts as running.
  - Running work silences the block alone; a turn silences the whole check. The same check also
    names a stalled builder and looks again while a builder's work runs, by `AGENT_STALL_REPORTED.stalled_builder_named` and
    `AGENT_STALL_REPORTED.looks_outlast_a_watch` (`docs/process/AGENT_STALL_REPORTED/`); a hold silences neither.
- **`runner_counted`: a builder the lane's runner starts is a process of its own**, in no list of the session's. It counts while it holds
  a pool tree and the process its launch record names is alive; one that ended, or gave its tree back, does not.
- **`running_read_in_order`: a resumed agent has an old final notice behind it**, and a resume after a final notice
  means the agent runs again, so the order decides. After an interim notice only the agent's own transcript shows whether its work still
  runs: it runs while that shows work of its own running, or a wake since its last turn ended; an agent with none is not running.
  - A background shell or monitor is read the same way, by the id the tool's record gives at its launch, and runs until its notice or a
    stop. Whether its producer is dead is not asked there: that is read from the harness's list alone.
- **`held_unnamed`: a nudge must not press the session against a binding ruling.** Only a later set-down ruling ends a hold; a
  `make task-start` does not. The ruling is free prose, so its words are matched by form, a convention. A ruling log that
  cannot be read holds nothing, which costs a nudge and never a refusal.
  - With every open task held the check says nothing. With some held and the rest waiting, none can start, so the block asks for the
    set-down alone, as `waiting_unnamed` has it.
  - Only a ruling of `continue` or `accept` holds; why no other kind does is unexplained. The forms matched are those that told the
    rulings on record apart when they were set: 7 holds read as holds, and 8 that let work go on did not. It
    holds the feature where it says that no new, other or further task starts (`starts no new task`, `No other 449 task starts`, `start no
    further 405 task`), or sets the feature down by its number or after `then` (`Set 444 down`, `Set feature 449 down`, `then set it
    down`).
  - It holds a task where the task's id follows `do not start`, `don't start` or `never start`, in a list or a range too
    (`Do not start T150-T158`). That clause alone holds its tasks and not the feature. A ruling worded otherwise holds nothing, as
    `Do not set down` or `T26 is NOT set down`.
- **`waiting_unnamed`: a task that cannot start is no next step.** It waits where its line's `(waits: <when>)` clause is unmet, where it
  comes `after T<n>` an open task or an open task's line says it `lands before` it, or where a question the GM has not answered names it. A
  clause that does not parse, or a wait whose files cannot be read, is no wait: the session then sees a task it cannot start, rather than
  never seeing one it could. A bare date is no wait; the code falls short of this, still taking a clock time typed in the task's line as
  one until that time, a fault that is filed.
  - The clause has two forms. `T88 lands` is met when no task it names is open. `a full day after T02-T21 land` is met 24 hours past the
    latest of those landings, the 24 hours being the full day its words ask for.
- **`parked_unnamed`: the GM asked for a talk before a parked stage starts** (`F449/request.md`, "2026-11-21, stop
  before the parked hamlet stages (T244)"), so the block must not send the session into one. It prints the ruling because the stop looks like work left undone.
  - A parked stage is one under `rust/parked/src/`, and a task is of one where its line opens `phase: <stage>`. It is named again once
    a `make task-start` with the GM's words in `GM_RESUMED` has recorded the stage as resumed.
  - The set-down it asks for passes under the usage cap, by `FEATURE_RUN_UNATTENDED.set_down_held`.
- **`said_once`: a repeat would only wake a session that heard the block and chose to wait.** A compaction, a clear or a resume may drop
  the block from what the session holds, so it is said in full again after one. A session with no id has no record and is told each time.
- **`coordinator_only`: the others have nobody to wake.** A subagent or a started session is not the one that decides what is worked next,
  and a headless session ends with its turn, so its process would only stay up for the wait.
- **`read_error_passes`: a check that spoke on every error would wake the session after each of its turns.** A policy pick
  that cannot be read is the other way round: the block says so, naming the error, and then names the feature's own first task that can
  start, so the session sees both the broken pick and work it can do. A transcript that does not exist reads as nothing running, so
  the block is said; why it is not treated as a read error is unexplained.
