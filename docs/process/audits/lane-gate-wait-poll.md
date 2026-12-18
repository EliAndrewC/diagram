---
kind: adopted
title: the lane's wait on a killed runner's gate before its tree is brought, and the 1 s between two readings of the gate lock
for: a runner restarted while a killed runner's make done still runs in the lane's tree does not reset the tree under that gate - it writes one gate-wait line naming the holder's pid and reads the tree's gate lock every GATE_POLL_S until the holder ends, then brings the tree (464 T82; rust/gate/crates/lane_batch/src/run/bring.rs)
measured: unmeasured
first-audit: the next month of the lane's log (l7r-lane/lane.jsonl) - each gate-wait line's span to the batch's next line, the number of lock readings it took (span / GATE_POLL_S), and whether any wait outlived its holder by more than one poll
measurement: none yet of the knob. The need, from batch lane-26 (2026-11-30): the session killed the live runner at 01:27Z mid-way through attempt 2, whose make land gate ran on to 01:32Z; the restarted runner reset the tree under it, its own make land was refused by the gate lock, and the refusal was read as a red placed on no change and bisected
command: make rust-test CRATE=rust/gate/crates/lane_batch ONLY="gate_wait"
falsifier: a gate-wait that lasted more than one poll past its holder's end (the poll too slow for the lane's turnaround), or the runner's lock readings showing up in a profile of the lane's work (the poll too fast)
threshold: either, once in a month of the lane's batches (GUESS)
cost: one read of the gate lock and of /proc each second, inside the runner's own process, only while a killed runner's gate still holds the tree - booked to no task (the lane's runner is detached); the wait itself is the old gate's remaining minutes, the cost of not resetting the tree under it
last-audited: never
cadence-days: 30
covers: GATE_POLL_S
covers: GATE_LOCK_POLL_S
---

464 T82 (`rust/gate/crates/lane_batch/src/run/bring.rs`, `gate_left`). GATE_POLL_S = 1 s is a GUESS: a gate runs for minutes (the
lane's attempts of 2026-11-28 ran 0.3 to 28.5 minutes, `docs/process/audits/lane-hold.md`), so one second after its end is a small fraction of
the wait, and one reading of the lock file and of `/proc` costs nothing beside it. No record states the figure: it is a knob to
move, never a target to defend.

Decided and recorded, each with what was weighed:

- WAITED, NOT KILLED. The old gate ends by itself and no output of it is read; killing it would leave its children (a plain `kill`
  of the runner's pid already left its process group running, which is how the case arose) and save only its remaining minutes.
- POLLED, NOT BLOCKED ON THE LOCK. Taking the gate lock itself (a blocking `flock`) would hold the lock the runner's own `make done`
  must take next. Reading the holder (`l7r_gate_tree::lock::holder`) leaves the lock to the gate that wants it.

The same 1 s poll is `GATE_LOCK_POLL_S` in `rust/gate/crates/lane_batch/src/run/gate_lock.rs` (464 T88: the refused gate's live
holder waited out before the attempt runs again), the same knob on the same lock, covered here; a change of one moves the other.
464 T88 named it `POLL_S`, which the register read as covered by `docs/process/audits/lane-runner.md`'s `covers: POLL_S` - the runner's own
5 s poll in `runner.rs`, a match by name only; 464 T91 renamed it so its coverage is this entry's.

Entry written by 464 T96: `l7r-gate check audit-register --range f9c990482f^ HEAD` listed `GATE_POLL_S` uncovered.
