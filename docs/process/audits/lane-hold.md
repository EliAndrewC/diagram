---
kind: adopted
title: the lane's hold, make lane-hold and make lane-release, and the age at which the Stop rule holds a turn over it and make lane-wait wakes
for: a landing by hand holds the landing lane with a recorded hold that no builder's hand-in undoes - a hand-in commits and queues and starts no runner, make lane-start starts only the correctness tier's runner, a running runner ends between batches - the coordinator's next prompt names the hold in one line, once until it changes (the clone-sync prompt hook, 468 T107), the pool-idle Stop guard holds the coordinator's Stop once a hold, when hand-ins have waited under it LANE_HOLD_STALE_S or it is DELIBERATE_STOP_REMIND_S old (477 T750), and make lane-wait wakes the coordinator once at the same age (461 T152)
measured: unmeasured
first-audit: the next week of landings by hand - from l7r-lane/lane.jsonl's hold and release lines, how long each hold stood and how many hand-ins queued under it; from make guard-log GUARD=pool-idle, how often lane-held-remind blocked a Stop (once a hold, no escape since 477 T750)
measurement: none yet of the knob. The need, from the session of 2026-11-28: make lane-stop held the lane and a hand-in restarted it three times (T108's at ~19:08Z, whose batch 461-17 landed under the hand landing's gate and refused its push on a merge conflict in plan-done.md; T146/T144's at ~19:18Z, stopped by hand with NOW=1; once more before the re-landing)
command: make rust-test CRATE=rust/gate/crates/lane ONLY="hold"
falsifier: a hold still in use (its hand landing's gate running) reminded at a Stop more often than a forgotten one is released by its reminder (the bounds too short), or hand-ins found waiting under a forgotten hold for hours after its one reminder, or with none (the bounds too long, or the coordinator's Stops too rare for a Stop rule to carry it)
threshold: either, twice in a week of landings by hand (GUESS)
cost: one read of a missing file at each coordinator prompt and Stop, each runner tick and each wait tick while no hold stands; while one stands, one line of context at the next prompt, once until it changes, and, past a bound, one blocked Stop a hold and one line of make lane-wait (each a wake of the coordinator's whole context), the wait reading the lane's log and the hand-ins each tick past the bound until it is said
last-audited: never
cadence-days: 30
covers: STALE_S
covers: REMIND_S
---

461 T152 (`rust/guard/shared/lane/src/lane_hold.rs`, `rust/gate/crates/lane/src/hold.rs`, `rust/guard/builders/src/guards/pool_idle_hooks.rs`).
STALE_S = 1800 s (the knob `LANE_HOLD_STALE_S`) is a GUESS: the lane's own gate attempts of 2026-11-28 ran 0.3 to 28.5 minutes (the
`run` lines of its log, as `wake.rs`'s STALL_S records them) and a landing by hand runs that gate once, so a hold past 30 minutes
with hand-ins queued behind it is more likely forgotten than in use. No record states the figure: it is a knob to move, never a
target to defend. A hold nothing waits under holds no Stop however old, since it delays no one's work.

Decided and recorded, each with what was weighed:

- THE HOLD ASKS THE RUNNER'S STOP ITSELF. The runner reads the hold at each tick, between batches, and ends with a `stop` line whose
  `why` is `make lane-hold`; a runner coming up under a hold leaves before its lock. Not taken: having `make lane-hold` write the
  stop request `make lane-stop` writes - that file names one pid and is dropped by the next runner at its start, which is the
  restart the hold exists to prevent; and leaving the caller to run `make lane-stop` too - a second command to forget.
- THE RELEASE STARTS THE RUNNER where a hand-in waits or a batch is open, from phase 2's base. The hand-ins queued under the hold
  started none, so without it they lie unserved until the next hand-in and `make lane-wait` calls it a fault 30 seconds on.
- UNDER A HOLD `make lane-wait` WRITES NEITHER DEATH LINE - not the open batch's, not the unserved hand-ins'. Both tell the
  coordinator to run `make lane-start`, which the hold refuses. Cost: a batch a killed runner left open under a hold is said only
  by `make lane` until the release, whose start resumes it.
- A HOLD FILE THAT DOES NOT PARSE IS A HOLD. Read as free, a damaged file would start a runner under the landing it was placed for.
- A STANDING HOLD IS NAMED AT EVERY PROMPT, NEVER AT A PASSING STOP. The clone-sync prompt hook prints its one line beside the
  lane's unread lines (`clone_sync_hooks.rs`, the one mechanism a prompt already has: 461 T20's lines and 461 T143's owed note are
  the same printed text). Not taken: printing it at a passing Stop, as the build half first did - a Stop hook's plain output is
  not read by the model, and its `additionalContext` keeps the turn going (461 T143's finding from the hook documentation). Where
  another rule of the pool-idle guard holds the Stop, its block ends with the same line (`lane_hold::Standing::line`, one wording).
  A printed prompt line used to drop another guard's `Notice` of the same prompt (`protocol::run` returned it first), which a
  hold would have made constant: fixed in this task, the printed line now first among the notices (461 T158, built here).
- A HOLD GONE STALE WAKES `make lane-wait` ONCE (`wake::held_stale`; the plan review's ruling). The Stop rule and the prompt's line
  reach the coordinator only when it takes a turn; a hold forgotten right after its landing is younger than the bound at that
  turn's Stop, and nothing else would wake the session. So at the same bound, with a hand-in waiting or a batch open under the
  hold, the wait writes one `owed` line naming the hold and `make lane-release`, said once a hold. A YOUNG hold stays quiet:
  waking the coordinator over its own deliberate state, mid-landing, costs a read of its whole context for nothing.
- `make land` AND `scripts/land-alone.sh` DO NOT READ THE HOLD. The hold exists FOR a landing by hand: a landing refused under
  it would refuse the landing it was placed to protect. The coordinator places it before and releases it after; the Stop rule
  catches one forgotten. Having the hand landing place and release it itself is filed, not built here.

477 T750 (`rust/guard/shared/lane/src/deliberate.rs`): a recorded hold is a deliberate stop - the lane's stall is not asked under it - and the
stale-hold Stop is said ONCE a hold, its `LANE_HOLD_OK` escape retired. REMIND_S = 7200 s (the knob `DELIBERATE_STOP_REMIND_S`) is
a GUESS: past it a hold nothing waits under is reminded once too, well past a hand landing's one gate run (0.3 to 28.5 minutes
above). The falsifier above reads now as: a reminder for a hold still in use, or a forgotten hold left standing after its reminder.
