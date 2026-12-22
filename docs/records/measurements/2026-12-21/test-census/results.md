# Every Rust test's own time, and the tasks that make the slow ones fast (491 T24, measured 2026-12-21)

The GM, 2026-12-21, on tests that take minutes (491 T24's line and `request.md`): every unit test over 100 ms is rewritten, and every
one over 10 ms too unless a named list gives its reason. This is the fresh census of every test's own time and the work filed from
it. No code was changed.

**The finding.** 4,516 of the 10,749 tests measured took 100 ms or more, and they are 97% of the 4,311 s the tests take one at a
time. The host was loaded, so the count on a quiet host is lower, about 3,300 (an estimate, below). Where process starts were
counted, nine in ten of these tests start `git`. 47 new tasks hold 4,483 of them; the other 33 are held by the open T09, T13 and T14.

## The spread

| at least | tests | seconds | share of the 4,311 s |
|---|---|---|---|
| 1 s | 1,081 | 2,947 | 68% |
| 100 ms | 4,516 | 4,192 | 97% |
| 10 ms | 7,066 | 4,305 | 100% |

**The load.** The 1-minute load was 44 to 112 through the run, 62 at the middle reading. The census of 2026-12-17 (491 T02) ran
mostly at 10 to 29. The 1,821 tests in both took 2.12 times as long now at the median (a tenth of them under 0.72 times, a tenth
over 4.41). Dividing every time by 2.12 leaves about 3,300 tests at 100 ms or more. So a time here ranks a module; it does not prove
that one test is over the bar. Each task times its own tests again before it starts.

## What the slow tests do

Process starts were counted for 1,458 of the 4,516 tests, in 34 of the 86 test binaries. The count was stopped there because the host was overloaded.

| the test starts | tests | seconds |
|---|---|---|
| `git` | 1,291 | 612 |
| another program, no `git` | 89 | 60 |
| `sleep`, no `git` | 12 | 6 |
| no program | 66 | 76 |

- **Not counted:** the lane crates, the task crates, most of the land crates, `rustc` and the guard crates. A `thread::sleep` and a
  program started by its full path are not seen either.
- **Tests that read the real repository:** 168 tests stand on the crates' own `readers` lists (`[package.metadata.l7r]`). 89 of
  them took 100 ms or more, 301 s together.
- **One is a fault in the code, not only in a test:** `context()` in `rust/guard/shared/lane/src/context.rs` reads a long line back in
  64 KB steps and copies and scans all it holds at each step, so its time grows with the square of the line. Its test took
  47 s, and a second copy of that test in the guard's `context_cap_hooks` took 72 s. The first task on the guards' in-process tests has it.

## The tasks

Ranked by minutes a day saved for each builder-hour, the highest first.

- **Minutes a day** are the tests' seconds, run one at a time, times the correctness-tier, landing and coverage runs a day that held
  their crate (2026-12-18 to 2026-12-21, from each crate's first run in that window; `runs.tsv`). It is 491's own measure (plan D12).
  The real wait saved is smaller, since a crate's tests run many at once, and builders' own runs are left out.
- **Hours** are a GUESS: 33 slow tests an hour, the rate of six of 491's module tasks (T04, T05, T06, T08, T11 and T18: about 335
  tests in 10.1 hours from handout to hand-in), and set by hand for the first task on the guards' in-process tests and the one on whole-repository reads.

| task | what it holds | tests of 100 ms or more | seconds | tests of 10 to 99 ms | hours (GUESS) | minutes a day | minutes a day an hour |
|---|---|---|---|---|---|---|---|
| T25 | last_run_hooks | 32 | 155 | 0 | 1 | 81 | 81.1 |
| T27 | the lane's flow tests, first half: hand_in, filing, onto_staging and their like | 51 | 151 | 0 | 1.5 | 108 | 72.2 |
| T28 | the lane's flow tests, the rest | 46 | 144 | 0 | 1.5 | 103 | 68.6 |
| T29 | lane_tier's snapshot, first half: waits, on_top, edges and their like | 61 | 221 | 1 | 2 | 101 | 50.6 |
| T30 | the tests that read the whole repository | 50 | 129 | 68 | 3 | 132 | 44.0 |
| T31 | lane_tier, the rest | 99 | 224 | 5 | 3 | 103 | 34.2 |
| T32 | the guards' heavy in-process tests | 106 | 258 | 221 | 3 | 102 | 33.9 |
| T33 | the lane crate's segment, end, hold and lane | 123 | 111 | 18 | 3.5 | 80 | 22.8 |
| T34 | task_tree's builder_tree, first half: filed, occupied, overlapping, shed and their like | 66 | 146 | 0 | 2 | 40 | 20.1 |
| T35 | task_brief's builder_done | 75 | 107 | 0 | 2.5 | 44 | 17.5 |
| T36 | task_brief's builder_queue, pool_hold and tree_tests | 84 | 103 | 0 | 2.5 | 42 | 17.0 |
| T37 | land_carry's eject_revert, take_main, keep and pull_archive | 113 | 103 | 1 | 3.5 | 56 | 16.0 |
| T38 | the checks crate's other tests and ci | 81 | 26 | 43 | 2.5 | 39 | 15.7 |
| T39 | land_filing's file_staged | 114 | 159 | 3 | 3.5 | 52 | 14.9 |
| T40 | land_carry's carry | 111 | 90 | 14 | 3.5 | 49 | 14.1 |
| T41 | land_hand_in, first half: already_built to late | 96 | 124 | 3 | 3 | 40 | 13.2 |
| T42 | task_brief's builder_brief | 88 | 74 | 2 | 2.5 | 30 | 12.1 |
| T43 | task_tree's builder_tree, the rest | 67 | 88 | 4 | 2 | 24 | 12.1 |
| T44 | reviews' other tests, wait_reply first | 90 | 57 | 57 | 2.5 | 27 | 10.7 |
| T45 | rustc's pre-warm, slot and process tests | 78 | 72 | 39 | 2.5 | 26 | 10.3 |
| T46 | land_hand_in, the rest | 126 | 128 | 16 | 4 | 41 | 10.2 |
| T47 | lane_runner, lane_base, lane_batch and lane_snapshot's tests outside T09, T13, T14 and T23 | 126 | 132 | 150 | 4 | 40 | 9.9 |
| T48 | the guard session crate's other hooks | 105 | 55 | 174 | 3 | 29 | 9.6 |
| T49 | land_filing's fast_track, with land_base and land | 80 | 76 | 13 | 2.5 | 24 | 9.5 |
| T50 | rustc's reach, kept-result and side-by-side tests | 96 | 77 | 36 | 3 | 28 | 9.2 |
| T51 | task_add | 111 | 143 | 5 | 3.5 | 31 | 8.9 |
| T52 | task_tree's layout and dones | 79 | 73 | 0 | 2.5 | 20 | 8.0 |
| T53 | reviews' owed and ledger_passes | 88 | 41 | 35 | 2.5 | 19 | 7.6 |
| T54 | the browser, core and pool crates, l7r-gate and its programs | 61 | 53 | 70 | 2 | 14 | 7.1 |
| T55 | the guard run_state crate's other hooks | 142 | 51 | 194 | 4.5 | 31 | 7.0 |
| T56 | process_checks' process_idents | 114 | 47 | 32 | 3.5 | 24 | 6.8 |
| T57 | lane_dispatch's dispatch | 83 | 48 | 79 | 2.5 | 16 | 6.3 |
| T58 | the guard's suite tools and case tables, tree_rules, and the shared hooks crate | 122 | 48 | 57 | 3.5 | 19 | 5.5 |
| T59 | rustc's other tests | 80 | 36 | 80 | 2.5 | 13 | 5.1 |
| T60 | land_run | 125 | 61 | 45 | 4 | 20 | 5.1 |
| T61 | plan | 129 | 64 | 157 | 4 | 19 | 4.8 |
| T62 | task_tick, task_base and task | 118 | 58 | 11 | 3.5 | 17 | 4.7 |
| T63 | the shared records, check_rounds and set_down crates | 94 | 36 | 144 | 3 | 13 | 4.3 |
| T64 | lane_dispatch's moot, moves, offer and review, with lane_watch | 128 | 56 | 61 | 4 | 16 | 4.1 |
| T65 | the builder queue and its policy | 114 | 31 | 101 | 3.5 | 9 | 2.7 |
| T66 | process_checks' other tests, archive and author | 92 | 22 | 66 | 3 | 8 | 2.6 |
| T67 | the measure crates | 94 | 35 | 187 | 3 | 7 | 2.4 |
| T68 | cohort, arbiter, uncited, pages, research, downloads and semantic | 124 | 28 | 161 | 4 | 6 | 1.4 |
| T69 | owed | 97 | 40 | 15 | 3 | 4 | 1.3 |
| T70 | trials, tree and diffrun | 110 | 40 | 55 | 3.5 | 4 | 1.2 |
| T71 | bundle and record | 111 | 33 | 48 | 3.5 | 4 | 1.2 |
| T72 | claims | 103 | 26 | 79 | 3 | 4 | 1.2 |

Together: 4,483 tests, 4,080 s, 139.5 hours.

## How each task does its modules

1. **Find its tests** in `tests.tsv` by the task's id, and time them again: `run-binaries.sh`, then `tests-tsv.sh`. A test now under
   10 ms is left as it is.
2. **Every test of 100 ms or more is rewritten.** The code under test takes its file contents, `git` output or clock as values, and
   one place reads the world and hands them in, as 491 T18 did for the snapshot's red step.
   - A scan of the real repository becomes a check that still runs wherever the tree's checks run. Its rule gets a unit test on a
     fixture, and its test leaves the crate's `readers` list.
   - A sleep becomes a clock handed in.
3. **A test of 10 to 99 ms** is rewritten too where the module is being rewritten anyway or the fix is mechanical.
4. **A test kept at 10 ms or more** gets a row in `specs/491-fast-tests/kept-slow/T<n>.tsv`: its path, its milliseconds and its
   reason. At most five real-`git` tests a module are kept end to end (plan D4).
5. **No decision is left unchecked.** Each removed test is mapped to the test that now checks its decision, in the same file.
6. **The before and after** are the module's seconds by these scripts, with the host's load beside them.

Moving slow tests to a later tier is not one of the ways: that is 477 T647, held for the GM's ruling.

## Method

- **Build.** `make rust-test ONLY=<a name no test has>` over the 75 crates in pool tree b2 at staging's `4de38d98af` built every test
  binary and ran no test.
- **Not measured:** `rust/mode_a` and `rust/phases`. The project's `map-work` switch is off, so the Rust checks skip them. The
  hook suites were not timed again either; the last figures are 491 T02's.
- **Times.** `binaries.sh` lists each crate's newest test binaries from cargo's own records. `run-binaries.sh` runs each with one
  test at a time and libtest's own times: 477 T624's method, now with `TMPDIR` in memory as `make rust-test` gives it. Up to three
  binaries ran side by side. 42 of the 86 binaries ran twice and the lesser time is kept (`tests-tsv.sh`); the other 44 ran once, the
  lane, guard and program crates and most task crates among them.
- **Noise.** Of the 2,859 tests of 50 ms or more that ran twice, half differed by 1.5 times or more and a tenth by 3.1 times or more.
- **One test failed**, `checks::documents::regex_scans`, on a fault at `rust/gate/crates/measure_lane/src/measure/slot_tell/contents.rs:72`
  that 501 T49 already holds.
- **Starts.** `spy.sh` runs a binary with stand-ins for `git`, `sleep` and other usual programs first on `PATH`, each logging its name.
- **Runs a day.** The `step=test` lines of `/diagram/.git/l7r-events/*.jsonl`. `lane_snapshot` was split from `lane_batch` within
  the window and takes that crate's figure.

## Files

- `tests.tsv`: every test of 10 ms or more - its task, crate, path, milliseconds and what it starts (`-` where not counted).
- `tasks.tsv`: the table above with its raw figures. `assign.rules` and `assign.sh`: which task holds which module.
- `runs.tsv`: each crate's days in the window, its tier runs a day, all its runs a day and their minutes a day.
- `walls.tsv`: each binary's pass, exit, seconds and the load before and after.
- `binaries.sh`, `run-binaries.sh`, `tests-tsv.sh`, `spy.sh`: the scripts.
