# `rust/guard/` - the guards, continued

These are further rows of the guard crate's file table for the guards (`src/guards.rs`, `src/guards/`): [`03-guards.md`](03-guards.md)
reached the 20,000-byte bar, so new rows go here (477 T451). The index, [`../CLAUDE.md`](../CLAUDE.md), is attached with this
part. A path a row names bare is under `rust/guard/`, not under this `guide/` folder.

| file | look here when |
|---|---|
| `src/guards/coordinator_hooks/archive_merge.rs` | `COORDINATOR_ONLY_ORCHESTRATES.archive_merge` (477 T451): the coordinator's write under `specs/<feature>/archive/` while its tree has a `MERGE_HEAD` refused ahead of every escape and permit, naming `git merge --abort` then `make archive-split F=<feature>` |
| `src/guards/builder_confine_hooks/sleep.rs` | `builder_confine_hooks/sleep.rs` (477 T413): a builder's Bash call that only sleeps (`sleep <n>`, `tail -f /dev/null`, `tail --pid=$$`, bare or under `timeout`) while its plan review is unanswered (`builder_stop_hooks::review_in_flight`) refused naming `make wait-reply FORM=plan-review` and the launch's output file; a `tail --pid=<n>` on a process passes; `REVIEW_SLEEP_OK` escapes |
| `src/guards/pool_idle_hooks/autostart.rs` | `l7r-guard --watchdog-start` (477 T488): a `SessionStart` entry of `.claude/settings.json`, `asyncRewake`, that runs `make watchdog` for the coordinator's own session alone (no agent, no runner-started session, the tree the pool registry holds for the coordinator), none while its lock is held; the watchdog's wake answered exit 2 on stderr, which wakes the session; a stop, a refusal or an error silent |
| `src/guards/pool_idle_hooks/lane.rs` | the lane rule (477 T494): a running `make watchdog` of the clone (its lock held) passes the `Held` hold as a lane-wait does - it takes the lane's owed lines past the read mark (`l7r_gate_lane::wake::owing`) - and the `Stalled` hold (and a `LANE_WAIT_OK` over a stall) only where no lane runner lives, the case its own stall finding wakes for; with a runner alive the stall still asks the wait, which alone writes the heartbeat |
| `src/guards/stall_watchdog_hooks/pass.rs`'s `headless` | (477 T509) a registry entry whose `entrypoint` starts `sdk` (`claude -p`, the SDK) names in `tmux` the pane it was started from, never its own: `host_pane` reads it as no own pane and no host's, so a runner-started builder's stall is logged (`no tab, logged only`), never marked on the GM's pane (59455a97 retitled `%0` `STALLED 4h38m - b1-db`) |
