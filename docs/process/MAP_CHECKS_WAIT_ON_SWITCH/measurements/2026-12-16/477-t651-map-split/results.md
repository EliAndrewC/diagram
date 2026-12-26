# 477 T651: which code and checks are map-only, and the map / process split

Measured 2026-12-16 in pool tree b1 at `staging` 159f52d4cb, by reading the tree and its history; nothing was compiled or run.
Asked by the GM, 2026-12-16 (`specs/489-lane-builder-followups-2/request.md`): "the map code switched off while the process work
runs" and "map code kept apart from the process tooling". The switch itself is filed as 477 T697.

## Method (the commands)

- Crate graph: `cargo metadata --no-deps --format-version 1 --offline` in `rust/`, each package's `path` dependencies read with
  `jq` (normal and dev).
- Lines: each crate's `src/**/*.rs`, split by path into test files (`tests/`, `tests.rs`) and the rest, `wc -l`. Inline
  `#[cfg(test)]` blocks count as source, so the source column is an upper bound.
- Who runs a map binary: `git grep -l -w <name> -- Makefile scripts rust` outside the binary's own crate, for `l7r-mode-a`,
  `hamlet`, `l7r-browser`, `l7r-embed` and their package names, each hit read.
- Key moves: `git log --no-merges --since=2026-12-02 --until=2026-12-16 --name-only develop`, each commit sorted by whether it
  touched `rust/mode_a/` or `rust/phases/`, or only the crates `rust/mode_a` builds on.
- Costs: read from earlier records (cited at each figure), not measured again: a measurement tree compiles nothing.

## 1. The crates

`cargo metadata` lists 35 packages. No gate or guard crate depends on `rust/mode_a`, `rust/phases`, `rust/browser` or
`rust/embed`, by `path` or as dev-dependency (graph read 2026-12-16). `rust/mode_a` builds on the gate crates `core`, `pool`,
`registry`, `research` and on `l7r_shared`. `rust/phases` builds on nothing in the workspace.

| crate | binary | lines (source / tests) | side | why |
|---|---|---|---|---|
| `rust/phases` | `hamlet` | 15,860 / 4,395 | MAP-ONLY | the hamlet driver; run only by the map targets and the work-budget counts |
| `rust/mode_a` | `l7r-mode-a` | 35,212 / 6,513 | MAP-ONLY | the Mode A engine; run by map targets, but also by three process paths (section 3) |
| `rust/browser` | `l7r-browser` | 2,338 / 1,225 | SHARED | the archive's fetch (`archive/src/fetch.rs`, `client.rs`, `backfill.rs`) and `uncited/src/fetch.rs`: research-record tooling; also the depiction bundle's crop and `page-lit` (map) |
| `rust/embed` | `l7r-embed` | 776 / 402 | PROCESS | the research search (`semantic/src/embed.rs`, `make record search`) alone |
| `rust/gate/crates/pool` | `l7r-pool` | 3,398 / 1,992 | SHARED | the pool walk and generation cache: map code, but `reviews`, `trials`, `measure`, `arbiter` and `bundle` call `pool::walk`, `reviews` and `measure` its `cache::engine` |
| `rust/gate/crates/registry` | - | 3,156 / 1,215 | SHARED | the map's vocabulary (kinds, modals), read by `checks`, `owed`, `bundle` and `mode_a` |
| `rust/gate/crates/research` | - | 13,322 / 5,077 | SHARED | the research record's core, read by the record tooling and by `mode_a` |
| `rust/gate/crates/core`, `rust/guard/shared` | - | 5,998 / 2,220; 58,224 / 44,728 | SHARED | helpers every crate reads |
| the other 24 gate crates, `rust/gate`, `rust/guard` | `l7r-gate`, `l7r-guard`, `l7r-rust` | 290,331 / 286,885 together | PROCESS | the tooling |

So a switch can leave out two crates, `rust/phases` and `rust/mode_a`: 51,072 source lines and 10,908 test lines. That is 12% of
the workspace's 428,615 non-test lines. `rust/browser` and `rust/embed` must stay: `l7r-gate record archive`, `uncited` and
`search` build and run them.

## 2. The checks

| check | where | runs map code | while map work is off |
|---|---|---|---|
| Rust format, lint, dead, test, cover over every package under `rust/` | `rustc.rs` `crates()` ("every package under `rust/`"); `make static`, `rust-test`, the lane's tiers | test, cover and lint of `mode_a` and `phases` (the pool sweep is `mode_a`'s test, `src/pool_sweep.rs`) | skip those two crates |
| `make builder-checks`' "every crate built on a changed one compiled" | Makefile `builder-checks` (477 T281) | compiles `mode_a` whenever `core`, `pool`, `registry`, `research` or `shared` changed | skip `mode_a` |
| a tree's pre-warm | `rustc/src/rustc/prewarm.rs` | builds the `mode_a` family (82.7 s, the longest, 2026-11-26) | skip |
| `make quick`'s last line, `mode-a building-programs --check` | Makefile `_quick`; `derived_quick.rs` | builds a stale `l7r-mode-a` (342 s cold, 0.7 s warm, 2026-12-12) | skip, the switch named |
| the landing's `budget_run` and the push's `make work-budget-review` | `land/src/land/long_runs.rs`; `scripts/sync-with-main.sh` | counting builds of `hamlet` and `l7r-mode-a`, on any "engine delta" | skip, the switch named |
| `make render-sync` after a push | `scripts/sync-with-main.sh` | redraws every live map, the pool index, the record site | skip the maps; the record site is process |
| `make done`'s reference step | Makefile `done` | already skipped: the `port` switch stands at `rust-only` | unchanged |
| the map targets (`maps`, `map`, `hamlet`, `compound`, `pack-audit`, `sheet-render`, `page-lit`, `picture-diff`, `notes-census`, `size-table`, `work-budget`, `budget-change`, `maps-moved`) | Makefile, by hand | yes | not run by any gate; left alone |
| house-style, `gm-attributions`, `partial-citations`, the claims round's reading of engine source | `make quick`, the push | read text only, build nothing | keep: comment-only edits there still pass these |

What counts as engine is one list, `tree/src/delta.rs`'s `ENGINE_DIRS`. It names every `rust/**/*.rs`, so a tooling-only Rust
change is an "engine delta". That is why the landing and the push run the work-budget review on process work. The list and the
stamp's `diagram` area also still name Python: `l7r/` `.py` and `*.py`. The `browser` stamp area names only `.py` patterns plus
`research/*.html`. 0 tracked `.py` stand under `l7r/` or `tests/` (`git ls-files`). The 239 that remain are in
`docs/records` and `docs/process`. The root CLAUDE.md's engine-code list names `l7r/**/*.py`, also stale. T697 drops these.

## 3. Where map and process code depend on each other (the inventory for the later extraction)

Map code depends on process code:
- `rust/mode_a` depends on the gate crates `core`, `pool`, `registry` and `research`, and on `l7r_shared`, by `path`.

Process code depends on map code:
- `pool`, a map crate (the pool walk, the generation cache and its engine sources, `cache/engine.rs`, which names `rust/mode_a/`
  and `rust/phases/`), is a dependency of `reviews`, `trials`, `measure`, `arbiter` and `bundle`, and through them of `l7r-gate`.
- `registry` (the map's kinds and modals) is a dependency of `checks`, `owed`, `bundle`, `record` and `l7r-gate`.

Process code runs the map binaries:
- `make quick` runs `l7r-mode-a building-programs --check`. Under READ UNBUILT, `task_add/quick.rs` `UNREAD` already leaves it
  out of a filing's run.
- The landing and the push run `make work-budget-review` (`measure/work_budget_review.rs`), which builds and counts `hamlet` and
  `l7r-mode-a`.
- `make budget-change` reads `l7r-mode-a caption-counts` (`trials/src/measure/budget_change/sheets.rs`).
- `make render-sync` and `make maps` run both engines through `pool`.
- The depiction bundle (`bundle/src/record/bundle/depiction.rs`) runs `l7r-browser crop` and reads `rust/phases/src` as text.

Process code reads map source as text, building nothing:
- the claims round (`claims/src/claims/scope.rs`), `reviews/owed/redrawn.rs` (`rust/phases/src/driver*`), the depiction
  bundle, and `measure/task_time/program.rs` (classifies an `l7r-mode-a` command line).

Process code shared by both sides: the research record crates (`research`, `archive`, `uncited`, `semantic`, `owed`, `bundle`,
`record`), with `browser` and `embed`, serve the record. The maps cite the record. These crates build and run no map code but for
the depiction crop.

## 4. What the switch saves (the figures)

- `mode_a`'s check key moves with its own files and with every crate it builds on. Over 2026-12-02 to 2026-12-15, 1,415
  non-merge commits on `develop` touched a `.rs` file. 8 touched `rust/mode_a/` and 5 touched `rust/phases/`. 424 moved
  `mode_a`'s key through its dependencies alone: 407 through `rust/guard/shared`, 19 through `core` and 1 through `pool`, with
  some commits touching more than one. So about 30 a day, and 98% of `mode_a`'s key moves were not map work.
- What one such move costs, from earlier records:
  - `mode_a`'s family compile in a lane cover step: 26.2 s median, 90.8 s p90, 6 packages
    (`F472/measurements/2026-12-03/472-t25-cover-family-builds/results.md`).
  - A first cold cover build of `mode_a`: 113 to 285 s, and of `phases`: 10 to 47 s
    (`docs/process/DISK_SWEPT_BY_AGE/measurements/2026-11-27/t520-cache-working-set/results.md`).
  - `make rust-test CRATE=rust/mode_a`: 362 tests, 67 s wall with its build
    (`docs/process/RUST_BUILD_SETTINGS/measurements/2026-11-26/feature-unify/results.md`).
  - Its pre-warm: 82.7 s (`prewarm.rs`).
  - A stale `l7r-mode-a` in `make quick`: 342 s cold (2026-12-12, `derived_quick.rs`).
- The estimate, a GUESS from those figures: about 30 key moves a day, each costing a builder's built-on compile and the lane's
  test, cover and lint of `mode_a` (the 26.2 to 90.8 s compile and the 67 s test, 93 to 158 s together). At 31 moves a day ((424 + 8) / 14) that is 48 to 82
  machine-minutes a day, about 60 taken as the middle. The cold builds (pre-warm, quick's stale binary, the first cover build) come on top. The task line's
  200 min/day was a GUESS before this measurement. This record prices 60 min/day as the floor it can show.
- Not priced: the work-budget review's share. It keeps its counts by what each count reads, so a tooling-only delta mostly reuses
  them. Its cost on a tooling delta is the counting builds when stale, which no record here times.
