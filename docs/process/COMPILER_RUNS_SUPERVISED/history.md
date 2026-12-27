## A run's output: read to the pipe's end, or ended at the program's exit (2026-11-27, 451 T364)

- **Weighed**: `Command::output`, which returns once every holder of the pipes has closed them, against waiting on the program
  and then draining what is buffered, against leaving the wait and failing the leak instead, the two cures 451 T364's line
  offers, from 451 T340's finding that nine left processes held the guard crate's test phase 3.2 s a run (83 runs, median
  5.5 s, 2026-11-25/26).
- **Taken**: both: the drain at the exit (commit e2e186676b) and the leak pin of the next entry, for the reason why.md's
  `pipes_drained` gives; `DRAIN` 250 ms a GUESS, a tenth of the 3.1 s the leak cost.
- **Reopens**: a run whose output's tail was cut, or a leak's cost past a second again.

## A pipe's holder: found once, or twice apart (2026-11-27, 451 T535)

- **Weighed**: the drain's test failing once on good work (the batch gate of 2026-11-27 19:10Z, under the coverage run) as a
  flake in the test, against a race in the drain that cuts a real late reader's tail; the round arbiter ruled it a defect in
  one or the other (red-gate@2026-11-27T19:10:08Z, as 451 T535's line records it).
- **Rejected**: a flake in the test: with the window forced, a child spawned between its fork and its exec was named a holder
  and the late pipe cut, red 3 of 3 (commit bba50212b2).
- **Taken**: such a child skipped, and a holder counted only when found twice `AGAIN` (50 ms, a GUESS) apart, for the reason
  why.md's `pipes_drained` gives.
- **Reopens**: a late reader cut with no holder of its own, or a `HELD` line naming this process's own child.

## A process a test left: unseen, or the crate red (2026-11-27, 451 T363)

- **Weighed**: the leak pin reading the run's `TMPDIR` alone, which named no process (451 T340's stand-ins left nine a run and
  nothing said so), against also naming a process alive once the test binary has exited, found by a process group or session
  of its own as 451 T363's line suggests, or by the run's `TMPDIR` in its environment.
- **Rejected**: a process group of its own: `land`'s stop sends TERM to the groups it holds, and a test run in its own group
  would escape it (commit f2c03eff6f, `left.rs`).
- **Taken**: the environment, the crate failed by name and the process killed after `GRACE` (1 s, a GUESS, the coordinating
  session's call of 2026-11-27, as `left.rs` records it), for the reasons why.md's `leaks_named` gives.
- **Reopens**: a test process found to clear its environment, or a batch gate red on a process that was ending on its own.

## A file a test left: in `/tmp`, or the crate red (2026-11-11, 449 T101)

- **Weighed**: checks and tests removing their own scratch directories, against the runner giving each crate's tests a fresh
  `TMPDIR` and failing the crate on what is left in it, from about 329,000 directories, roughly 126 GB, found in `/tmp`
  (449 T101's line, the GM's report of 2026-11-11).
- **Taken**: both: every temp directory removed on exit, failure and panic, and the runner's pin (commit b0419d9cb0), for the
  reason why.md's `leaks_named` gives.
- **Reopens**: scratch directories found again in `/tmp` from a crate's tests.

## A slow green run: reproduced, or caught where it runs (2026-11-27, 451 T463)

- **Weighed**: reproducing the land crate's six slow green runs (61 to 102 s), which 70 runs did not (451 T455's measurement),
  against recording the next one live.
- **Taken**: the live record once a program passes `AFTER` (30 s, a GUESS), written once and never slowing the run, cut at
  `CAP` (64 KiB, a GUESS sized to hold a run of hundreds of processes, as `alive.rs` records it; commit 5e0e3812fa), for
  the reason why.md's `slow_runs_recorded` gives; for every crate's test programs, not the land crate's alone that 451
  T463's line named: 451 T463's plan section asks that scope in its constraints and gives no reason for it.
- **Reopens**: a slow run's cause that the record does not show.

## A slow run's record: what was alive, or also which tests took the time (2026-11-27, 451 T470)

- **Weighed**: libtest's per-test times on the end of a slow test binary's record, as 451 T463's line asked
  (`--report-time --format json` under `RUSTC_BOOTSTRAP=1`), against the record of its processes alone; and the words given
  to the built binary alone, against `RUSTC_BOOTSTRAP=1` in cargo's environment.
- **Rejected**: `RUSTC_BOOTSTRAP=1` in cargo's environment: on a scratch crate over thiserror it rebuilt five crates, and the
  next plain run two again (2026-11-27). `--format json`: the checks' summary line, `only::judge` and a red crate's shown
  output read libtest's human output, which JSON replaces. `--logfile` beside `-q`: libtest writes a deprecation line to
  stderr on every run (451 T470's plan section).
- **Taken**: `-Z unstable-options --report-time` on the built binary alone (commit f2c03eff6f), its times on the end of the
  record, slowest first, cut at `CAP` once more, for the reason why.md's `slow_runs_recorded` gives; why the times take a
  `CAP` of their own rather than the record's rest, no source says. A crate's `cargo test` is given no times.
- **Reopens**: a slow run's record without its per-test times, or a test build rebuilt for the words.

## The live records: unbounded, or pruned (2026-11-27, 451 T473)

- **Weighed**: the `alive/` directory left to grow, a record of up to 64 KiB written by every loaded run past 30 s, against
  keeping the newest N, against keeping those under M days, both offered by 451 T473's line.
- **Taken**: the newest `KEEP` (50, a GUESS) pruned where a record is written (commit 2ecaea6398); no source says why the
  newest count was taken over an age; the GM's go-ahead of 2026-11-27 for the load-bearing knobs, as
  `docs/process/audits/alive-records-keep.md` records it, which no feature or task line and no dated rulings file records.
- **Reopens**: a slow run's record pruned before anyone read it.

## The slow-run tests' record: read after a clock, or after the event (2026-12-02, 468 T80)

- **Weighed**: 468 T79's wider margin in the tests (their bound 100 ms to 5 s), which left the race of a record read before
  the stand-in's child ran (1 of 5 unloaded runs red at a 1 ms bound, commit d5c6027ed9's message), against waiting on the
  event the test means.
- **Taken**: a gate file in test builds alone: past its bound a test's watch writes its record only once the file exists, and
  nothing if the run ends first (commit d5c6027ed9, `alive.rs`'s `opened`); a real run's record is never held, so
  `slow_runs_recorded` is unchanged.
- **Reopens**: a slow-run test red on a record read before its child ran.

## A link heal's lock: waited for ever, or bounded (2026-11-26, 451 T336)

- **Weighed**: the two cures 451 T336's line offers for a build the pre-warm cut, ending it at a compile unit's boundary or
  giving the pre-warm its own incremental directory, against a heal in the test build itself; then the heal dropping a
  crate's incremental directories without cargo's lock, against waiting on the lock without a bound, against a bounded wait.
- **Rejected**: the pre-warm with its own incremental directory: no source weighs the line's own words; 451 T336's plan section
  priced `CARGO_INCREMENTAL=0` for the pre-warm, another artifact set, 36.2 s to build, the real build after it still
  compiling 12.2 s against 0.08 s.
- **Taken**: the first cure, made in the pre-warm, whose rule is `POOL_TREE_PREWARMED`'s (`docs/process/POOL_TREE_PREWARMED/`,
  named by 490 T49), and beside it the heal, for a build killed any other way (451
  T336's plan section, its goal), for the reason why.md's `heal_lock_bounded` gives; a bounded wait, `LOCK_S` (120 s, a
  GUESS) past the longest single crate's build measured, 82.7 s (the pre-warms of 2026-11-26 in
  `docs/process/audits/builder-prewarm.md`), and nothing dropped where the lock is not had (commit f5007f94d3).
- **Reopens**: a heal that found the lock held past `LOCK_S` by an honest build.

## The coverage build's link: healed by hand, or by the test build's heal (2026-11-28, 462 T206)

- **Weighed**: the coverage build's link failing on a mixed incremental session (`make crate-checks` on `rust/guard/shared`,
  2026-11-23), healed only by removing the crate's directories by hand, against the test build's heal (451 T336) reached
  from the coverage build.
- **Taken**: the one heal, over the coverage family's own target directory, once a family, its lock wait the same `LOCK_S`
  (commit 77f3ed1444), for the reason why.md's `heal_lock_bounded` gives; why the coverage build's wait takes the test
  build's bound unchanged, no source says (462 T206's plan section reuses `LOCK_S` unchanged and gives no reason).
- **Reopens**: a coverage step red on a mixed session the heal did not reach.

## A load reproduction: by hand, or bounded by a sentinel (2026-11-27, 462 T321)

- **Weighed**: builders loading the machine by hand, as 451 T104's and T304's did at a load of 240 to 400 for over an hour
  (2026-11-26), against `make under-load`, bounded whatever its caller does.
- **Rejected**: a sweep of `/proc` by an environment mark for a process that left the run's group, priced in 462 T321's
  handoff and not built, the checks' own cargo calls staying in the group (`docs/process/audits/under-load.md`).
- **Taken**: `make under-load` (commit 018be208d6), its run in the sentinel's group, with `MAX_MINUTES_CAP` (60), `PER_CORE`
  (3, past the 30 copies on 22 cores run by hand on 2026-11-27 at a load of 38 to 86, as `under_load.rs` records it) and
  `GRACE_S` (10 s), all GUESSes, for the reasons why.md's `load_bounded` gives.
- **Reopens**: a load run's process alive past its bound plus twice `GRACE_S`, a builder loading the machine by hand past
  `PER_CORE` a core, or a red that needs more than an hour to show.

## One sentence and a knob table, or a rule a behavior (2026-12-15, 485 T67)

- **Weighed**: the old decision's one sentence and its knob table (`decision.md` at commit 6b5c607486), whose rows name
  451 T340, T316 and T104/T304, the tasks the figures came from, where 451 T364, T336 and 462 T321 built those knobs (the
  entries above), against a named rule for each behavior the code and its tests hold.
- **Taken**: `pipes_drained`, `leaks_named`, `slow_runs_recorded`, `heal_lock_bounded` and `load_bounded`; the test run's
  ceiling (461 T107), in the same code, named by no rule and filed (485 T84).
- **Reopens**: a test run held past its program's exit, a crate green beside a process its tests left, cut load runs in the span of the
  last 50 landed tasks, each taken as a task, past 5 of the 50 (10%, an upper bound, a GUESS), or the `alive/` records written in that
  span, each taken as a task, reaching all 50 of the 50 (100%, an upper bound, a GUESS); the window a GUESS. The measurement below already
  passes the last (154 records on 2026-12-15 alone, inside the span back to 2026-12-13): 485 T85 is its reopening.
- **Measurements**:
  - `measurements/results/2026-12-15T18-35-58Z/` - the event logs: `alive/` held 50 records, 1.88 MB, spanning 2.5 hours,
    20 of them past 64 KiB, with 8 to 256 written a day since 2026-11-27, 154 on 2026-12-15 (filed as 485 T85 and 485 T86);
    45 `make under-load` runs from 2026-11-28 to 2026-12-12, 42 ending with every loop run, 1 at its bound and 2 at the
    caller's going, 2 asking the 60-minute cap; the 50th landed task back on 2026-12-13, so none of the 45 fell in the last 50
    landed tasks' span (0 of 50, an upper bound).

## A test that never ends: recorded, or killed (2026-11-28, 461 T107)

- **Weighed**: the live record alone, which a hung run outlives, against a ceiling past which the run is killed and read red, after
  batch 461-4's gate was held 4 h 51 min, 4 h 33 min of it on the lane crate's coverage test binary (461 T107's line).
- **Rejected**: a process group of the run's own, killed whole: `make land-stop` would no longer reach a test run (461 T107's audit
  entry, `docs/process/audits/test-run-ceiling.md`).
- **Taken**: `overlong_run_killed`, `CEILING` 15 minutes, a GUESS, for the reason why.md gives. The coverage binary, the one that hung
  and until then unwatched, is watched as the others are (commit 5f63243115). Answers RN-021 with `overlong_run_killed`.
- **Reopens**: an honest run killed at the ceiling, its named tests still making progress.

## A slow run: recorded, or named in the check's output too (2026-12-20, 497 T10)

- **Weighed**: the record in `alive/` alone, against a line in the check's output as well, after a test of the lane crate ran past its
  bound four times on 2026-12-19 and which test it was stayed unknown (497 T10's line).
- **Rejected**: a stack of each thread: this container refuses to let one process read another's (497 T10's plan section).
- **Taken**: the `SLOW` line, on a green crate too, `SLOWEST` 3 a GUESS (commit 0391246a89), for the reason why.md's
  `slow_runs_recorded` gives. `AFTER` was kept, though 14 of 40 runs under load passed it: the line is never a red.
- **Reopens**: a hung test that its line does not name.

## Where the ceiling belongs (2026-12-25, 528 T62)

- **Weighed**: this decision and `LANE_HOLD_RELEASED`, for the kill of a test program that never ends.
- **Taken**: this one: the ceiling says when a crate's test run ends, as this ident's other rules do (528 T62's plan section, its D1).
- **Rejected**: `LANE_HOLD_RELEASED`: it is about a hold someone sets on the lane's runner (the same D1).
- **Reopens**: a ceiling set on a run that is not a crate's tests.

## A slow coverage run: its line lost on the way to the output (2026-12-26, S1198)

- **Weighed**: a further attempt after 497 T10, not enough because a plain bug: its line was written on the coverage tests' stderr, and the
  coverage run kept the report's stderr in its place, then said nothing for a crate that passed. All 33 of the lane's logs of the 7 days
  to 2026-12-26 with a coverage test run past 31 s hold no `SLOW` line.
- **Taken**: `slow_runs_recorded` as it stands, the line now carried to the check's output from a crate green, one with a line no test
  reaches, one whose report failed, and each run of a crate run again for a cut profile.
- **Reopens**: a coverage run past its bound whose check output has no `SLOW` line.
