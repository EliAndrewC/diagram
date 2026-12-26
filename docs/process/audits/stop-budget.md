---
kind: adopted
title: the Stop's one-second budget and its per-turn total row
for: the coordinator's turn ends without a wait of seconds in its hooks, every turn, and each turn's guard time is on record against the GM's bar
measured: 2026-12-16
measurement: the coordinator's Stops before 477 T648: pool-idle-hooks 10.1-10.2 s on 21 Stops, the watchdog-wait's 10 s bound (stop-timing.tsv, its rows of 9.9-10.5 s counted, measured 2026-12-17); after T627's binary the guard's rows summed 0.32-0.35 s over three Stops 00:44-00:51Z at load ~10-13 (stop-timing.tsv); the budget test's own run: 0.240 CPU s and 10.011 s waited on the old wait, red, and under the budget after, passing at load ~49 (make rust-test ONLY=stop_budget, 2026-12-16)
command: the test binary of `rust/guard` with `--include-ignored --nocapture stop_budget` (`GUARD=<path>` for a guard not yet shipped); the coordinator's `(all)` rows of ~/.claude/guard-log/stop-timing.tsv
falsifier: the budget test red on a change that does not slow a real Stop (a host-load red), or the coordinator's `(all)` rows over the budget on Stops the test passed
threshold: two such reds in 30 days, or one `(all)` row in 20 over 1 s on a quiet machine (GUESS)
cost: the test's two runs of the shipped guard, by hand alone; the row, one line a Stop in stop-timing.tsv
last-audited: never
cadence-days: 30
covers: STOP_BUDGET_SECS
covers: rust/guard/src/stop_budget.rs
---

477 T648 (the GM, `F477/request.md`, "2026-12-16: the Stop hooks under one second": all of the Stop hooks' work that asks no model,
in total). `STOP_BUDGET_SECS` is the GM's figure, not a knob. The `(all)` row ends each Stop's rows of stop-timing.tsv with its
guards' seconds summed, the turn's total read without adding rows by hand. The budget test runs the shipped guard's Stop as one process, as
`l7r-hook Stop` does (its own test binary until S1906, 2026-12-26), and holds its whole time, CPU and waiting together, under the budget: the plan review (rounds 1 and 2,
2026-12-16) ruled a CPU bar alone, or a bar on each half, too loose. Weighed and not built: a notice at a turn end over the budget,
since a refusal or notice at the Stop wakes the coordinator's whole context. The user-level entries' share (tab-title, issue_watch,
wakeup-guard) is outside the repository and the row: 477 T673.
