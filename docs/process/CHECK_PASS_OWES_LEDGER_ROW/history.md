# CHECK_PASS_OWES_LEDGER_ROW: history

Append-only: one dated entry a change.

## 2026-12-07

Made by feature 481 T10 (spec FR-001 to FR-003; plan D13, D14), label `RULED`. Moved verbatim from `docs/guidance/process/guards/05-guard-table.md` at cdf0f71b88, its relative links rewritten for this directory: the row opening "EVERY CHECK'S PASS OWES ITS LEDGER ROW (feature 371; the G" (line 5). Cited by `rust/guard/shared/src/checks/passes.rs`.

## 2026-12-07: what the root CLAUDE.md's guard table said (481 T16)

Moved by feature 481 T16 (spec FR-010; plan D19) verbatim, read at 5657917e50: the row(s) of the root `CLAUDE.md`'s guard table covering this decision, as the root held them until they were moved VERBATIM to `docs/guards.md` on 2026-10-17 (feature 383 amendment 6, plan D44), from line 37 of `docs/guidance/process/guards/10-old-claude-md.md`. How each came here (part-line: why): 10-37: sorted: ledger_hooks.rs cites no ident; its decision.md names ledger_hooks.

| guard | what it does | escape |
|---|---|---|
| `ledger_hooks.rs` | a commit staging the review ledger with a measured row short of its check, class or cost; every check's pass logged with its cost cells, the commit told which have no row, the push refusing until each has one (feature 371, `make ledger-owed`) | `LEDGER_LINT_OK`, `LEDGER_ROWS_OK` |

## 2026-12-07: the knob table's row(s) moved here (481 T15)

Moved by feature 481 T15 (spec FR-011, FR-005; plan D13, D16, D18) verbatim from `docs/guidance/process/guards/13-knob-table.md` at 5657917e50 into `decision.md`'s `## Its knobs`, the label kept: the knob row `CHUNK` (shared `checks/scan.rs`, line 20). Cited now by `rust/guard/shared/src/checks/scan.rs` `CHUNK`, in each knob constant's doc comment (`PROCESS:`). `values` entries added to `ident.json`: `CHUNK` 64 (at `rust/guard/shared/src/checks/scan.rs:CHUNK#1`). No knob's value moved.
