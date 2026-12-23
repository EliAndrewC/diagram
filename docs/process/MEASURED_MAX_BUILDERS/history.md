# MEASURED_MAX_BUILDERS: history

Append-only: one dated entry a change.

## 2026-12-07

Made by feature 481 T09 (spec FR-001 to FR-003; plan D13, D14), label `CONVENTION`. Moved verbatim from `docs/process/guards/04-guard-table.md` at 36af3c77ed, its relative links rewritten for this directory: the row opening "a free pool tree is not left idle, and the builders' queue i" (line 6). Cited by `rust/guard/src/guards/pool_idle_hooks.rs`.

## 2026-12-07: what the root CLAUDE.md's guard table said (481 T16)

Moved by feature 481 T16 (spec FR-010; plan D19) verbatim, read at 5657917e50: the row(s) of the root `CLAUDE.md`'s guard table covering this decision, as the root held them until they were moved VERBATIM to `docs/guards.md` on 2026-10-17 (feature 383 amendment 6, plan D44), from line 31 of `docs/process/guards/10-old-claude-md.md`. How each came here (part-line: why): 10-31: sorted: pool_idle_hooks.rs cites four; the row covers these three, not LANE_HOLD_RELEASED.

| guard | what it does | escape |
|---|---|---|
| `pool_idle_hooks.rs` | the coordinating session's `Stop` while a pool tree of its clone stands free, fewer than the builder count (`make builders-set`, `L7R_BUILDERS` over it, 461 T161) trees are held and the queue holds a READY entry overlapping no task in flight, or an open performance task of an active feature has no queue line (named FIRST with its `make queue-add` command; a line with `waits=` quiets it, 451 T313's round 3) | a line of the final message that starts `POOL_IDLE_OK: <reason>` |

## 2026-12-07: the knob table's row(s) moved here (481 T15)

Moved by feature 481 T15 (spec FR-011, FR-005; plan D13, D16, D18) verbatim from `docs/process/guards/13-knob-table.md` at 5657917e50 into `decision.md`'s `## Its knobs`, the label kept: the knob rows `BUILDERS`, `L7R_BUILDERS` (line 28) and `CAP`, `L7R_BUILDER_POOL` (line 29). Cited now by `rust/guard/shared/src/builder_queue.rs` `BUILDERS` and `rust/guard/shared/src/builder_pool.rs` `CAP`, in each knob constant's doc comment (`PROCESS:`). `values` entries added to `ident.json`: `BUILDERS` 4 (at `rust/guard/shared/src/builder_queue.rs:BUILDERS`), `CAP` 4 (at `rust/guard/shared/src/builder_pool.rs:CAP`). No knob's value moved.

## 2026-12-07: the builder count is 4, not the moved row's 3 (481 T26)

Corrected by feature 481 T26. The guard row moved verbatim by 481 T09 says the Stop holds while "fewer than `L7R_BUILDERS` trees (3, a GUESS knob) are held"; it is kept as moved, since it states what `docs/process/guards/04-guard-table.md` said then. The count has been 4 since commit a3d89dce7a (2026-11-27, feature 461: `rust/guard/shared/src/builder_queue.rs` `BUILDERS` raised from 3 to an interim 4, a GUESS read from resources only - memory peak 59% of 10 GiB at four against 31% at three - until 461 T35 measures 3, 4 and 5 through the lane), and the table's row was not updated with it. The current value is the knob row under Its knobs and `ident.json`'s `BUILDERS` entry (481 T15): 4. The decision's own statement, written by 481 T09 from the stale row, now says 4.

Changed by feature 511 T23 (2026-12-23): the counts are the record's alone. `L7R_BUILDERS`, `L7R_BUILDER_POOL` and
`L7R_BUILDERS_LIGHT` are read nowhere; the light builders' count is the setting `builders-light` (default 2, recorded at 9, the figure
the session's launcher ran them at since 2026-12-22). WHY: one shell's exported counts stood over the recorded ones for every program it
started, so the count kept was not the count set.
