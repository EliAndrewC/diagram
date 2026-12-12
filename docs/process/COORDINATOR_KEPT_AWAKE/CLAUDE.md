The coordinating session never ends a turn with work owed and nothing set to wake it

Four layers, each a wake source or a check that one runs. Each holds the coordinating session alone: a subagent's Stop and a
session the lane's runner started pass.

- `lane_wait_running`: `make lane-wait`, run with `run_in_background: true`, exits on a line the lane owes the session - a batch
  landed, a repair, an arbiter owed, a runner dead, a batch stalled (`rust/gate/crates/lane/src/wake.rs`). The Stop is held
  while a batch is open, a hand-in waits, or `origin/main` has not moved in `LANE_HEARTBEAT_S` with work on the lane, and no wait
  of the coordinator's tree runs (`rust/guard/src/guards/pool_idle_hooks.rs`), the block naming the command.
- `unwoken_stop`: where the lane is quiet and the owed list holds an open item, due or not, the Stop is held naming the same
  command, unless a wait of the tree, or an agent or background task of the session's own, runs (`pool_idle_hooks.rs`'s
  `unwoken`). A scheduled wakeup is not read.
- `owed_dispatch_stop`: while the lane's open batch awaits a tier review or fix-up check whose bundle this session has not
  dispatched, the Stop is held naming the lane's `owed` line, a wait running or not (`pool_idle_hooks.rs`).
- `wait_for_conditions`: a promise to act once a task reaches a stage is a backgrounded `make wait-for COND=<condition>`,
  exiting the moment the condition holds, at once if it already does; `make owe WHEN=` starts one. Its code is still to come.
- `watchdog_idle_wake`: a backgrounded `make watchdog` asks the Stop rules' conditions every minute and exits, waking the session,
  only when one holds and the session has been inactive a minute (both knobs, GUESS); each wake is recorded and judged correct or
  not, a make target printing the share. A rightly idle session stops it with a reason. Its code is still to come.

**Escape**: a line of the final message starting `LANE_WAIT_OK: <why, two words or more>` passes the first three, recorded; over a
stall or an owed dispatch only for a stop the GM asked for or the soft cap's set-down. The pool's pause (`make pool-pause`)
stops handouts and silences none of the three (477 T400): a session the GM stopped, with nothing owed, is not held.
