# Why promotion's compiling grew (S1934, 2026-12-26)

Carried from feature 491 (FR-008). "Promotion" is the correctness tier, `make check-tier`, which moves `staging` to `develop`. Before is
2026-12-15T12:00Z to 12-17T12:00Z, after is 2026-12-24T10:43Z to 12-26T10:43Z, two days each, F491.T10's windows. Read from the `Phase`
lines of the event logs and the lane's own log. No code was changed and nothing was built for it.

## What it shows

- **Promotion compiled three times as long, for nearly five times the code changes.** 534 minutes of compiling before, 1,600 after; 148
  changes with Rust in them before, 718 after. A change cost 3.6 minutes of compiling before and 2.2 now.
- **The rest of the 1,771 minutes shrank**: waits for a compiler place and builds of its own tools went from 505 minutes to 162.
- **The largest cause that need not be there**: about half the crates it tests (2,188 of 4,640) had no source file of their own changed.
  A file their tests read had moved. They account for 27 to 31% of the compiling, at most 200 minutes a day. S1943 is filed to end it.
- **Memory is not the limit.** Promotion's compilers held 1.21 GiB together at most in the time watched, three at once. The container's
  peak was the same with promotion compiling as without, 8.9 and 9.0 GiB, and nothing was killed for memory in those two days.

## The minutes, by step

A promotion waits on each of these; whether other work waited on the promotion was not measured. Overlapping lines are merged, so the
steps add up to a little more than the whole. `extract.py`, then `sides.py`.

| step | before, min | after, min |
|---|---|---|
| compiling the tests | 533.9 | 1,599.6 |
| waiting for a compiler place | 240.5 | 137.3 |
| building its own tools | 264.1 | 25.2 |
| all else on the build side | 3.6 | 39.5 |
| **the build side, merged** | 957.5 | 1,771.2 |
| the whole runs, tests too (`lane.jsonl`) | 1,580 | 1,980 |

## The growth of compiling, by cause

534 to 1,600 minutes is 3.0 times. The four rows multiply to it (`runs.py`, `outcome.py`; the crates by `git ls-tree` at noon of 12-16 and 12-25).

| cause | before | after | times |
|---|---|---|---|
| changes with Rust in them | 148 | 718 | 4.85 |
| runs that compiled, for each such change | 1.03 | 0.35 | 0.33 |
| crates compiled in such a run | 21.6 | 58.0 | 2.68 |
| seconds a crate | 9.7 | 6.7 | 0.69 |

- **More changes** is the growth. Runs did not keep pace, since one now takes more changes at once.
- **More crates in a run** is the code cut into more crates, 36 then and 94 now. The share of them a run compiles is the same: 60% and 62%.
- **Seconds a crate** fell because crates are smaller and since 2026-12-17 mostly compiled unoptimized. A busier machine worked against it.

## What else was asked

- **A busy machine.** The same crate takes 1.46 times as long in its busiest third of builds as in its quietest. Of builds of 20 crates or more,
  a crate took 3.0 s at a load of 15 to 33 and 5.6 s at 47 to 109 (`load.py`).
- **Builds from nothing.** 193 of the 957 compile-minutes that can be laid to a reason had no earlier build to start from, over the 14 hours that log reasons
  (2026-12-25T23:26Z to 12-26T13:27Z). Only 4 were builds made before and lost. In the largest, 9.7 minutes at 12:48Z, every crate was new to the
  cache. S1906, which changed the guard crates' build settings, had been committed 11 minutes before; the link was not traced.
- **An edit far down.** 740 of those minutes (`below moved` in `roots.py`) were crates built on one that had changed,
  most often `l7r_text` (281) and `l7r_lane` (134) by cargo's own reason. Cutting such crates was weighed and mostly declined (`docs/process/audits/shared-crate-cuts.md`).
- **Red runs.** 63 of 348 runs were red and held 414 minutes of the compiling; 120 more fell between runs, most of it in the search for the change at fault. Together that
  is a third of it, against 31% before, so it grew with the rest.
- **Waits for a place** are S1721's.

## The crates tested for a file they only read

`reads.py` lays each build's tested crates beside the files its snapshot changed. A crate's `Cargo.toml` may declare files its tests read (`Makefile`, `scripts/`,
the whole tree). One such file moved puts the crate in the run, and it is then compiled with all it stands on that moved since, only for a few tests to
read that file. `rust/gate/programs/checks` and `rust/gate/programs/measure` declare the whole tree and were each tested about 200 times in 656 builds, with one test each.

- **The price** was taken over the 14 hours that name each crate: 262 of 930 compile-minutes, 28%, or 124 of 396 minutes of a run's time if time falls in step.
  Without the guard's crates still optimized then, 27%. Over the two days that is up to 205 minutes a day.
- **It is an upper bound.** Time falls less than compiling where crates build side by side, and some of these crates will have no test program standing and be built all the same.
- **What S1943 gives up**: such a test runs on code that may be behind in a crate below it. The promotion already leaves a crate that is only built on a
  changed one to validation. A red there is built and run again first, so no change is sent back for a stale program.
- Three read by hand: check-4085 (8 crates tested, 3 with a file of their own moved), check-4048 (12 and 5), check-4157 (69 and 9).

## What it should take

Over those 14 hours a run's compiling took 396 minutes. Without the crates tested only for a file they read it is 272. At the pace each crate reaches in its quickest tenth
(290 of 879 compile-minutes for the crates built six times or more) that is about 90. So it stands 4.4 times above: 1.5 times is those crates, and 3.0 times is the pace. The pace is the machine
shared with the builders and how much of a crate an edit makes cargo compile again; the two were not told apart. The quick pace is a floor seen, not reckoned from the source.

## Memory

- **Live**: `make census`, 2026-12-26T13:38Z to 13:51Z, stopped by hand then (`census.py`): 196 of its 390 looks saw a compiler of promotion's, over three
  builds of 20, 62 and 10 crates. Together they held 1.21 GiB at most, three at once; the largest alone was `l7r_queue` at 0.53. A run of 90 crates was not seen.
- **Over the after window** (`load.py`, the sampler's looks): all the container's processes held a median 4.15 GiB and a peak 8.89 with promotion compiling, 3.90 and
  8.99 without, of a limit of 10 and for a time 12.
- **Before** cannot be told: the sampler's kept looks begin 2026-12-17T11:56Z, and the one census of that day saw no compiler of promotion's.

## How sure

- `make how-sure MATTERS=1 LESS=1` on the compile minutes of each run that compiled (153 and 248 runs, `perrun.py`): WORSE, 1.5 to 3.7 minutes at the middle, 2.1 more, anything from 1.2
  to 3.2. The minute that would matter was named after the totals were known. So a run is longer; a change is cheaper, since a run holds more of them.
- The largest run is 35 of the 1,600 minutes; the longest tenth of runs hold 34%.
- 1,480 of the 1,600 minutes lie inside a logged run; the 120 left are the searches above.
- **The two sides are not alike**: the crates, their build settings, the tools' builds and the machine's load all changed between them.
- The reasons a crate was compiled are logged only since 2026-12-25T23:26Z, so nothing is known of them before.

## Files

`extract.py` first; then `sides.py`, `runs.py`, `outcome.py`, `perrun.py`, `reads.py`, `roots.py`, `load.py`; `census.py <census file>`.
