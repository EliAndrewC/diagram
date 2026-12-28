# Git starts and processor seconds of every test program, and two crates mended (S2301, measured 2026-12-28)

**The finding.** 89 test programs of the Rust tooling start `git` 54,875 times in one run of each and take 1,116 processor seconds. Eight of them
make most of the starts. `pace` and `lane` were mended: `pace` from 1,115 starts to none, `lane` from 876 to 84.

## The worst, by processor seconds

| crate under `rust/gate/crates` | git starts | processor s | tests | held by |
|---|---|---|---|---|
| lane_tier | 10,032 | 153.1 | 425 | S2324 |
| lane_flow | 15,711 | 112.0 | 67 | none: whole batches, which the rule leaves out |
| land_hand_in | 3,895 | 92.7 | 341 | S2313 |
| lane_batch | 4,360 | 51.8 | 429 | S2314 |
| measure_time | 29 | 46.0 | 159 | none: not git |
| land_filing | 1,464 | 45.2 | 247 | none |
| lane_snapshot | 3,947 | 39.6 | 295 | S1962 |
| task_tree | 1,574 | 38.1 | 274 | none |

All of them: `rows.tsv` - crate, git starts, processor seconds, tests, and tests outside an `e2e` module that start git. `none` in the second
column: no program was built where the count ran (4 crates).

## The two mended

| | git starts before | after | processor s, middle before | after | wall s, middle before | after |
|---|---|---|---|---|---|---|
| pace (39 tests, 40 after) | 1,115 | 0 | 17.4 | 2.7 | 8.6 | 1.5 |
| lane (189 tests, 188 after) | 876 | 84 | 7.7 | 4.9 | 3.6 | 2.8 |

- Old and new were run by turns with 8 threads, 6 and 5 runs of `pace`, 8 and 8 of `lane` (`turns.txt`), at a load of 55 to 80. For a
  difference of 30%, `make how-sure` on the processor seconds says BETTER for `pace` and CANNOT TELL for `lane`, whose load doubled midway;
  the new one was lower in each of its 8 pairs.
- In `lane`, 329 of the starts were `rev-parse --verify` of `staging` or `develop`, asked of told directories that are no repository.
- What `lane` still takes: 84 starts of `git` and 81 of `make`, `bash`, `date`, `sleep` and others, some 0.8 of its 4.9 s. The 109
  tests of `segment`, alone and one at a time, take 2.6 s with next to no process (S2333). `pace`'s 40, each alone, take 1.0 s together (`cpu.py`).
- On 2026-12-27 `lane`'s `test` line in `make builder-checks` took 25.5 s in the mean over 88 runs, but it held the flow tests then (`minutes.py`).
  Since S2237 moved them out, 2026-12-28T05:04Z, its line in `make check-tier` takes 3.0 s over 22 runs, and `lane_flow`'s 80.1 s over 18.
  `pace`'s took 4.3 s there over 33 runs on 2026-12-27 (`after.py`).

## Which modules the check catches

36 modules held more than 5 tests that start git, by the survey (`modules.txt`, the flow's left out). The check sees 33 of them: 29 are in
`git_starts_standing.txt`, and `lane`'s 3 and `pace`'s 1 are mended. It misses `measure_time`'s `progress` (11), `guard/builders`' `unwoken` (7) and one of
`process_checks`' tests of `hand` (6): their git is started by a script or by a test's own `Command`. Of the 390 modules with 1 to 5 such tests it refuses none.

## How it was counted

- `survey.sh`: every test program built in the lane's `check` tree, one test at a time, with a stand-in for `git` first on the `PATH` that writes a
  line for each start. It counts a `git` that a script or a `make` starts too, which the check in `git_starts.rs` does not.
- `recount.sh`: `rows.tsv` and `modules.txt`, taken again from the survey's logs. The survey's own count left out the first start of each test, which
  stands on the line of the test's name. The filed tasks' titles have the lower counts, by at most 2%.
- `told.sh <crate dir>...`: the same as the check itself is told it.
- `spy.sh <crate>`: the same for one crate of the tree `b7`, by test, with other programs counted. `turns.sh <crate> <rounds>`: the timing by turns.
- One run of each program on a loaded host (a load of 44 to 110): the counts hold, the seconds rank the crates and no more.
