# POOL_TREES_KEPT_BUSY: history

Append-only: one dated entry a change.

## 2026-12-07

Made by feature 481 T09 (spec FR-001 to FR-003; plan D13, D14), label `RULED`. Moved verbatim from `docs/process/guards/04-guard-table.md` at 36af3c77ed, its relative links rewritten for this directory: the row opening "a free pool tree is not left idle, and the builders' queue i" (line 6). Cited by `rust/guard/src/guards/pool_idle_hooks.rs`.

## 2026-12-07: what the root CLAUDE.md's guard table said (481 T16)

Moved by feature 481 T16 (spec FR-010; plan D19) verbatim, read at 5657917e50: the row(s) of the root `CLAUDE.md`'s guard table covering this decision, as the root held them until they were moved VERBATIM to `docs/guards.md` on 2026-10-17 (feature 383 amendment 6, plan D44), from line 31 of `docs/process/guards/10-old-claude-md.md`. How each came here (part-line: why): 10-31: sorted: pool_idle_hooks.rs cites four; the row covers these three, not LANE_HOLD_RELEASED.

| guard | what it does | escape |
|---|---|---|
| `pool_idle_hooks.rs` | the coordinating session's `Stop` while a pool tree of its clone stands free, fewer than the builder count (`make builders-set`, `L7R_BUILDERS` over it, 461 T161) trees are held and the queue holds a READY entry overlapping no task in flight, or an open performance task of an active feature has no queue line (named FIRST with its `make queue-add` command; a line with `waits=` quiets it, 451 T313's round 3) | a line of the final message that starts `POOL_IDLE_OK: <reason>` |

## 2026-12-12

Changed by feature 477 T385: the owed list needs a wake source - a sentence added to the decision and a row to its guards (the coordinator idle from 2026-12-11 ~12:50Z, about 15 hours by the coordinating session's reckoning; the GM's report in `specs/477-lane-builder-followups/request.md`). Cited by `rust/guard/src/guards/pool_idle_hooks.rs` (`unwoken`).

## 2026-12-12: the owed list's wake source moved out (477 T399)

Moved by feature 477 T399 (the GM, RN-188, in `specs/477-lane-builder-followups/request.md`): 477 T385's sentence and its guards row, the owed list needs a wake source, now `COORDINATOR_KEPT_AWAKE.unwoken_stop` (`docs/process/COORDINATOR_KEPT_AWAKE/`), with the lane's wake, the conditional waiter and the watchdog. `pool_idle_hooks.rs`'s `unwoken` cites that ident.
