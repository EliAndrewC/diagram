A free pool tree is not left idle while a task is ready: the lane's runner or the watchdog's wake fills it

- `queue_file`: the queue is `specs/<feature>/queue.txt`, an entry a line, its state computed; the coordinator's file is read with the waits
  `staging` holds and it lacks, which a builder writes there for its own task (`make builder-done WAITS=`), its tree freed.
- `ready_entry`: an entry is READY where it waits on nothing and overlaps no task holding a tree; an unlisted
  `[blocking]` or `[detection]` task's overlap, read from its line's words, holds nothing.
- `next_named`: `make builder-next` and `make builder-done` name the pick and its brief command (none to a builder the runner
  started, where the runner briefs), and `make builder-next` first each task whose builder stopped in the tree it holds, and
  each task of the run list above the pick, or of the priority, left out, with why.
- `idle_pick`: a free tree's pick stands where a builder's tree is free or may be made, its set's count, Rust or light, is
  unreached (at it, only for a pick that passes it) and a pick stands; no Stop is held over it.
- `decision_clears`: a pick held by a recorded decision (`waits=`, `make pool-hold`, a kept `SCHED_OK` pass) is offered by
  no wake.
- `no_handout_passes`: where `make builder-tree` would refuse every pick, no pick is offered.
- `pause_silences`: under `make pool-pause` no pick is offered, the lane hold's `stale_bound` is not read and each filing is held; a soft
  cap's pause silences the Stop's lane rules too.
- `run_list`: under `make pool-run` only its tasks, in order, and any owed lane repair are picks; filings are held, a
  close-out's fix round for its own brief, but the session's other tooling or bug filings and `FOLLOW`'s joins.
- `runner_dispatches`: at `run-dispatch` = `runner` promotion's runner (validation's where hand-ins skip `staging`) briefs, while memory
  has room, promotion's red repairs, stopped tasks, then the run list, else the ranking; and starts a session in each free research place
  (`research-trees`) that has work. It restarts a builder twice, then only on the `restart-review` agent's CONTINUE or `make
  restart-override`; never one held or stopped by `make run-stop`.
- `wake_elsewhere`: a free tree's pick wakes the session by the watchdog alone, `COORDINATOR_KEPT_AWAKE`'s.

**Escape**: none - no turn is held. Instead: brief the pick, or record a decision of `decision_clears` or `pause_silences`;
`make watchdog-stop REASON=` where the session is rightly idle.

Owners: builder count `MEASURED_MAX_BUILDERS`; ranking, `SCHED_OK`, a priority's reach past the ranking `BUILDER_SCHEDULING_POLICY`; lane hold
`LANE_HOLD_RELEASED`; the runner's ending of an agent `LANE_AGENT_ENDED_BY_RUNNER`; the Stop's lane wait, stall,
owed dispatch and the watchdog `COORDINATOR_KEPT_AWAKE`; the handover
note of a Stop `COORDINATOR_HANDOVER_NOTE`. 