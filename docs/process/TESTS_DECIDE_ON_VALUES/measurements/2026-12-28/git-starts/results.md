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

## The third mended (S2324, 2026-12-28)

`lane_tier`: 10,032 starts in one run to 897, 866 of them by the five tests of its `e2e`, one test at a time with the stand-in for `git`.

| 8 threads, old and new by turns | runs | processor s, each | middle | wall s, each | middle |
|---|---|---|---|---|---|
| before | 8 | 118.4 113.7 180.0 110.8 145.8 123.2 189.2 141.6 | 132.4 | 36.7 35.7 44.6 37.5 57.5 34.0 63.9 62.1 | 41.0 |
| after | 7 | 116.1 91.3 122.6 91.6 112.2 93.9 80.5 | 93.9 | 27.2 28.6 35.0 33.6 25.8 33.0 43.4 | 33.0 |

- For a difference of 30%, `make how-sure` says CANNOT TELL for both, at a load of 45 to 97. With one thread the processor seconds went from 179.9
  to 97.1, but there the stand-in starts a shell more for each git, some 9,100 of them in the old run alone.
- The old program is the one that stood in the tree when the work began, from a base a little older: 425 tests, where the new one has 429, one of
  them this task's.
- Each test alone, at a load of 75 to 116: 112.8 s in all, 9.0 of them the five real ones. So the 424 others take 0.24 s each with next to no
  process started; some 60 of them are newly in memory, the rest were there before. What they spend it on goes on in S2348.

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
