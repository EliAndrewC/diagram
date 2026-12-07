# WHO_MAY_WRITE_WHERE: history

Append-only: one dated entry a change.

## 2026-12-07

Made by feature 481 T06 (plan D12 to D14): the guard table's row(s) "everything runs through make" (line 48) moved verbatim from `docs/guards/01-guard-table.md`, read at 9794f093a7, into `decision.md`, their relative links rewritten for this directory; label `RULED`; cited by `rust/guard/src/guards/make_only_hooks.rs`. Made for 481 T20 (finding f354): the GM's approved grouping brings the make-only, coordinator-edit and builder-tree rows to this one ident, each keeping its narrower one; T09 and T10 add the other two rows.

Extended by feature 481 T09 (spec FR-001 to FR-003; plan D13, D14) beside the entry above, its label kept. Moved verbatim from `docs/guards/04-guard-table.md` at 36af3c77ed, its relative links rewritten for this directory: the builder-tree row, opening "a builder's worktree comes from the pool and nothing else (f" (line 4), which also stands in `BUILDER_TREES_FROM_POOL` and `LANE_STOPPED_BY_COMMAND`. Cited by `rust/guard/src/guards/builder_pool_hooks.rs`.

Extended by feature 481 T10 (spec FR-001 to FR-003; plan D13, D14) beside the entry above, its label kept. Moved verbatim from `docs/guards/05-guard-table.md` at cdf0f71b88, its relative links rewritten for this directory: the row opening "THE THIN COORDINATOR, HELD BY A GUARD (feature 461 T129; t" (line 14). Cited by `rust/guard/src/guards/coordinator_hooks.rs`, added to its enforcement list.
