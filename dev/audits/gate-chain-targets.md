---
kind: adopted
title: the make targets of the gate and landing chain
for: every landing runs the same checks in the same order: make quick, make static and make hooks-test (together in make closing-checks), make done for engine code, and the landing targets
measured: 2026-12-01
measurement: make audit's gate runs (the run-log store): 2,711 reference runs of make done; on 2026-12-01 the 5 green runs shown took 64 to 405 s and 16 of the 25 shown were red in static (the last also in hooks-test); in make task-time SINCE=24h, 2026-12-01T01:52Z to 2026-12-02T01:52Z, 196 tasks landed (the make-target rows of every task section summed): make hooks-test 56 runs, 133.8 min; make static 6 runs, 18.8 min; make quick 2 runs, 0.8 min; make land 4 runs, 3.9 min; make land-tooling 4 runs, 7.0 min; the lane's make done and make land lines 158.2 min; make closing-checks, make guard, make bypass-audit, _quick and _reference are steps of these, not booked apart
command: make audit (Gate runs); make task-time SINCE=24h
falsifier: a check of the chain that has not turned a run red in ninety days while costing minutes a run, or a red that the next tier (the correctness tier, the push) always catches anyway
threshold: a step over 1 min a run with no red in ninety days (GUESS)
cost: make task-time books each target by name (Makefile targets the guard's table does not book, 1,685.7 min on the tasks' side in make task-time SINCE=24h, 2026-12-01T01:52Z to 2026-12-02T01:52Z, 196 tasks landed (the make-target rows of every task section summed), the sum over every target, these among them)
last-audited: never
cadence-days: 30
covers: make done
covers: make quick
covers: make _quick
covers: make static
covers: make hooks-test
covers: make closing-checks
covers: make land
covers: make land-batch
covers: make land-tooling
covers: make guard
covers: make bypass-audit
covers: make _reference
---

474 T04 (451 T260, 462 T260), the register's backfill, written 2026-12-02. make bypass-audit is the FULL run's prompt (a backgrounded FULL run is refused); make guard refuses a run in the mirror. The 16 static reds of the 25 runs shown for 2026-12-01 are the measurement to read first at the audit.
