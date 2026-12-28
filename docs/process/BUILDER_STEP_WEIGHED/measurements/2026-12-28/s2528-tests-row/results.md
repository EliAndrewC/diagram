# What a run of the changed crates' tests should take (S2528, S2424; 2026-12-28)

**Answer.** 5.2 processor seconds: 2.9 to compile one changed crate's test program after an edit, 2.3 to run the tests that reach it. The row said 4.5, from
3.5 and 1, with no size behind either. Decided from it: `should` of `builder-checks: rust test --reaching` in `rust/gate/crates/checks/builder-steps.json`.

## The rates

`trial.sh` in a scratch clone, two runs of each of seven crates, user and system time, load 17 to 33 on 22 cores (`trial.txt`). `fit.py` takes the
least of the two and draws a line by the crate's sources:

| | processor seconds | at 0.8 MB |
|---|---|---|
| test program, an edit in one function | 2.30 + 0.75 a MB | 2.9 |
| test program, nothing kept of the crate | 5.50 + 10.23 a MB | 13.7 |
| `cargo check` of the tests, an edit | 0.88 + 4.28 a MB | 4.3 |

A test takes 17 to 37 ms a crate at the mean, 27 at the middle; the sum takes the 17, of the crate `checks`.

## The sizes

- A crate tested: 0.76 MB at the median, 0.79 at the mean, over the 1,458 crates in the test lines of 2026-12-28 (sizes as they stood in this tree).
- Tests picked: 136 a run at the median, 11 to 522 from the tenth to the ninetieth of a hundred; 412 runs printed in the transcripts of two days, the same
  print in one transcript counted once, those with a crate run whole left out (`reach.py 48`).

## What it does not show

- A run is of two crates at the median by the event log and of one by the transcripts; the sum takes one.
- A line through seven points by size is rough: `lane`, 0.55 MB, took 4.0 after an edit where the line says 2.7.
- `takes` was not measured again and stays 30 (S2227 taken apart). `runs.py` gives 114 runs that ended at a load under 22 since 2026-12-26: 18.9 s by the clock
  at the median, 9.2 of building and 2.2 of tests, each at its own median. Of the crates timed, a compile from nothing took 0.6 to 1.5 processor seconds a second of clock, and tests 1.2 to 8.
- The row's 251 red test lines of 2026-12-26 count two lines that began at one instant in one tree once; the log holds 277.
- The row's reader (a0bee3bb41a0b8ac4) adopted it, and calls the 30 of `takes` its weakest figure: one task, at a high load.
