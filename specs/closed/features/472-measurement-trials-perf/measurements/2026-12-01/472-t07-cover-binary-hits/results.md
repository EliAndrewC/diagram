# 472 T07: 462 T574's cover-binary key, its hit rate over real batches

Measured 2026-12-01 by the 472 T07 builder in diagram-backlog-b1 (no source changed). The key: `rust/gate/crates/rustc/src/rustc/kept.rs`
`Covered` / `run_key(.., "cover-binary", [exe])` - the instrumented test binary's sha256, the compiler, and every key input
`inputs(.., Reads::Tests, ..)` keeps (non-.rs files of the crate's own and path-depended crate directories, the WORKSPACE files, and
anything under its manifest's declared `reads`). Kept per worktree at `<worktree git dir>/rust-checks/cover-binary-<crate>`, eight
keys a crate. A stand prints `rust-checks: cover of <crate> stands - its instrumented test binary already passed coverage clean`
(`cover.rs` `covered_each`).

## The sample: tonight's batches

- **check-554 to check-562** (25 `make check-tier` runs, files `check-55[4-9]*.log`, `check-56[0-2]*.log` under
  `<git common dir>/l7r-lane/attempts/`): no cover step at all - their step headers are only `check-tier rust-changed`,
  `lint-changed`, `hooks-changed` and `rust-test CRATE=` (`grep -h '^== '`, counted 25 / 25 / 24 / 2). The check tier gives T574 no
  occasion; the sample is the lane's.
- **lane-72 to lane-74**: one cover run each, all in the land tree (`diagram-backlog-land`, cargo target
  `~/.cache/l7r-cargo-target/diagram-backlog-land`), the beside runs `lane-7{2,3,4}.beside-1.log`, heads 8909782149, fd0593aa57,
  dcb9025ec9 (`lane.jsonl` `beside` events). The land tree's cover run before lane-72 is lane-71's `lane-71.beside-2.log`, head
  91071c6410.

| run | stood | crates run | candidates (clean before, no key input moved) | candidates' tests+report, summed | tests+reports wall | cover step |
|---|---|---|---|---|---|---|
| lane-72 | 0 | 34 | 14 | 65.5 s of 314.5 s | 72.0 s | 944.1 s |
| lane-73 | 0 | 34 | 18 | 114.4 s of 299.6 s | 69.6 s | 731.9 s |
| lane-74 | 0 | 34 | 19 | 97.3 s of 296.7 s | 65.9 s | 584.5 s |
| **total** | **0 of 102** | 102 | **51** | 277.2 s | 207.5 s | 2,260.5 s |

**Hit rate tonight: 0 of 102 crate runs, 0 of the 51 that could have stood.**

Over every lane cover run since T574 landed (936ba9351f, 2026-11-29 04:23 -0500), lane-15-1 to lane-74.beside-1, 56 runs: 26 stands
of 1,541 crate runs (1.7%), all 26 in ONE run, `lane-20-2.log` - a fix-up re-attempt of the same batch (fix-up 223e5eb10a), not a
new batch. Every cover run in the attempts directory with its stand count: `472-t07-all-lane-cover-runs.txt`.

## Why nothing stands across batches

`472-t07-key-inputs.py <repo> <A> <B>` classes each crate by what the diff A..B moved in its key (`472-t07-lane-7{2,3,4}-inputs.tsv`):
`input-moved` (a key input changed: the key moves whatever the binary does), `rs-moved` (only .rs of its own or depended crates: the
binary MAY change), `neither`.

| pair | input-moved | rs-moved | neither | l7r_shared .rs files changed | .rs changed under rust/ |
|---|---|---|---|---|---|
| 91071c6410..8909782149 (lane-72) | 20 | 14 | 1 (phases) | 46 | 329 |
| 8909782149..fd0593aa57 (lane-73) | 11 | 23 | 1 (phases) | 4 | 34 |
| fd0593aa57..dcb9025ec9 (lane-74) | 11 | 23 | 1 (phases) | 60 | 273 |

- Every crate but `rust/phases` path-depends on `rust/guard/shared` (`l7r_shared`) - `rust/browser`'s rs-moved count equals the shared
  count in each pair (46, 4, 60) - and every batch changed shared's .rs. So every candidate's instrumented binary links changed code.
- The 51 candidates had no key input moved and were clean in the previous run (`472-t07-candidates.sh`, `472-t07-candidates.txt`;
  the failed lists from each previous log's `cover FAILED on` lines), yet none stood: their key moved by the binary hash (or the
  compiler line). INFERRED, not hashed: the binaries of those runs were overwritten in place by the next build, so no before and
  after sha256 exists for these runs. It matches T574's own edit B (every binary rewritten, `let _ = x` to `drop(x)`): even lane-73's
  four shared files (tree.rs, tree/python.rs, tree/tests.rs and one more) rewrote all 18 candidates.
- `rust/phases` is `neither` in each pair; its earlier source key stands (`cover unchanged on rust/phases - its last green result
  stands`) before the binary key is asked.

## What a hit is worth (the lever, priced)

- Ceiling, tonight: the 51 candidates' tests and reports summed 277.2 s of CPU over three runs (65.5-114.4 s a run). Wall saved is
  far less: the step runs 5 at a time and its wall is set by the longest crates - land, lane, shared (lane-20-2: 51.1, 43.9 and
  41.3 s) - which a batch always changes and which never stand. The one real hit measured it: lane-20-2's 26 stands took the
  tests-and-reports wall from 66.0 s (lane-20-1, 34 crates) to 56.8 s (8 crates), **9.2 s**.
- The cover step is the builds: summed builds 861.7, 652.4 and 507.5 s of the 944.1, 731.9 and 584.5 s steps (five family builds
  one after another; slot-wait lines 9, 12, 0), tests and reports 7.6% to 11.3% (`472-t07-step-split.txt`).
- So the cross-batch lever (a key that survives an l7r_shared edit) is worth at most about 10 s wall a lane run, about 1% of the
  step, and any such key would be unsound: a shared change can change which of a crate's lines its tests reach. Not worth building;
  T574 stays as it is for its fix-up re-attempts. The step's cost is its builds (filed).

## Commands

    cd <repo>/.git/l7r-lane/attempts
    grep -c 'stands - its instrumented' lane-7[2-4].beside-1.log check-55[4-9]*.log check-56[0-2]*.log
    grep -h '^\S*== ' check-55[4-9]*.log check-56[0-2]*.log | sed 's/\x1b\[[0-9;]*m//g' | sort | uniq -c
    python3 -I 472-t07-key-inputs.py /diagram/.clones/diagram-backlog-b1 91071c6410 8909782149   # and the other two pairs
    sh 472-t07-candidates.sh <git common dir>/l7r-lane/attempts
