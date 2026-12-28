---
kind: adopted
title: the landing's waits, retries and memory reserve
for: a landing waits for its claims round and for a held git lock as long as they take and no longer, and sizes the cohort's workers so the gate keeps its memory
measured: 2026-11-25
measurement: HANDOFF_FRESH_S 24 h: 26 of the clone's 538 handoffs (measured 2026-11-25) named a task open in another feature and were 2-5 days old, none younger; GATE_RESERVE_MB 3,500: the gate's peak 3.1 GB on six workers (measured 2026-10-04); CLAIMS_WAIT_S 1,200 and CLAIMS_POLL_S 15 (405 T50, D23), MAX_AGE_S 1,200 (the claims mark's age, the same wait), COMMIT_TRIES 3 and COMMIT_POLL_MS 500 (451 T242) and ROLL_MB 500 (the Makefile's per-roll allowance) carry no measurement of their own
command: make audits (BACKFILL names any of these uncovered); grep -n 'const <NAME>:' in the files named in the prose
falsifier: a landing that waited out CLAIMS_WAIT_S with the round still running, a commit lost after its three tries, or a cohort sized by the reserve that ran out of memory (memguard's kill notice naming a landing)
threshold: one of each in thirty days (GUESS)
cost: the claims wait is booked to the landing (make task-time's `landing`, 2.2 min of the tasks' side and 1.8 of the landings' in make task-time SINCE=24h, 2026-12-01T01:52Z to 2026-12-02T01:52Z, 196 tasks landed (the make-target rows of every task section summed)); the retries a 500 ms sleep each
last-audited: never
cadence-days: 30
covers: CLAIMS_WAIT_S
covers: CLAIMS_POLL_S
covers: COMMIT_TRIES
covers: COMMIT_POLL_MS
covers: HANDOFF_FRESH_S
covers: GATE_RESERVE_MB
covers: ROLL_MB
covers: MAX_AGE_S
---

474 T04 (451 T260, 462 T260), the register's backfill, written 2026-12-02. Files: rust/gate/crates/land_run/src/lib.rs (CLAIMS_*), land/writers.rs (COMMIT_*, HANDOFF_FRESH_S), land/memory.rs (GATE_RESERVE_MB, ROLL_MB), claims/src/claims/flight.rs (MAX_AGE_S). The plan review of 451 T259 named T242's three by name.

MEMWATCH_FRESH_S went with S2044 (2026-12-28): the shared limit and its use are read from the sampler's files, as fresh as `mem_limit.rs` asks (FRESH_S), no longer from memwatch's notices, whose words had changed.
