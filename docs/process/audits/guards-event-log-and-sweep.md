---
kind: adopted
title: the event log and the scratch sweep
for: where a feature's time went is counted from one line a hook event, and a finished session's scratch is removed so the disk holds
measured: 2026-12-02
measurement: use, not yet benefit: make audit's guard firings, ~/.claude/guard-log/ from 2026-08-30 to 2026-12-02 (153,688 rows, the test fixtures' 4,446 left out) - event-log writes a line a hook event and records no firing; scratch-sweep removed 35,404 files over 194 sweeps. The minutes each call costs are not booked by make task-time (a hook's latency has no category of its own), so the time side is unmeasured
command: make audit (the Guard firings section); make guard-log GUARD=<name> for each; bash tests/hooks/test-<name>-hooks.sh
falsifier: it refuses correct work (a firing a reader of the guard log judges wrong), or its escape is taken as routine instead of the work it asks for
threshold: an escape rate past 50% over the thirty days before the audit, or one firing on correct work a month that a test does not already pin as fixed (GUESS)
cost: one hook call on each tool call its matcher names (scripts/hooks/l7r-guard.sh, one process); a refusal costs the session a turn; unbooked by make task-time
last-audited: never
cadence-days: 30
covers: rust/guard/shared/event_log/src/guards/event_log_hooks.rs
covers: rust/guard/run_state/src/guards/scratch_sweep_hooks.rs
---

474 T04 (451 T260, 462 T260), the register's backfill, written 2026-12-02. The event log is the input of make task-time, make where-time and the audits' own measurements; the sweep came of the GM's "Fix those leaks as well" (feature 449 T103). Its test is make rust-test CRATE=rust/guard ONLY=scratch_sweep_hooks (no shell suite of its own).
