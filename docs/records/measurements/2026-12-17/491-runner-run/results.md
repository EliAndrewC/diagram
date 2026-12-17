# The first census and the tier's baseline split (491 T02, measured 2026-12-17)

Feature 491 (fast tests) refactors the slowest test modules first (plan D2). Each module is picked by a census taken just before
its work begins, and each landing is measured before and after (plan D3, spec US2). This is the first census, taken rather than
read from 477 T624's record (`docs/records/measurements/2026-12-16/test-speed/`). Beside it is the correctness tier's baseline
split over the `WINDOW_D` = 2 days before it (spec US2 scenario 3). No code was changed.

**It picks lane `runner::run`** (488.5 s serial, 412 tests), as plan D6 expected. The order after it has moved from D2's
provisional one (below).

## Method

- **Build.** `make rust-test CRATE="<all 35 crates>" ONLY="t491_t02_matches_no_test" FRESH=1 REASON="491 T02 census build"` in
  pool tree b3 at its handout (develop `5dcfa00553`) built every test binary and ran none. It took four calls, 2026-12-17 ~11:00Z to
  ~12:40Z, because each call stops at the harness's 20-minute limit; the build's progress carries over. Most of that time was
  waiting for a build slot (load 20 to 40).
- **Each Rust test alone** (`run-binaries.sh <out> ser`, then `tests-tsv.sh`). This is 477 T624's method, its scripts copied here.
  Each test binary ran directly with `--test-threads=1` and libtest's `--report-time`, in the record's environment. Two changes:
  the build date is a setting (`NEWER=2026-12-16`), and each binary name keeps only the binaries within 15 minutes of its newest.
  A crate built more than once leaves older hashes beside the current one. A crate's library and binary targets are two binaries
  of one name, linked minutes apart. The run found the 42 binaries the record found. The lane crate ran first, alone
  (`ONLY_BINS=l7r_gate_lane TMO=3600`, ~12:00Z to ~12:13Z, load 11 to 17). The other 41 ran ~12:40Z to ~12:55Z at load 8 to 38,
  `l7r_mode_a` last. `walls-serial.tsv` holds each binary's wall time and its load before and after.
- **Failures.** 13 tests fail outside the harness's environment, the record's same 13: bundle 5, ci 2, record 4, reviews 1 and
  trials 1. Each fails in under 1.4 s, and their times are kept.
- **Modules.** `modules.sh` sums each test's serial seconds by its crate and module. A module is the test path's first two
  segments, cut at a `tests` segment (`runner::run::tests::x` gives `runner::run`). D2's own method,
  `awk -F'\t' -v p=runner::run:: 'index($3,p)==1{s+=$5}'` over the rows, gives the same figure for `runner::run`.
- **Hook suites** (`suites.sh`, running `suite-cases.sh` on each suite). 83 of the 86 `tests/hooks/test-*.sh` ran serially
  (`PARTS_MAX=1`), ~12:35Z to ~12:55Z, with the load before and after each. This overlapped the Rust run, so each adds about
  1 to the other's load. The three that are only a `cargo test` of `l7r_guard` were left out, as in the record.
  - **Reruns.** Two suites spent their first run on a tool build: `house-style-hooks` waited for a build slot and was cut at
    600 s, and `l7r-gate.1` spent 163 s at its line 282, `l7r-gate.sh mode-a`'s build of `l7r-mode-a`. Both, and the four next
    slowest, ran again once the tools were built; `suites.tsv`'s `wall_s_again` holds that second figure. The census takes it
    where one exists.
  - **Exits.** The record's same 9 suites exit non-zero outside `hookrun.sh`, and their times are kept; `house-style-hooks`' 124 is its cut.
- **The tier's split** (`tier-split.sh <from> <to> [<crate dir>]`). It reads the correctness tier's `Phase` lines
  (`make=check-tier`) in `/diagram/.git/l7r-events/*.jsonl` from 2026-12-15T12:00Z to 2026-12-17T12:00Z.
  - **Steps.** Each step's lines are summed. A run's `test` step is its longest `step=test` line among the lines that share a
    `t0`, as the record reads it.
  - **Load.** Beside each step is the mean 1-minute load over its lines, read from the memory sampler's `load1` samples, 10 s
    apart.
  - **Sides.** Test-side is `test`, `suite` and `guard-cases`; build-side is every other step.
  - **Suites.** The suites of one run run several at once, so their sum is not wall time. Their intervals merged are given beside
    it.
  - **Lane runs.** With `rust/gate/crates/lane`, the script gives the `test` step of the runs holding that crate. No suite or
    build line names a crate.

## The census (serial)

9,566 tests take 1,734 s summed (the record: 9,507 and 2,790 s). The difference is 477 T635's reviews test, 480 s, since fixed,
and land, 211 s against the record's 630 s. The slowest modules and suites:

| rank | module or suite | tests | serial s | record's s (2026-12-16) |
|---|---|---|---|---|
| 1 | lane `runner::run` | 412 | 488.5 | 473 |
| 2 | suite `sync-with-main` | - | 163.4 (171.8 first run) | 235 |
| 3 | lane `snapshot` | 110 | 100.4 | 92 |
| 4 | suite `entry-gate` | - | 99.8 (95.9) | 71 |
| 5 | rustc `rustc` | 344 | 88.8 | 59 |
| 6 | suite `review-gate` | - | 86.5 (94.5) | 183 |
| 7 | land `hand_in` | 221 | 61.1 | 268 |
| 8 | land `file_staged` | 116 | 55.5 | 130 |
| 9 | suite `pair-hooks` | - | 53.8 | - |
| 10 | task `builder_tree` | 111 | 51.8 | 41 |
| - | suite `l7r-gate.3` | - | 40.9 (88.9) | 46 |
| - | suite `land-tooling` | - | 33.7 | 103 |

`modules.tsv` holds every module, `suites.tsv` every suite, and `tests-over-100ms.tsv` every test of 100 ms or more.

**The slowest not yet refactored is lane `runner::run`.** No module of feature 491 has been refactored yet.

**D2's provisional order moved after the first.** D2 read: `runner::run` 473, land `hand_in` 268, `sync-with-main` 235,
`review-gate` 183, land `file_staged` 130, `land-tooling` 103, lane `snapshot` 92. The census reads: `runner::run` 488.5,
`sync-with-main` 163.4, lane `snapshot` 100.4, `entry-gate` 99.8, rustc `rustc` 88.8, `review-gate` 86.5, land `hand_in` 61.1,
land `file_staged` 55.5. Land `hand_in` fell 207 s, and `review-gate` and `land-tooling` fell too. `entry-gate` and rustc
`rustc`, absent from D2's list, now stand above `hand_in`. D2 takes a census before each module is begun, so this changes only
the second pick on: as the census stands, that is `sync-with-main`.

## Inside `runner::run`, by the tasks' groups (serial)

| group (task) | tests | serial s | task line's s (record) |
|---|---|---|---|
| `tests::snapshot::red` (T03) | 51 | 129.9 | 135.8 (59 tests) |
| `tests::snapshot::review` (T04) | 38 | 76.1 | 69.4 |
| the rest of `tests::snapshot` (T05) | 70 | 52.2 | 67.6 (about 66) |
| `tests::fixup` (T06) | 42 | 64.8 | 56.5 (38) |
| `tests::stream` (T07) | 44 | 62.0 | 51.7 (35) |
| the rest, `halving` 17.8 and `flaky` 11.6 among it (T08) | 167 | 103.5 | about 92.5 |

By D2's "slowest test group first", T06 (64.8 s) and T07 (62.0 s) now stand above T05 (52.2 s). T03 and T04 keep their
places.

## The tier's baseline split (2026-12-15T12:00Z to 2026-12-17T12:00Z)

| side | step | lines (test: runs) | minutes | mean load |
|---|---|---|---|---|
| test-side | test | 760 runs | 618.5 | 26.2 |
| test-side | suite | 1,802 | 535.5 summed, 113.4 merged wall | 22.4 |
| test-side | guard-cases | 84 | 51.0 | 19.3 |
| build-side | build | 1,108 | 534.1 | 14.7 |
| build-side | slot-wait | 260 | 283.1 | 16.5 |
| build-side | tool-build | 393 | 266.4 | 21.1 |
| build-side | slot-small | 268 | 3.2 | 18.8 |
| build-side | slot-tell | 1,108 | 0.3 | 14.2 |

- **Test-side:** 1,205 minutes summed, or 783 with the suites' merged wall in place of their sum.
- **Build-side:** 1,087 minutes.
- **Runs holding the lane crate:** 83 of the 760 runs' `test` steps, 229.3 minutes at a mean load of 28.2
  (`tier-split-lane.tsv`). That is the "before" for `runner::run`'s windows (US2 scenario 1), taken at this census.

The tests are still about half of the tier's minutes, or a little over 40% with the suites' overlap merged.

## Files

- `run-binaries.sh`, `tests-tsv.sh`, `suite-cases.sh`: 477 T624's method. Only `run-binaries.sh`'s build date and binary choice
  were changed.
- `suites.sh`, `modules.sh`, `tier-split.sh`: this census's own scripts.
- `walls-serial.tsv`, `tests-over-100ms.tsv`, `modules.tsv`, `suites.tsv`, `tier-split-all.tsv`, `tier-split-lane.tsv`: the
  figures.
