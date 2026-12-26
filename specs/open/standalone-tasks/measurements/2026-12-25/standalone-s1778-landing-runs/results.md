# Why the landing's runs grew (S1778, 2026-12-25)

Load this file when: you are changing what a landing run waits for, or measuring it again once validation is back on.

**The commonest cause is that the landing built its own tools** (the gate, the guard and the map engine): a mean 3.0 minutes a run, where
it had been 0.2. It is the step that grew most in 57 of the 155 later runs, more than any other. **The slowest runs have another
cause**: in 14 of the slowest 15 the step that grew most is the static checks, where the lint, one crate at a time, ran on after the
coverage. Third is the landing's first pass, which grows with the batch.

Every minute below is one the run, and so the lane, waited on. How long the builders waited behind the lane was not measured.

## Where a run's minutes went

Each second is counted once, for the innermost step it lies in; means, with medians in brackets.

| step | then, 171 runs | now, 155 runs | grew |
|---|---|---|---|
| building the landing's own tools | 0.17 (0.00) | 3.01 (2.20) | 2.84 |
| the first pass, less its builds and waits | 0.77 (0.57) | 3.20 (2.42) | 2.43 |
| the static checks (lint, coverage and the rest) | 4.44 (1.17) | 5.59 (1.55) | 1.15 |
| wait for a build slot, outside the static checks | 0.13 (0.00) | 0.62 (0.04) | 0.49 |
| in `make land`, no step named | 0.18 (0.00) | 0.49 (0.18) | 0.31 |
| the push | 0.15 (0.00) | 0.40 (0.00) | 0.25 |
| preflight | 0.20 (0.12) | 0.40 (0.20) | 0.20 |
| hook suites, counters, seeds and format, past the static checks | 0.23 (0.16) | 0.19 (0.13) | -0.04 |
| outside `make land`, no step named | 1.40 (0.62) | 0.29 (0.09) | -1.11 |

- **Then** is 2026-11-28 to 12-01, **now** 2026-12-18 to 12-22, when validation was switched off: no landing run is later.
- The median of all runs went from 5.4 minutes (183 runs) to 12.4 (155), the slowest tenth from 20.5 to 26.9, as the task line says.
- Runs that reached the gate: median 8.6 minutes then (110 runs), 16.1 now (87). Runs refused before it: 2.3 (73) and 7.9 (68).
- Some of the old minutes with no step named may be tool builds that nothing logged. Were all of the 1.11 that, the tools' growth
  would be 1.7 minutes and the first pass's 2.4 the largest mean. The count of runs, 57 against 32, moves less than the mean can show.

## The three causes

**1. The tools.** Now's builds took 36,753 s: the gate 13,260, the guard 11,936, the map engine (`l7r-mode-a`) 9,238, `l7r-rust` 1,723.
A build of 5 s or more took a median 121 s for the gate and 56 s for the guard and the map engine, against 16 to 18 s then.
Most of this is mended already: since 49f94c5abc (2026-12-24) the landing's tree runs develop's kept gate, guard and `l7r-rust`. No landing
run has happened since, so that is read in the code and not seen. What is left is the map engine, a quarter of the seconds, open as S1416.

**2. The lint.** It did grow. The step log timed it a month ago though the run logs did not:

| | then | now |
|---|---|---|
| seconds a crate, one crate a call | 13.1 | 36.1 |
| the same, less the time beside a wait for a build slot | 9.8 | 20.3 |
| share of its seconds beside such a wait | 25% | 44% |
| units compiled a crate | 2.0 | 3.2 |
| lint's wall a gated run, median (runs with none counted as 0) | 153 s | 318 s |
| coverage build, seconds a crate | 8.3 | 11.2 |

Then the lint ran before the coverage; now they run side by side, so the lint costs the run only what it runs on alone. It ended last in 46 of
the 74 runs that had both, by a mean 6.5 minutes, median 3.0, at the most 60.7 (`lane-648-1`). In all, 315 minutes over the five days, 63 a day: the most
a faster lint could give back. 468 T231 left the lint one pass at a time because the coverage then ended last in 14 of 15 runs, and named the lint
ending last in most runs as what reopens it. That has happened. Filed as S1781.

**3. The first pass.** It grows with the batch, and batches grew: the median seconds by the changes in the batch.

| changes in the batch | then | now |
|---|---|---|
| 0 or 1 | 42 (75 runs) | 83 (21) |
| 2 to 5 | 45 (43) | 107 (17) |
| 6 to 12 | 44 (13) | 156 (43) |
| 13 to 30 | 52 (8) | 171 (25) |
| 31 and more | none | 418 (28) |

Nothing says which of its checks takes the time: a check's own line is written for a hand-in and not for a landing. The growth is 377
minutes over the five days, 75 a day, the most a mend could give back. Filed as S1782.

## How it was got

`python3 split.py <git common dir> rows.tsv > totals.txt` (30 s; `rows.tsv` has a line a run). It reads the `run` lines of `l7r-lane/lane.jsonl`
that name no tier, and gives each run the `Phase` lines of `l7r-events` from the landing's tree that start inside it.

- **All 338 runs were read, none sampled.** Left out of the table above: 11 old runs with no step logged (165 minutes, all of 2026-11-28) and one old run of 290.5 minutes, whose coverage step alone took 277.
- **The parts add up** to the run's own minutes by the way they are cut. As a check from another source, the lint's seconds here are a median 0.98
  of what the run's own log prints (75 runs; the least 0.30, the most 1.00: the log's step also holds the waits and the
  build of `l7r-rust` before the first crate, 7 minutes of waiting in `lane-604-1`).
- **"Beside a wait"** counts any wait of the landing's tree during a lint call. While the coverage ran too, some of those waits were the
  coverage's, so the 44% is the most the lint waited.
- **The two sides are not alike.** Batches are larger now, the lint and the coverage run together, and more was running on the machine. Its load
  a month ago was not kept, so how much of the slower compiling is load was not measured. The decision does not rest on it: what each
  step costs a run now is what the filed tasks aim at.
- **One odd run does not make it.** Without `lane-648-1` the lint's 315 minutes are 255, and the tools' lead is a count of runs.

## What was decided

- **Taken**: the lint and the first pass filed as speed tasks (S1781, S1782); the tools left to 49f94c5abc and S1416.
- **Turned down**: a task of its own to look at the tools again. The same command answers it after validation's first runs.
- **Reopens**: landing runs after validation returns that still build the gate or the guard for a minute or more.
