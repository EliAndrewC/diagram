---
kind: adopted
title: the seconds between two readings of origin/main while a gate runs beside an owed tier review
for: a gate beside an owed tier review whose batch main has taken whole by another route is stopped within L7R_LANE_MAIN_S seconds (the stream's MAIN_KNOB, default MAIN_S, 30) and its batch ended as superseded, so no gate runs on for a batch nothing will land (rust/gate/crates/lane/src/runner/run/stream.rs, overtaken; snapshot/review.rs, beside_if)
measured: 2026-12-05
measurement: 468 T162's report (/diagram/.git/l7r-reports/468-T162.md, its script 468-t162-when.py over lane.jsonl's batch and end lines and the origin/main reflog of the backlog clone): of 23 superseded batches the reflog covers, 4 had their beside gate still running when main took every change - lane-72 2.3 min, lane-73 6.5, lane-100 11.2, lane-103 8.6, 28.6 min over 2026-11-28 to 12-05; the other 19 ended 0.1 to 0.2 min after main moved. Not yet measured with the poll in place.
command: make rust-test CRATE=rust/gate/crates/lane ONLY="runner::run::tests::snapshot::review::beside"; grep '"superseded":true' .git/l7r-lane/lane.jsonl
falsifier: over the next ten beside gates main overtakes, one that runs more than twice the knob past main's move (the poll not firing), or a fetch failure or stall in a reading that delays a gate's end
threshold: one such gate in ten (GUESS; it reopens the knob)
cost: one `git fetch origin main` and one `git log` over the batch's changes every 30 s while a beside gate runs, about a second each, in the runner, not on any builder's path
last-audited: never
cadence-days: 30
covers: L7R_LANE_MAIN_S
covers: MAIN_KNOB
covers: MAIN_S
---

468 T166: the runner, inside a gate beside an owed review, read nothing of main, so a batch the GM's direct route had landed whole
gated on to its end. No words of the GM's set the value; 30 s is a GUESS against the 2.3 to 11.2 minutes measured, a reading cheap
beside a gate of minutes. `0` reads main at every tick of the wait (100 ms).
