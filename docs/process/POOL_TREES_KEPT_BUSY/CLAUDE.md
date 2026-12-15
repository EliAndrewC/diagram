A free pool tree is not left idle while a task is ready: the coordinator's Stop holds until it is handed out

- `queue_file`: the queue is `specs/<feature>/queue.txt`, an entry a line, its state computed.
- `ready_entry`: an entry is READY where it waits on nothing and overlaps no task holding a tree.
- `next_named`: `make builder-next` and `make builder-done` name the pick and its brief command.
- `idle_stop`: the Stop is held while a builder's tree is free, the count unreached and a pick stands.
- `decision_clears`: a pick held by a recorded decision (`waits=`, `make pool-hold`, `SCHED_OK`) holds nothing.
- `no_handout_passes`: where `make builder-tree` would refuse every pick, the Stop passes.
- `brief_is_handout`: a running `make builder-brief` of the coordinator's tree passes.
- `pause_silences`: under `make pool-pause` this rule holds nothing and each filing is held.
- `run_list`: under `make pool-run` only its tasks, in order, and any owed lane repair are picks; filings are held but the
  session's tooling or bug filings and `FOLLOW`'s joins.
- `runner_dispatches`: at `run-dispatch` = `runner` the lane's runner briefs the run list.
- `wake_elsewhere`: the watchdog's wake is `COORDINATOR_KEPT_AWAKE`'s.

**Escape**: none over a pick; `POOL_IDLE_OK: <reason>` opening a final-message line records why where none stands. Instead:
brief the pick, or record a decision of `decision_clears` or `pause_silences`.

Owners: builder count `MEASURED_MAX_BUILDERS`; ranking, `SCHED_OK` `BUILDER_SCHEDULING_POLICY`; lane hold
`LANE_HOLD_RELEASED`; escape floor `GUARD_ESCAPE_STATES_REASON`; the Stop's lane wait, stall, owed dispatch
`COORDINATOR_KEPT_AWAKE`; its handover note none yet (485 T98).
