# FINISHED_RUN_REPORTED: history

Append-only: one dated entry a change.

## 2026-12-07

Made by feature 481 T08 (spec FR-001 to FR-003; plan D13, D14), label `CONVENTION`. Moved verbatim from `docs/guidance/process/guards/03-guard-table.md` at cb60627bad, its relative links rewritten for this directory: the row opening "a FINISHED background run cannot be reported as still going " (line 6), the row opening "**FEATURE 295's FIXES TO FOUR GUARDS AND THE RUNNER** (2026-" (line 10). Cited by `scripts/hooks/finished-run-hooks.sh`.

## 2026-12-07: what the root CLAUDE.md's guard table said (481 T16)

Moved by feature 481 T16 (spec FR-010; plan D19) verbatim, read at 5657917e50: the row(s) of the root `CLAUDE.md`'s guard table covering this decision, as the root held them until they were moved VERBATIM to `docs/guards.md` on 2026-10-17 (feature 383 amendment 6, plan D44), from line 3 of `docs/guidance/process/guards/12-old-claude-md.md`. How each came here (part-line: why): 12-3: cited by finished-run-hooks.sh, all three: the row states all three.

| guard | what it does | escape |
|---|---|---|
| `finished_run_hooks.rs` | a finished run is reported; a live `make` is not abandoned; a waiter on a dead producer is reported - each only for the session's own working tree | - |
