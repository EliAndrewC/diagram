# DISK_SWEPT_BY_AGE: history

Append-only: one dated entry a change.

## 2026-12-07

Made by feature 481 T15 (spec FR-011, FR-005; plan D16, D18), label `GUESS`. Moved verbatim from `docs/process/guards/13-knob-table.md` at 5657917e50, under `## Its knobs`: the knob row(s) "`IDLE_HOURS`, `L7R_CACHE_IDLE_HOURS` (guard `guards/scratch_sweep_hooks/disk.rs`)" (line 32), "`STALE_HOURS`, `L7R_CACHE_STALE_HOURS` (same file)" (line 33), "`FREE_PCT`, `L7R_DISK_FREE_PCT` (same file)" (line 34), "`SNAPSHOT_DAYS`, `SCRATCH_SWEEP_SNAPSHOT_DAYS` (same file)" (line 35). Cited by `rust/guard/src/guards/scratch_sweep_hooks/disk.rs`, in each knob constant's doc comment, each constant's value a `values` entry.

## 2026-12-07: what the root CLAUDE.md's guard table said (481 T16, copied on by 481 T25)

Moved by feature 481 T16 (spec FR-010; plan D19) verbatim, read at 5657917e50, and copied on here by 481 T25 once 481 T15 wrote this ident: the row(s) of the root `CLAUDE.md`'s guard table covering this decision, as the root held them until they were moved VERBATIM to `docs/guards.md` on 2026-10-17 (feature 383 amendment 6, plan D44), from line 6 of `docs/process/guards/12-old-claude-md.md`. How each came here (part-line: why): 12-6: sorted by T16 to the archive (`specs/481-guard-process-idents/archive/old-claude-md-guards.md`), T15's knob ident not yet written; moved on from there by T25: scratch_sweep_hooks.rs cites no ident, its `disk.rs` this one, and the row is the disk sweep.

| guard | what it does | escape |
|---|---|---|
| `scratch_sweep_hooks.rs` (449 T103, FR-013) | a prompt starts one detached sweep a day (a stamp and a lock in `~/.claude/scratch-sweep/`) of `/tmp/claude-<uid>`: a `<slug>/<session>/` whose transcript is idle 3 days (no transcript: nothing inside changed in 3 days), and a loose top-level entry with nothing inside changed in 3 days; never the prompting session's, never one a live process has as its cwd, binary or an open file, never through a symlink; and (T102) in `~/.cache/l7r-cargo-target` a build directory of no clone and not the mirror's with nothing built in 3 days, and in every other each crate's build variants in `deps`, `incremental`, `.fingerprint` and `build` beyond its newest four once idle 3 days; each removal and the total on the guard log (38 GB had built up, the cargo cache 54 GB). Since 451 T246 (`sweep/leftovers.rs`): a finished session's `scratchpad/` entries idle 3 days though its transcript moved, each clone's and the mirror's review snapshots idle `SCRATCH_SWEEP_SNAPSHOT_DAYS` (7) unless the review tree took them (`tree.json`, kept), and the generation caches' dead stores (every `.gencache/<store>` but `rust`) idle 3 days; the low-disk trigger runs these age shares too, a build running or not; `make land` takes its tasks' `.git/t<N>*/` and `.git/l7r-handoffs/T<N>-*/` directories, never a note or a log; `make disk-audit` sizes each, and this project's transcripts alone. `make scratch-sweep [DRY=1]` | - |

## 2026-12-19: the dead builds, and no unit by age (494 T97)

On the GM's go-ahead (`specs/494-lane-builder-followups-5/request.md`, "the build cache drops what nothing can use any more"): a unit whose package or workspace dependency left its own tree's Cargo.lock goes with its incremental directory, beside builds elsewhere, from a prompt after the file moved, at the disk floor and before the other cache shares (105.8 GB dead on 2026-12-19, `docs/records/measurements/2026-12-19/dead-builds/results.md`). `STALE_HOURS` now judges incremental directories alone, by their last write: the disk is mounted `noatime`, so a unit unread and a unit only unwritten could not be told apart. Rejected: a record of the units our builds used, since the tool, guard, lint and coverage builds keep none.

## 2026-12-19: the variants rule takes no unit by age (497 T29)

494 T97 left one rule that took build units by age: a crate kind's units past its newest 16 (4 in a coverage directory) went once unwritten 12 h, or at any age past the budget. On a `noatime` disk that could take a library in use. Within the budget, and with the disk not short of `FREE_PCT`, the rule now takes nothing; a Cargo.lock's dead units and the 48 h prune of incremental directories are all that goes. Past either it takes whole units and incremental directories past the same counts, oldest written first, and only for what the dead builds, the prune and the idle profiles leave short. Each is on the guard log with its reason. Rejected: keeping the 12 h age for incremental directories, since `STALE_HOURS` already judges those.
