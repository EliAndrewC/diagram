# l7r_guard as three families and a leaf: compile memory and rebuilds, before and after (494 T41)

Measured 2026-12-19 17:23Z to 17:52Z on a copy of T41's finished tree over staging's `c3cfdc79ea`, toolchain 1.87.0, the tree's own profile.
"Before" is 494 T16's record (`../../2026-12-18/494-t16-shared-guard-split/results.md`), the same passes a day earlier. GB is GiB.

## The harnesses, built clean

| crate | lines | library, two samples | test harness, two samples |
|---|---|---|---|
| l7r_guard, before | 84k | 0.62, 0.61 GB | 1.05, 1.09 GB |
| l7r_guard_run_state | 41.1k | 0.43, 0.43 GB | 0.66, 0.65 GB |
| l7r_guard_session | 25.9k | 0.33, 0.32 GB | 0.51, 0.52 GB |
| l7r_guard_tree_rules | 10.9k | 0.24, 0.24 GB | 0.32, 0.32 GB |
| l7r_guard, the leaf | 6.4k | 0.25, 0.25 GB | 0.30, 0.30 GB |

T16 projected 0.70 GB for the largest.

## After one body edit, two samples, `-j 1`

| | before, any guard | after, `make_only_hooks.rs` (run_state) | after, `pool_idle_hooks.rs` (session) |
|---|---|---|---|
| the edited crate's library | 0.47, 0.49 GB | 0.36, 0.35 GB | 0.24, 0.24 GB |
| the edited crate's test harness | 0.87, 0.85 GB | 0.54, 0.50 GB | 0.39, 0.38 GB |
| the guard's test build | 112, 115 s | 113, 71 s | 26, 25 s |

## What a commit compiles

`replay.py`, its output `replay.txt`: 300 commits since 2026-12-04 touched a library file. Each compiled the whole crate, 84.2k lines. Over
the families it compiles 42.4k on average (50%), in 2.33 crates. 220 of the 300 touch `session`, 83 `run_state`, 52 `tree_rules`.

## What it shows

1. No harness of the four passes 0.66 GB, about 40% under the one crate.
2. An edit of `session`, the family most commits touch, leaves `run_state` and `tree_rules` as they are.
3. An edit of `run_state` recompiles `session` and the leaf too, so its gain is in memory. Its wall time shows no settled gain.

## Limits

- The wall times were taken beside other builders, at load 18 to 66 here and 24 to 48 before. The peaks do not depend on load.
- `warm` ran at `-j 3` and is not compared. A call's time limit cut both clean passes after the libraries; `rest1` and `rest2` finished them
  with nothing wiped, so each rustc still ran clean, but no wall of a whole clean pass was taken.
- The replay counts every line of a crate, its tests included, and reads the sizes as they stand now. Only library files make a commit count.

## To rerun

Copy the tree's files to `<W>/src`, with `run.sh`, `wrap.sh` and `drive.sh` in `<W>`. Run `drive.sh <W>` again until it prints `ALL-DONE`. The
replay: `replay.py <repo root> 2026-12-04 c3cfdc79ea`.
