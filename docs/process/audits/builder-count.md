---
kind: adopted
title: the number of builders at once
for: the session runs as many builders as the machine and the coordinator carry and no more, so a tree more means hand-ins more and not memory lost, waits on the build slots or a coordinator that cannot keep the trees filled
measured: 2026-11-28
measurement: the count stands at four (builder_queue::BUILDERS and builder_pool::CAP, each a GUESS) with a fifth tree ON TRIAL since 2026-11-28T20:06:40Z (diagram-backlog-b2), neither constant yet moved (461 T159 moves them); at four trees held, warm caches, anonymous memory 3.95 / 5.15 / 7.02 GiB median / 90th / max of a 10 GiB cap over 2.7 h with a rust-analyzer holding 3.0 GiB of it (1.36 / 2.70 / 8.43 over 14.2 h before it), no OOM kill and no sample over 9.0 GiB in 15,937 samples, CPU stall 0.7 s a 10 s sample, slot waits 1.15 minutes a tree-hour, a code task's brief-to-hand-in median 19.5 minutes at a median of 110 non-test and 118 test lines handed in and 25.2 at 224 and 352, hand-ins a clock hour a median of 7 to 8 at those sizes; three against four before the lane - 6.36 against 7.80 hand-ins a wall hour over 11.6 h and 14.5 h, the coordinator integrating for 29 of those 37 hours - does not carry past the lane, and since 461 T101 the record holds 0.60 h at four and 0.20 h at five (docs/process/MEASURED_MAX_BUILDERS/measurements/2026-11-28/t35-builders/results.md)
command: T35_UNTIL=<ISO UTC> python3 docs/process/MEASURED_MAX_BUILDERS/measurements/2026-11-28/t35-builders/t35-analyze.py (the tables by trees held, each regime); python3 docs/process/MEASURED_MAX_BUILDERS/measurements/2026-11-28/t35-builders/t35-lane.py (the lane's queue wait); make task-time SINCE= UNTIL= (tokens a landed task by model, the cross-blocking row, the window's time-weighted trees held); make sampler-report
falsifier: over a like window (461 FR-010) at five trees held, hand-ins a clock hour at or under four's median of 7, or any threshold of the record's section 7 met - then five carries nothing more and the count goes back to four; at four, an OOM kill or an anonymous-memory sample over 9.0 GiB - then the rust-analyzer goes first (461 T157) and three is measured
threshold: back to four on one OOM kill, one sample over 9.0 GiB or a minute over 8.0 GiB, a memory stall over 180 s an hour, a CPU stall median over 2.0 s a sample across an hour, a fix's brief-to-hand-in median, in its size band, over half again four's (25 minutes at 50 to 200 code and test lines, 32 at 200 to 600), a release-to-handout median over 3 minutes, or a hand-in's median wait for its landing over 30 minutes; every one a GUESS knob set from the four-tree rows
cost: a fifth tree's build cache (2.7 GB the hour it was made, 7 to 13 GB once warm) and its first cold checks (166 to 198 s, 451 T520); a fifth builder's tokens, not yet read at five
last-audited: 2026-11-28
cadence-days: 7
covers: rust/guard/shared/queue/src/builder_queue.rs
covers: BUILDERS
---

The GM's sixteenth process-reviewer message (2026-11-27, `specs/449-rust-codebase/port-talk-gm-goal.md`) asked for the
measurements and a count settled for now; 461 T35 read the record on 2026-11-28 and could not settle five against four from it,
so the count is four with five on trial. The trial was started by the session at 20:06:40Z, before the rust-analyzer (461 T157)
was dealt with and while the hooks still read four (461 T161): until 461 T159 moves the constants, the pool-idle Stop guard does
not hold a free fifth tree and the cache sweep does not keep its cache.

`docs/process/audits/parallel-builder-count.md` (2026-11-26: two code builders at once) is the count's earlier entry, measured before the
pool, the build slots and the lane; this entry is the standing one and T159 retires that one with the constants.

Not measured: a like window at five; tokens a landed task at five; whether five builders' tasks overlap in their crates more
often at hand-in. The audit re-runs the commands over the trial's window.
