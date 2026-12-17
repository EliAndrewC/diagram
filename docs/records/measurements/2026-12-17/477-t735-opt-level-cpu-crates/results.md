# Did 477 T691's workspace opt-level 0 slow the guard, l7r_shared and checks test runs? (477 T735, measured 2026-12-17)

477 T691 (`0b24e114c0`, 05:44Z) moved `rust/Cargo.toml`'s `[profile.dev]` to opt-level 0, keeping every dependency and the map
crates at 2. Its repair r595 (`355b8954d4`, 07:55Z) put `l7r_guard` back at 2. 477 T661 had priced opt-level 0 only on the lane,
land and task suites. By ~13:40Z the correctness tier's test seconds for `rust/guard/shared`, `rust/guard` and
`rust/gate/crates/checks` read 3-4x higher. This record checks those tier figures first, then measures the three crates at
opt-level 0, 1 and 2, at HEAD's profile, and at the lever (HEAD's profile with `l7r_shared` kept at 2). No source was changed.

## 1. The tier figures, checked first

- **Source.** Every `test` Phase line of the check tree (`make check-tier`, clone `/diagram/.worktrees/check`) in
  `<git common dir>/l7r-events/*.jsonl`, from 2026-12-15T00:00Z, code 0. Each line covers one crate (6,818 lines, all of one crate).
- **The caveat.** A tier `test` run whose binary already passed runs nothing (`rust/gate/CLAUDE.md`, the kept results), so a crate's
  lines mix real runs with 0-3 s no-ops. `l7r_shared` had 32 of its 81 pre-T691 lines at 3 s or less. A mean over all lines
  understates a real run. The table counts only lines over 3 s (`tier-test-seconds.txt`).

| crate | before T691 (12-15 00:00Z to 12-17 05:44Z): runs, median (p25-p75) s | after: runs, median (p25-p75) s |
|---|---|---|
| `rust/guard/shared` | 49, 14 (9-18) | 9, 58 (47-61) |
| `rust/guard` | 79, 11 (8-17) | 10, 15 (11-54) |
| `rust/gate/crates/checks` | 197, 8 (5-14) | 25, 27 (21-39) |
| `rust/gate/crates/lane` (opt-level-insensitive, T661) | 92, 65 (47-98) | 14, 87 (70-119) |

The lane rose 34% too, so part of every rise is the day's load. The tier alone cannot say how much of each rise opt-level caused,
so the next section measures it directly.

## 2. The trial

- **Source.** A `git archive` of pool tree b3's HEAD (`9ade0ddcd3`), with its `rust/Cargo.lock`. Each config is its own copy
  with its own fresh `CARGO_TARGET_DIR`, on toolchain 1.87.0, with the copy's rust-lld config. `bench.sh` holds the method and
  `sum.sh` the summary (`summary.txt`, every row in `results.tsv`: wall s, user s, sys s, exit code, load).
- **Configs.**
  - `o0`, `o1`, `o2`: `[profile.dev] opt-level` 0, 1 or 2, with `l7r_guard`'s own entry dropped so it follows.
  - `head`: HEAD's profile unchanged (the workspace at 0, `l7r_guard` at 2).
  - `s2`: HEAD's profile plus `[profile.dev.package.l7r_shared] opt-level = 2`.
  - Every dependency and the map crates stay at 2 in all five.
- **Steps.**
  - A clean `cargo test --no-run` of the three crates together at `-j 3`.
  - Then each crate's `--no-run` on its own. `-p` of one crate resolves features apart from the three together, and
    `l7r_gate_checks` alone rebuilt 15 crates after the joint build: 93 s in HEAD's first run, `run-a`, left out of the medians.
  - Then each crate's tests warm (`cargo test -p <crate>`, default threads, each a fresh `TMPDIR`): rounds b-d for o0/o1/o2/head
    with the config order rotated each round, and rounds e-g alternating s2 and head.
  - One serial round (`--test-threads=1`, round b; HEAD also round a).
  - Edits: a private fn appended to `l7r_shared`'s `lib.rs`, then each crate's `--no-run` warm, then one each to `l7r_guard`'s
    and `l7r_gate_checks`' `lib.rs`, each crate's own `--no-run` (edit-a and edit-b; HEAD also edit-c).
- **Timing.** Each step ran under `/usr/bin/time`. User CPU seconds are the steadier figure: wall swung with the shared
  machine's load (7 to 146 over the runs; 129-146 during round c).
- **Bare cargo.** No make target builds another profile into a scratch target, as for 477 T655's and T661's trials.
- **Tests.** Every test passed in every run but three that read the real repository, which the archive is not:
  - `l7r_guard`'s `no_recipe_comment_in_the_repository_would_run` (1,086 passed, 1 failed);
  - `l7r_gate_checks`' `the_floor_catches_the_known_dry_runs_in_the_recorded_history` and
    `the_detector_finds_a_real_reader_on_the_real_tree` (524 passed, 2 failed).

  They failed alike in every config.

### The test runs, warm (medians of rounds b-d, or e-g for s2; HEAD's over b-g)

| config | `l7r_shared` wall / user s | `l7r_guard` wall / user s | `l7r_gate_checks` wall / user s |
|---|---|---|---|
| o0 | 50.4 / 62.9 | 51.0 / 50.0 | 18.1 / 15.3 |
| o1 | 57.2 / 21.7 | 42.7 / 30.3 | 6.6 / 11.2 |
| o2 | 12.1 / 20.2 | 65.8 / 34.4 | 8.4 / 12.5 |
| head (today) | 28.1 / 58.1 | 27.5 / 42.9 | 21.1 / 14.6 |
| **s2** (the lever) | **6.2 / 19.3** | **6.2 / 17.7** | **3.7 / 13.6** |

**s2 against HEAD at the same moments** (rounds e-g, load 9-25):

| | s2, run by run (wall s / user s) | head, run by run (wall s / user s) |
|---|---|---|
| `l7r_shared` | 6.2/19.3, 6.6/20.0, 5.7/19.1 | 24.3/54.9, 20.5/57.9, 19.3/54.6 |
| `l7r_guard` | 6.3/18.2, 6.0/17.7, 6.2/17.6 | 23.8/37.6, 24.5/43.5, 19.2/36.2 |
| `l7r_gate_checks` | 5.7/13.6, 3.7/13.5, 3.6/14.5 | 5.9/14.8, 17.8/14.3, 24.5/13.4 |

Each crate's sys time was about the same in every config: 24-25 s for `l7r_shared`, about 20 s for `l7r_guard` and 22-23 s for
`l7r_gate_checks`. That is their spawned processes, which opt-level does not touch.

**Serial** (`--test-threads=1`, wall / user+sys s):

| crate | HEAD (round a / b) | o0 | o1 | o2 |
|---|---|---|---|---|
| `l7r_shared` | 113 / 99 (74 / 78) | 81 (70) | 102 (39) | 67 (40) |
| `l7r_guard` | 112 / 120 (54 / 55) | 73 (51) | 84 (35) | 93 (48) |
| `l7r_gate_checks` | 79 / 139 (34 / 39) | 35 (34) | 48 (32) | 64 (30) |

The serial wall times are mostly waiting, not compute.

### Builds

**Clean test build of the three** (the joint `--no-run` plus each crate's own; wall / user+sys s):

| config | s |
|---|---|
| o0 | 348 / 589 |
| head | 402 / 830, plus about 93 s wall for the `l7r_gate_checks`-alone build that ran inside its `run-a` (about 495 s wall in all) |
| s2 | 592 / 1,531 |
| o1 | 1,158 / 2,223 |
| o2 | 1,336 / 2,594 |

The load ran 9 to 50 during the builds.

**Warm rebuild after an edit** (user+sys s, the runs a/b/c):

| config | `l7r_shared` edit, then shared / guard / checks rebuilt | `l7r_guard` edit | `l7r_gate_checks` edit |
|---|---|---|---|
| head | 12-15 / 9-11 / 17-20 | 9-11 | 4-6 |
| o0 | 13-16 / 10-11 / 20-21 | 9 | 5 |
| o1 | 16-17 / 10-11 / 18-20 | 9-10 | 5 |
| o2 | 15 / 10 / 23-24 | 11 | 5 |
| s2 | 14-15 / 8-10 / 16-20 | 8 | 4 |

The edits' CPU is the same at every level: incremental compilation reuses the optimized code. The edits' wall times ran 3-10x
their CPU (for example s2's `l7r_shared` edit 70 s wall for 14 s CPU) at every level and at low load. That is not opt-level's
doing, and this trial does not say what it is.

## What it says

- **`l7r_shared`'s tests are its own code's compute.** At opt-level 0 they take about 3x the CPU of 1 or 2 (58-63 s user against
  19-22 s), as 477 T655 found. This is the bulk of the tier's `rust/guard/shared` rise (14 to 58 s).
- **`l7r_guard`'s tests pay for `l7r_shared` too.** With the guard itself at 2 (HEAD), they take 36-43 s of user time against
  18 s with `l7r_shared` also at 2 (s2). They call its code. The guard was put back at 2 by r595, which is why its tier median
  rose less (11 to 15 s, p75 54 s).
- **`l7r_gate_checks` shows no opt-level effect.** Its user time is 11-16 s in every config. Its tier rise (8 to 27 s) is not its
  own code's speed. The likeliest cause is contention: in the tier it starts beside `l7r_shared` and `l7r_guard`, and those two
  now burn about 60 more CPU-seconds each snapshot. That is a reading, not measured. The lever's after-measurement below tests it.
- **Opt-level 1 buys little over 2.** Its tests match 2, and its clean build is 13% cheaper (1,158 s against 1,336 s wall), still
  3.3x opt-level 0's. For one crate's package entry the choice between 1 and 2 is the lever's (T754) to confirm.
- **The lever.** `[profile.dev.package.l7r_shared] opt-level = 2`, as T691 kept the map crates:
  - Saves per run of the two suites, with the third unchanged:
    - `l7r_shared`: about 39 s user CPU and 14-18 s wall;
    - `l7r_guard`: about 20-25 s user CPU and 13-18 s wall.
  - Costs about 100 s wall and about 700 CPU-s more on a clean build of the three (592 s against about 495 s), and nothing on
    a warm edit.
  - Clean builds are rare against test runs: a pool tree keeps its target, and the tier's check tree builds incrementally.
- **What the lever saves in the tier.** In the tier the two suites run side by side, so the snapshot's test wall time is bounded
  by whichever crate ends last. In 5 of the 9 post-T691 snapshots where `l7r_shared` really ran (06:18, 08:02, 13:26, 13:36,
  14:03Z), the shared-guard pair ended last. In the other 4, the lane's longer suite did. So the snapshot saving is at most about
  40 s where the pair is last, and less where `l7r_gate_checks` or `l7r_gate_task` (about 40 s) runs next longest.
- **The rest of the task.** The tier snapshot minutes before and after the lever are the filed follow-up's to measure.
