A stopped session with work open is checked again after an idle wait

- `idle_check_says`: each Stop starts a background check, which waits 300 s (`IDLE_SECS`, a GUESS) and looks again. It alone says the
  block below, waking the session; no Stop is held over open tasks.
- `open_work_told`: a session is told to go on, the next task named with its start command, or to set the feature down, where the
  feature last started has a task open, nothing runs and no set-down came since. A question to the GM is no way out. Instead: start
  the task, or `make set-down F=<n> WHY="<why>"`, a reason as `GUARD_ESCAPE_STATES_REASON.reason_floor` asks, which stands until the
  next `make task-start`.

**Silent**:

- `active_silent`: where the session took a turn during the wait, or anything of its own still runs, other than a shell or
  monitor that waits on a producer already dead.
- `runner_counted`: where a builder the lane's runner started still runs.
- `running_read_in_order`: with no list of running work from the harness, an agent runs if its last launch or resume came after its last
  final notice.
- `held_unnamed`: a feature the round arbiter's newest set-down ruling holds, or a task that ruling says not to start, is never named; where
  nothing else is open, nothing is said.
- `waiting_unnamed`: a task that waits on a landing, another task or an open question to the GM is not named as the next, unless that
  wait cannot be read. Where none can start, the block asks for the set-down alone.
- `parked_unnamed`: a task that the project has wait (`parked` of its `tasks.toml`) is not named as the next. Where every task that could
  be named is one, the block says to start none and to set the feature down, and prints the project's ruling.
- `said_once`: a block whose text is unchanged is not said again, until a check passes without it or the session is compacted, cleared
  or resumed.
- `coordinator_only`: for a subagent, a session the lane's runner or another session started, and a headless `claude -p`.
- `read_error_passes`: where the set-down log, the open tasks or a transcript asked what runs cannot be read; the error is logged.
  An unreadable hold, wait or policy pick does not silence the block, nor does a missing transcript.

**Escape**: none. The set-down is the way out.
