# 477 T694: 477 T689's critical -j 8, measured - the before half, and the after window as far as it ran

Measured 2026-12-17 04:53Z-05:10Z by 477 T694's builder in pool tree b1. 477 T689 (`5431865400`, the critical slot's -j and the
develop tool refresh's -j moved from 3 to 8) reached staging at 04:39Z and develop at 04:47Z (the tool refresh of `5431865400`,
`~/.cache/l7r-tools/build.log`). This builder ran about 15 minutes after that, so the after half holds one light snapshot and no
substantial tool refresh. **The verdict on the knob is not settled here**: 477 T699 takes the after half once the window has
run (8 or more code-changing snapshots, 3 or more refreshes over 30 s).

## Method

- Correctness-tier snapshots: `<git common dir>/l7r-lane/lane.jsonl`'s `snapshot` and `run` rows (tier `check`), from
  2026-12-16T12:00Z. A snapshot is AFTER where T689's commit is an ancestor of its snapshot commit (the check tree builds its
  own `l7r-gate` from the snapshot, so its builds read the new `JOBS_DEFAULT`).
- Compile seconds: the union of the check tree's (`/diagram/.worktrees/check`, make `check-tier`) `build` and `tool-build` Phase
  intervals that start inside the snapshot's window, from `<git common dir>/l7r-events/*.jsonl`. A code-changing snapshot is
  one whose Phase lines compiled at least one crate. `table.sh` writes `snapshots.tsv` (every snapshot);
  `code-changing.tsv` is its rows from check-2950 on with a crate compiled: id, wall min, compile min, compile share,
  crates compiled, side.
- Critical-slot builds: `~/.cache/l7r-build-slots/holds.jsonl`'s `slot":"critical"` holds, each matched to its check-tier
  `build` Phase line (same crates, start within 2 s), with the peak `shared.used` of
  `<git common dir>/l7r-events/samples/mem-samples.jsonl` over the build (±10 s).
- Tool refreshes: the Phase lines named `l7r-tools`, step `tool-build` (their t0 is taken after the build slot, so a slot
  wait is outside it).

## Before (the -j 3 baseline)

| figure | value |
|---|---|
| code-changing snapshots, check-2951..2985 | 19 |
| their wall time | 273.3 min, 1.3-52.1 a snapshot |
| their compile time | 192.3 min, 70% of wall; median 8.4 min a snapshot |
| the largest | check-2974 52.1 min (41.6 compiling, 46 crates); check-2981 31.5 (23.1, 19); check-2962 24.8 (19.1, 45) |
| critical-slot builds that compiled (03:38Z-04:36Z, T676's slot at -j 3) | lane 132 s and 138 s; rustc 63 s; task 84 s and 64 s; reviews 31 s; cohort 26 s; lane (3 units) 25 s |
| shared-slice peak during a critical-slot build | 6.73 GiB, at most 9 rustc |
| develop tool refreshes, 2026-12-16T12:00Z to T689 | 120 refreshes, 32.7 min; 10 over 30 s: 35-394 s, 28.1 min (the largest 03:30:44Z, 394 s) |
| shared-slice peak, 2026-12-16T12:00Z to 04:39:49Z | 9.73 GiB max, p99 8.85 GiB over 5,678 samples, up to 31 rustc; oom_kill counter unchanged at 1 since 2026-12-16T06:44Z |

The task line's own reading (76% compile over check-2950..2981) differs from 70% here: it read the attempt logs; this record
reads Phase lines and counts check-2982..2985 too.

## After, so far (04:39:49Z-04:53Z)

| figure | value |
|---|---|
| code-changing snapshots | 1: check-2990, 7.5 min wall, 3.2 compile (42%), 2 crates |
| critical-slot builds that compiled | land 24 s, rustc 8 s (one unit each; no like-for-like crate with the before list) |
| develop tool refreshes | 5, all under 10 s (no Rust change worth a rebuild; the refresh of `0779712dbf` waited about 66 s on a counted wide slot first, held by two pre-warms) |
| shared-slice peak | 7.85 GiB max, p99 7.75 GiB over 89 samples, at most 8 rustc; no memguard kill, oom_kill unchanged |

## What it settles

- The baseline the after half compares against: 70% of a code-changing promotion's wall time is compiling, 192.3 min over 19
  snapshots, and the refresh spent 28.1 min on its 10 real rebuilds.
- Nothing yet about -j 8: one light snapshot and no real refresh. No memory figure here tests T621's 7.8 / 9.0 GiB fit at 17
  or 22 rustc; the window's own peak, 7.85 GiB at 8 rustc, is under both.
- Not measured: the lane runner's minutes on the tools lock - no Phase line or log records the wait as such; the refresh's
  build time above bounds it (the lane waits at most the refresh's slot wait plus its build). 477 T699 is to read it from the
  lane's own Phase lines or to say none is recorded.
