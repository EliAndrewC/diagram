An idle session runs the expensive tests unattended, staggered and one at a time; the arming is switched off

- `arming_off`: a Stop arms nothing (`DEF_ARM` is false, a ruling), so no run starts by itself; only the GM raises turning it on
  again. A prompt still disarms, and `make idle-tests` runs by hand. The rules below hold where it is on.
- `stop_arms`: only the end of a turn arms, with a detached timer; a Stop while a timer lives does nothing.
- `wait_staggered`: the timer waits 60 to 120 minutes of awake time, the minute fixed by a hash of the session's name.
- `suspend_restarts`: a wall clock over 5 minutes ahead of the timer's own count is a suspend; the wait starts again in full.
- `one_runner`: one idle run at a time on the host, by `~/.claude/idle-tests.lock`; the loser waits 5 to 15 minutes and tries
  again, up to 6 hours after its arming.
- `make_waited_out`: no run starts while a `make` runs in its tree; it waits as a loser of the lock does.
- `whole_gate`: the run is `make idle-tests`, the whole `done` gate, never the FULL sweep.
- `own_record`: a run the timer started is recorded as `idle-done`, never `done`, so it neither grants nor revokes a push.
- `once_an_idle`: a run uses up its arming; the timer never arms itself again.
- `unchanged_skipped`: a tree unchanged since its last green idle run (the same commit and a clean tree: no uncommitted change
  and no new file git does not track, ignored files aside) is recorded as skipped, and nothing runs; after a red run, the next
  waits for a change.
- `prompt_ends_it`: a prompt disarms the timer and kills a run in progress, recorded as aborted.
- `verdict_told`: the next prompt says the last verdict once, in one line; its record is in the run records' `idle-log/`.
- `main_never`: nothing arms or runs in the main checkout.
- `coordinator_tree`: a session in any worktree arms, runs and disarms in the coordinator's tree.
- `gone_session`: a timer whose session has ended exits without a run.
- `seams_fixture_only`: the `IDLE_*` test settings are read only in a fixture outside this repository; elsewhere they are ignored,
  and a line says so.

**Escapes**: none, since nothing is refused.
