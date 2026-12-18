---
kind: adopted
title: the landing lane's batch cap
for: a batch of the lane is every waiting hand-in, whatever its feature, up to LANE_MAX changes - no limit by default (461 T101, the GM 2026-11-28) - what bounds a landing being the freeze, a batch's changes read once when it forms (461 plan D5, D14, T14)
measured: unmeasured
first-audit: 461 T23's real batch, and trial 458's batch sizes against attempts, read from lane.jsonl
measurement: a replay, an estimate (461 T101, lane.jsonl and the pool's log read 2026-11-28 about 16:45Z): the 50 hand-ins that formed 23 batches under the cap of 6 and one feature a batch form 16 with neither, 8 of them of two features, the largest of 10; gate runs are not replayable, their floor one a batch, 16 against the 41 run. The cap was 6 until T101, seeded from the two-tier threshold's "about six tasks" (docs/process/process-decisions.md), which is the most that may wait without a gate, and from the 63-task batch of 2026-11-27 that took 14 attempts, whose attempts were not shown to be its size's (461 spec; T101's plan section)
command: make rust-test CRATE=rust/gate/crates/lane_batch ONLY="batch::tests"
falsifier: with no cap, batches whose unplaced red is halved for more gate minutes than the smaller batches they replaced would have run (about log2(n) more runs a halving), read from lane.jsonl's run minutes, batch sizes and attribute lines; with a cap set, batches cut at it whose next batch waits behind them for more gate minutes than a red attempt of the larger batch would have cost
threshold: over a week of the lane's landings, more than half the batches of over six changes halved on a red no change was placed on (GUESS: a cap then saves gate runs; set it at the size where the halving's minutes pass the replaced batches')
cost: the gate minutes of each extra batch the cap forms (lane.jsonl's run lines, booked by make task-time to the landing's own Phase lines)
last-audited: never
cadence-days: 30
covers: LANE_MAX
covers: LANE_WAIT_S
---

461 T14, T101 (`rust/gate/crates/lane_batch/src/batch.rs`). LANE_MAX is no limit (`usize::MAX`; it was the plan's GUESS of 6 until T101, D5), still a
knob: a number set there cuts a batch as before. With LANE_WAIT_S = 0 (a batch starts as soon as
the lane is idle and a hand-in waits; no constant, since the step forms at once). Weighed in the plan and not taken: Mergify's default
30 s wait (with a gate of minutes, hand-ins gather behind a running batch anyway). Trial 458's verdict resets both.
