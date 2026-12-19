---
kind: adopted
title: the guards on research fetches and the record
for: an archived page is read from the archive, a blocked domain is never fetched, the claims sheet is reached through its make targets, an assembled record page is edited at its fragment and frozen while checked, and a stage being rebuilt is written from its derivation
measured: 2026-12-02
measurement: use, not yet benefit: make audit's guard firings, ~/.claude/guard-log/ from 2026-08-30 to 2026-12-02 (153,688 rows, the test fixtures' 4,446 left out) - archive-first blocked 1,160; blocked-fetch blocked 5; claims-file blocked 8; record-edit blocked 1,064 (record_edit_gate is its prefilter, answering without a process a call that cannot concern the guard); phase-source blocked 48, escaped 16 (25%). The minutes each call costs are not booked by make task-time (a hook's latency has no category of its own), so the time side is unmeasured
command: make audit (the Guard firings section); make guard-log GUARD=<name> for each; bash tests/hooks/test-<name>-hooks.sh
falsifier: it refuses correct work (a firing a reader of the guard log judges wrong), or its escape is taken as routine instead of the work it asks for
threshold: an escape rate past 50% over the thirty days before the audit, or one firing on correct work a month that a test does not already pin as fixed (GUESS)
cost: one hook call on each tool call its matcher names (scripts/hooks/l7r-guard.sh, one process); a refusal costs the session a turn; unbooked by make task-time
last-audited: never
cadence-days: 30
covers: rust/guard/tree_rules/src/guards/archive_first_hooks.rs
covers: rust/guard/run_state/src/guards/blocked_fetch_hooks.rs
covers: rust/guard/tree_rules/src/guards/claims_file_hooks.rs
covers: rust/guard/tree_rules/src/guards/record_edit_hooks.rs
covers: rust/guard/tree_rules/src/guards/record_edit_gate.rs
covers: rust/guard/run_state/src/guards/phase_source_hooks.rs
---

474 T04 (451 T260, 462 T260), the register's backfill, written 2026-12-02. archive-first's 1,160 refusals are 1,160 fetches the archive answered instead of the web (the GM 2026-10-10, its header). record_edit_gate exists for the cost side: the prefilter answers without spawning the guard (feature 449 T053).
