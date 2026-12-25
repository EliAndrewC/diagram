A free pool tree is not left idle while a task is ready: the lane's runner or the watchdog's wake fills it

- `queue_file`: the queue is `specs/<feature>/queue.txt`, an entry a line, its state computed, its place ranking nothing; the coordinator's file is read with the waits
  `staging` holds and it lacks, which a builder writes there for its own task (`make builder-done WAITS=`), its tree freed.
- `ready_entry`: an entry is READY where it waits on nothing and overlaps no task holding a tree; an unlisted
  `[blocking]` or `[detection]` task's overlap, read from its line's words, holds nothing.
- `overlap_by_crate`: two tasks overlap where both name one Rust crate, even in different files; any other path overlaps as written.
- `unread_wait_refused`: a task line's `(waits: ...)` clause in no form the tools read is refused by `make task-add`, which prints the
  forms and writes nothing, and by spec-lint.
- `next_named`: `make builder-next` and `make builder-done` name the pick and its brief command (none to a builder the runner
  started, where the runner briefs), and `make builder-next` first each task whose builder stopped in the tree it holds, and
  each task of the run list above the pick, or of the priority, left out, with why.
- `idle_pick`: a free tree's pick stands where a builder's tree is free or may be made, its set's count, Rust or light, is
  unreached (at it, only for a pick that passes it) and a pick stands; no Stop is held over it.
- `decision_clears`: a pick held by a recorded decision (`waits=`, `make pool-hold`, a kept `SCHED_OK` pass) is offered by
  no wake; one held until a UTC time (`UNTIL=`, or the task line's `(waits: <time>)`) is offered again once it passes. A hold is kept
  outside git, of a task or a whole feature; one on conditions (`ON=`) ends once each is met.
- `no_handout_passes`: where `make builder-tree` would refuse every pick, no pick is offered.
- `unfiled_commits_hold_no_tree`: a handout that starts from `develop` is not refused for the coordinator's commits `staging` lacks; those
  it may not file are named with the command that files them.
- `pause_silences`: under `make pool-pause` no pick is offered and each filing is held. What it does to the Stop's lane rules is
  `COORDINATOR_KEPT_AWAKE.pause_holds_wake`'s, to a lane hold's reminder `LANE_HOLD_RELEASED.stale_bound`'s.
- `soft_cap_starts_nothing`: at the login's weekly soft cap the runner writes the pool's pause itself and briefs no new task; builders at
  work, their resumes, repairs, fix-ups and batches go on. Builders on an API key are `BUILDER_ACCOUNT_BY_KNOB.soft_cap_not_for_keys`'s.
- `run_list`: under `make pool-run` only its tasks, in order, and any owed lane repair are picks; filings are held, a
  close-out's fix round for its own brief, but the session's other tooling or bug filings and `FOLLOW`'s joins.
- `refused_task_carried`: a run list set over another takes onto its end each open task whose brief the runner was refused under the old
  one, and says so; set again without the task, it drops it.
- `dry_list_said`: a run list with fewer tasks the runner can start than free trees wakes the session once, with the count the GM's
  hold keeps back.
- `too_early_held_off`: a task whose builder stopped before building is passed over until the time or landing its report names, or 4 hours
  (a GUESS) where it names none; never a lane repair.
- `oversized_set_aside`: a task whose own brief the sizing rule refuses is no pick, so the next one is briefed; a listed one is said once
  a list, with what mends it.
- `parked_batch_still_dispatches`: at `run-dispatch` = `runner` a batch whose step fails is parked and the runner lives on, until `make
  lane-start` or a move of the coordinator's `HEAD` or `staging` takes it up.
- `repair_one_dispatcher`: one lane repair is briefed by one path, the one that filed it or the runner's sweep, each holding the
  repair's lock from before its brief to after its log line.
- `runner_dispatches`: at `run-dispatch` = `runner` promotion's runner (validation's where hand-ins skip `staging`) briefs, while memory
  has room, promotion's red repairs, stopped tasks, then the run list, else the ranking; and starts a session in each free research place
  (`research-trees`, 3, a GUESS) that has work. It restarts a builder twice, then only on the `restart-review` agent's CONTINUE or `make
  restart-override`; never one held or stopped by `make run-stop`. A restart goes on in the tree its
  task holds, so it is no pick of the ranking.
- `wake_elsewhere`: a free tree's pick wakes the session by the watchdog alone, `COORDINATOR_KEPT_AWAKE`'s.

**Escape**: none - no turn is held. Instead: brief the pick, or record a decision of `decision_clears` or `pause_silences`;
`make watchdog-stop REASON=` where the session is rightly idle.

Owners: builder count `MEASURED_MAX_BUILDERS`; ranking, `SCHED_OK`, a priority's reach past the ranking `BUILDER_SCHEDULING_POLICY`; lane hold
`LANE_HOLD_RELEASED`; the runner's ending of an agent `LANE_AGENT_ENDED_BY_RUNNER`; the Stop's lane wait, stall,
owed dispatch and the watchdog `COORDINATOR_KEPT_AWAKE`; the handover
note of a Stop `COORDINATOR_HANDOVER_NOTE`. 