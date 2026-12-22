---
kind: adopted
title: the git and working-tree safety guards
for: no conflicted, discarded, force-pushed, rewritten or branched history, and no write in the mirror, in gm-assistant's tree or under a running gate, so a session never loses or voids work
measured: 2026-12-02
measurement: use, not yet benefit: make audit's guard firings, ~/.claude/guard-log/ from 2026-08-30 to 2026-12-02 (153,688 rows, the test fixtures' 4,446 left out) - conflict-marker blocked 149, escaped 2 (1%); discard blocked 118, escaped 408 (78%); repo-safety blocked 6; no-branch blocked 8, escaped 50 (86%); main-tree blocked 223, rewrote 208, escaped 59 (21%); gm-tree blocked 1; clone-sync blocked 70, permitted 118; gate-write blocked 42, escaped 1 (2%). The minutes each call costs are not booked by make task-time (a hook's latency has no category of its own), so the time side is unmeasured
command: make audit (the Guard firings section); make guard-log GUARD=<name> for each; bash tests/hooks/test-<name>-hooks.sh
falsifier: it refuses correct work (a firing a reader of the guard log judges wrong), or its escape is taken as routine instead of the work it asks for
threshold: an escape rate past 50% over the thirty days before the audit, or one firing on correct work a month that a test does not already pin as fixed (GUESS)
cost: one hook call on each tool call its matcher names (scripts/hooks/l7r-guard.sh, one process); a refusal costs the session a turn; unbooked by make task-time
last-audited: never
cadence-days: 30
covers: rust/guard/shared/hooks/src/guards/conflict_marker_hooks.rs
covers: rust/guard/tree_rules/src/guards/discard_hooks.rs
covers: rust/guard/tree_rules/src/guards/repo_safety_hooks.rs
covers: rust/guard/tree_rules/src/guards/no_branch_hooks.rs
covers: rust/guard/tree_rules/src/guards/main_tree_hooks.rs
covers: rust/guard/tree_rules/src/guards/gm_tree_hooks.rs
covers: rust/guard/upkeep/src/guards/clone_sync_hooks.rs
covers: rust/guard/command_rules/src/guards/gate_write_hooks.rs
---

474 T04 (451 T260, 462 T260), the register's backfill, written 2026-12-02. Each guard's module header names the incident that filed it (a conflicted merge committed twice in a day, a `git checkout --` typed as a note and run, two gates voided by a write mid-run, a money session's edits left in gm-assistant's tree). FIRST AUDIT OWED: discard (78%) and no-branch (86%) are already past the threshold - discard's 408 escapes are DISCARD_OK against 115 refusals, and 27 of no-branch's 50 are MAIN_PUSH_OK - so the audit reads what those escapes were for and whether the guard should pass that work without an escape.
