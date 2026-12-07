# NO_POLLING: history

Append-only: one dated entry a change.

## 2026-12-07

Made by feature 481 T06 (plan D12 to D14): the guard table's row(s) "no polling. no-poll refuses a busy-wait and" (line 57) moved verbatim from `docs/guards/01-guard-table.md`, read at 9794f093a7, into `decision.md`, their relative links rewritten for this directory; label `CONVENTION`; cited by `rust/guard/src/guards/no_poll_hooks.rs`.

Extended by feature 481 T08 (spec FR-001 to FR-003; plan D13, D14) beside the entry above, its label kept. Moved verbatim from `docs/guards/03-guard-table.md` at cb60627bad, its relative links rewritten for this directory: the row opening "**FEATURE 295's FIXES TO FOUR GUARDS AND THE RUNNER** (2026-" (line 10), and a paragraph of its decision. Its part of the row is carried by `rust/guard/src/guards/no_poll_hooks.rs` through `shared::wait`, which cites it already.
