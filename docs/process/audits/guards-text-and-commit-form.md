---
kind: adopted
title: the guards on text and command form
for: house style corrected at the write, no README written, a bash command's known mistakes refused before it runs, new record files on reserved prefixes, and every review-ledger row whole
measured: 2026-12-02
measurement: use, not yet benefit: make audit's guard firings, ~/.claude/guard-log/ from 2026-08-30 to 2026-12-02 (153,688 rows, the test fixtures' 4,446 left out) - house-style rewrote 377, warned 217, blocked 1; readme blocked 23; shell-check rewrote 398, blocked 332; new-file blocked 23, escaped 3 (12%); ledger blocked 32, escaped 1 (3%). The minutes each call costs are not booked by make task-time (a hook's latency has no category of its own), so the time side is unmeasured
command: make audit (the Guard firings section); make guard-log GUARD=<name> for each; bash tests/hooks/test-<name>-hooks.sh
falsifier: it refuses correct work (a firing a reader of the guard log judges wrong), or its escape is taken as routine instead of the work it asks for
threshold: an escape rate past 50% over the thirty days before the audit, or one firing on correct work a month that a test does not already pin as fixed (GUESS)
cost: one hook call on each tool call its matcher names (scripts/hooks/l7r-guard.sh, one process); a refusal costs the session a turn; unbooked by make task-time
last-audited: never
cadence-days: 30
covers: rust/guard/shared/hooks/src/guards/house_style_hooks.rs
covers: rust/guard/command_rules/src/guards/readme_hooks.rs
covers: rust/guard/command_rules/src/guards/shell_check_hooks.rs
covers: rust/guard/run_state/src/guards/new_file_hooks.rs
covers: rust/guard/tree_rules/src/guards/ledger_hooks.rs
covers: KEPT_FOR
---

474 T04 (451 T260, 462 T260), the register's backfill, written 2026-12-02. Rewriting where the fix is exact (house-style, shell-check's `-m` heredoc) costs the session nothing; a refusal costs a turn. The record's own house-style rules are the root CLAUDE.md's.

`ledger_hooks.rs`'s `KEPT_FOR` (3600 s, a GUESS) is how long a slow owed listing's words are the notice of every commit and none is run
again. The listing took 21.4 s and 6.4 s in the foreground of a commit at load 200 (2026-12-23); a commit now waits 1 s for it.
