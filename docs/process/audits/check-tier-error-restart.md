---
kind: adopted
title: the seconds a correctness tier runner stopped on its step's error waits before the lane's runner starts it again
for: a correctness tier runner whose step failed (its `stop` line `error: ...`) is started again by the lane's runner (rust/gate/crates/lane_runner/src/runner/check/revive.rs, `errored`, 477 T433) instead of waiting for a hand-in, a filing or the session's `make lane-start`, so `develop` keeps being promoted
measured: unmeasured
first-audit: the next month of the lane's log (l7r-lane/lane.jsonl) - each `restart` line keyed `errored`, the seconds from its `stop` line to the restart, and how many restarts one error took before `staging` moved (a run of restarts on the same error is a step that fails every time)
measurement: none yet of the knob. The need, observed 2026-12-12, method: the four `stop` lines of l7r-lane/lane.jsonl - check-2432 (21:58:02Z), check-2434 (23:16:36Z), check-2435 (23:49:32Z) and check-2436 (00:15:04Z) each stopped the runner on `error:`, and it came back only 24 s to 6.8 min later by the session's `make lane-start` or `make file-staged`; staging stood 19-20 commits ahead of develop meanwhile
command: make rust-test CRATE=rust/gate/crates/lane_runner ONLY="runner::check::revive"
falsifier: more than 3 restarts in a row on the same error in a day (a step failing every time, each restart a build and a start for nothing), or an error stop the lane's runner left standing past 10 minutes while the lane's runner lived
threshold: either one in a month of the lane's log (GUESS)
cost: one tier start (its build where stale, seconds to minutes) a restart, on a detached runner's time, booked to no task, against the tier standing dead until the session notices (the `frozen` line comes 30 minutes after the last snapshot)
last-audited: never
cadence-days: 30
covers: ERROR_WAIT_S
---

477 T433 (`rust/gate/crates/lane_runner/src/runner/check/revive.rs`). ERROR_WAIT_S = 120 s is a GUESS: longer than a kill's 30 s grace
(`GRACE_S`, which waits out a stopper not yet done writing its line), so an error every step meets costs one start each two minutes,
not one a poll. A restart never runs the same red snapshot again (`snapshot::step`'s `ran_red`): it waits for `staging` to move, as
the stopped runner would have. No record states the figure: it is a knob to move, never a target to defend.

Decided and recorded, each with what was weighed:

- RESTARTED, NOT LEFT. A runner left dead holds every hand-in off `develop` until someone notices; the 2026-12-12 stops were each
  noticed by the session, once 30 minutes after the last snapshot.
- WAITED, NOT AT ONCE. An error the next step meets again (a tree that cannot be brought) would restart the runner every poll.
