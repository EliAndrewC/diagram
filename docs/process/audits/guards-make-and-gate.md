---
kind: adopted
title: the guards that route work through make and batch the gate
for: every operation goes through its make target, the expensive gate runs once a task, the full measurement is batched, lookups are batched into one turn, and an edit of a guard is deliberate
measured: 2026-12-02
measurement: use, not yet benefit: make audit's guard firings, ~/.claude/guard-log/ from 2026-08-30 to 2026-12-02 (153,688 rows, the test fixtures' 4,446 left out) - make-only escaped 3,466, blocked 1,979, rewrote 38 (64%); gate escaped 214, blocked 10, rewrote 4 (96%); measure escaped 423, blocked 7, blocked-cadence 64 (98%); static-runs escaped 190, blocked 154, noticed 129 (55%); batching reminded 7,549, blocked 1,457; guard-file reminded 7,186, escaped 4,632, blocked 346 (93%). The minutes each call costs are not booked by make task-time (a hook's latency has no category of its own), so the time side is unmeasured
command: make audit (the Guard firings section); make guard-log GUARD=<name> for each; bash tests/hooks/test-<name>-hooks.sh
falsifier: it refuses correct work (a firing a reader of the guard log judges wrong), or its escape is taken as routine instead of the work it asks for
threshold: an escape rate past 50% over the thirty days before the audit, or one firing on correct work a month that a test does not already pin as fixed (GUESS)
cost: one hook call on each tool call its matcher names (scripts/hooks/l7r-guard.sh, one process); a refusal costs the session a turn; unbooked by make task-time
last-audited: never
cadence-days: 30
covers: rust/guard/command_rules/src/guards/make_only_hooks.rs
covers: rust/guard/command_rules/src/guards/gate_hooks.rs
covers: rust/guard/run_state/src/guards/measure_hooks.rs
covers: rust/guard/command_rules/src/guards/static_runs_hooks.rs
covers: rust/guard/tree_rules/src/guards/batching_hooks.rs
covers: rust/guard/command_rules/src/guards/guard_file_hooks.rs
---

474 T04 (451 T260, 462 T260), the register's backfill, written 2026-12-02. static-runs exists because `make static` was the most expensive step a builder repeated (feature 451 research R6). FIRST AUDIT OWED: five of the six are past the threshold. Much of it is the permit flow - make-only's and guard-file's escapes are GUARD_EDIT_OK permits granted by `make guard-edit` (292 runs, 112.6 min in make task-time SINCE=24h, 2026-12-01T01:52Z to 2026-12-02T01:52Z, 196 tasks landed (the make-target rows of every task section summed)) - and the audit asks whether a granted permit should count as an escape at all, and whether gate's and measure's escapes (GATE_OK, MEASURE_OK) are a rule that no longer fits the lane.
