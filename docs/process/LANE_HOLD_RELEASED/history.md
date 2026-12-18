# LANE_HOLD_RELEASED: history

Append-only: one dated entry a change.

## 2026-12-07

Made by feature 481 T09 (spec FR-001 to FR-003; plan D13, D14), label `CONVENTION`. Moved verbatim from `docs/process/guards/04-guard-table.md` at 36af3c77ed, its relative links rewritten for this directory: the row opening "a free pool tree is not left idle, and the builders' queue i" (line 6). Cited by `rust/guard/src/guards/pool_idle_hooks.rs` and `rust/guard/src/guards/clone_sync_hooks.rs`.

## 2026-12-07: what the root CLAUDE.md's guard table said (481 T16)

Moved by feature 481 T16 (spec FR-010; plan D19) verbatim, read at 5657917e50: the row(s) of the root `CLAUDE.md`'s guard table covering this decision, as the root held them until they were moved VERBATIM to `docs/guards.md` on 2026-10-17 (feature 383 amendment 6, plan D44), from line 24 of `docs/process/guards/10-old-claude-md.md`. How each came here (part-line: why): 10-24: cited (one ident: D19 lets the citation decide).

| guard | what it does | escape |
|---|---|---|
| `clone_sync_hooks.rs` | forbidden names, name-routing, a live claim (but the session's own dispatcher's: `L7R_DISPATCHER`, the parent a `--fork-session` job resumed, or the session whose record's `parkedJobId` is a `claude bg-spare` job's `jobId`, 451 T62), a stale clean HEAD (synced in), a stray mirror commit | - |

## 2026-12-17: the stale hold reminded once (477 T750)

Amended by feature 477 T750, its plan review's ruling (round 1, 2026-12-17): under a recorded hold the stale-hold rule gives way to a reminder said once. Before it, a stale hold with hand-ins waiting held every Stop until `LANE_HOLD_OK: <reason>` was written, 118 escapes from 2026-11-27 to 2026-12-12 (`make guard-log`'s counts, `docs/process/COORDINATOR_KEPT_AWAKE/measurements/results/2026-12-12T14-52-43Z/counts.tsv`). Under a deliberate stop that escape asks again each turn for a hold doing its job (the GM 2026-12-17: the Stop hook cannot tell "something that has been deliberately stopped for a reason and is currently stopped correctly" from "something that is not functioning"). Now the Stop is held once a hold with the hold's line and `make lane-release`, the `LANE_HOLD_OK` escape retired; a pool pause still silences the stale bound (468 T140), the reminder's own two-hour bound standing.
