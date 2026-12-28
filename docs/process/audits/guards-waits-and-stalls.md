---
kind: adopted
title: the guards on waits, stalls and stopping
for: no wait the harness can track is polled, no stalled agent or session goes unseen, no finished run is reported as running, no timed wakeup outlives its loop, and no session or builder stops with its work half done
measured: 2026-12-02
measurement: use, not yet benefit: make audit's guard firings, ~/.claude/guard-log/ from 2026-08-30 to 2026-12-02 (153,688 rows, the test fixtures' 4,446 left out) - no-poll rewrote 3,000, blocked 778, escaped 1,534 (66%); agent-stall reminded 42; stall-watchdog started 10; wakeup blocked 86; finished-run reminded 4,060, blocked 460; set-down blocked 393; builder-stop blocked 295, passed 400, escaped 42 (12%); idle-tests none (arming off since the GM's 2026-09-06 switch). The minutes each call costs are not booked by make task-time (a hook's latency has no category of its own), so the time side is unmeasured
command: make audit (the Guard firings section); make guard-log GUARD=<name> for each; bash tests/hooks/test-<name>-hooks.sh
falsifier: it refuses correct work (a firing a reader of the guard log judges wrong), or its escape is taken as routine instead of the work it asks for
threshold: an escape rate past 50% over the thirty days before the audit, or one firing on correct work a month that a test does not already pin as fixed (GUESS)
cost: one hook call on each tool call its matcher names (scripts/hooks/l7r-guard.sh, one process); a refusal costs the session a turn; unbooked by make task-time
last-audited: never
cadence-days: 30
covers: rust/guard/command_rules/src/guards/no_poll_hooks.rs
covers: rust/guard/run_state/src/guards/agent_stall_hooks.rs
covers: rust/guard/run_state/src/guards/stall_watchdog_hooks.rs
covers: rust/guard/tree_rules/src/guards/wakeup_hooks.rs
covers: rust/guard/run_state/src/guards/finished_run_hooks.rs
covers: rust/guard/shared/set_down/src/guards/set_down_hooks.rs
covers: rust/guard/builders/src/guards/builder_stop_hooks.rs
covers: rust/guard/upkeep/src/guards/idle_tests_hooks.rs
covers: KEPT_S
covers: RECORD_SLACK
covers: RUNS_NAMED
covers: SETTLED_SECS
---

474 T04 (451 T260, 462 T260), the register's backfill, written 2026-12-02. A polled wait costs a model turn a check; a missed stall cost hours (a check session sat two and a half hours done, stall-watchdog's header). FIRST AUDIT OWED: no-poll (66%) is past the threshold, 1,328 of its escapes POLL_OK (one standing user is the detached page-session queue the harness cannot track, rust/gate/crates/pages/src/runner.rs WAIT); idle-tests is dormant and the audit asks whether it should be retired.

S2255, 2026-12-28, each a GUESS. A finished run's report (`finished_run_hooks/background.rs`): `KEPT_S`, 7 days, is how long a note waits for its session,
past the longest break one is taken up after; `RECORD_SLACK`, 5 s, how long after a gate's last word its record may be stamped and still be its own;
`RUNS_NAMED`, 20 (`rust/gate/crates/core/src/logs.rs`), how many of a tree's runs are named for it. One of them is wrong where a finished run is
never told, or told as another's. `SETTLED_SECS`, 7200 s (`agent_stall_hooks.rs`), is how long a transcript that waits for nothing stands still before
its agent is taken as settled: the two hours at which the harness stops a background run. It is too short where an agent at work is passed over as settled.
