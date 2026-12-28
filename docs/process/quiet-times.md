# What each step takes on a quiet machine
<!-- PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.three_times_weighed -->

Load this file when: you say what a speed-up will save, weigh a step's time, or have changed what a step of a builder does.

A step has three times. This page keeps the middle one:

- **busy**: `make builder-steps-cost DAY=<YYYY-MM-DD>`, or the step's lines in the event log, on an ordinary day;
- **quiet**: here, the middle seconds of a run by the clock, with 0 to 2 code builders at work and a load of about 4 on 22 cores;
- **should**: `should` of its row in `rust/gate/crates/checks/builder-steps.json`, or your own sum (question 12 of
  [speed-ups.md](question-lists/speed-ups.md)). It is in processor seconds: where a step runs side by side, set it against processor time.

**Busy less quiet** is what less load would save, and **quiet less should** what a better step would. On a busy day a better step saves its gap times
busy over quiet. An example, the build of one crate's tests: 4.24 s quiet, 3.15 times that with twelve builders (13.4), and it should take 3.5. The
load's part is 9.1 s. A step as good as it should be saves 0.74 s quiet, and 0.74 x 3.15 = 2.3 on that busy day. The two are never added: 13.4 less
3.5 is 9.9, and that is all there is.

## The times

Taken 2026-12-28 by S2551 from the logs of 2026-12-27T15Z to 12-28T04Z, `develop` ead235d148 to 02583a71a3
([its results](MEASURED_MAX_BUILDERS/measurements/2026-12-28/s2551-steps-by-load/results.md)). A row taken since says its own day and commit.

| step | quiet, s | runs | its code, under `rust/gate/crates/` | stands? |
|---|---|---|---|---|
| build of one crate's tests | 4.24 | not told | `rustc` | no mend known |
| builder-checks: tests | 2.06 | 519 | `rustc` | no mend known |
| builder-checks: process-idents | 2.06 | 186 | `process_checks` | OWED: S2288, S1111, S2320, S2391 |
| builder-checks: pick of the tests | 3.83 | 95 | `rustc` | OWED: S2320, S2366 |
| builder-checks: green-tree | 0.20 | 12 | `scripts/gates/builder-green.sh` | OWED: S2286 |
| builder-checks: md-size | 0.11 | 186 | `checks` | OWED: S2320 |
| builder-checks: comments | 0.11 | 183 | `rustc` | OWED: S2320 |
| builder-checks: format | 0.03 | 867 | `rustc` | OWED: S2320 |
| hand-in, whole, passed | 6.05 | 46 | `land_hand_in` | OWED: S2298, S2321, S2344, S2349 |
| hand-in: write | 1.22 | 56 | `land_hand_in` | OWED: the same |
| hand-in: tick | 1.15 | 48 | `land_hand_in` | OWED: the same |
| hand-in: keep | 0.83 | 42 | `land_hand_in` | OWED: the same |
| hand-in: first-pass | 0.70 | 57 | `land_hand_in` | OWED: the same |
| hand-in: apply | 0.62 | 51 | `land_hand_in` | OWED: the same |
| make decide | 3.96 | 152 | `plan` | OWED: S2304 |
| make plan-delta | 2.38 | 22 | `plan` | not looked at |
| make plan-section | 0.52 | 80 | `plan` | OWED: S2336 |
| make task-add | 0.52 | 71 | `task_add` | no mend known |
| make rust-test, of whatever work came | 13.1 | 81 | `rustc` | OWED: S2373 |
| make guard-messages, of whatever work came | 20.3 | 67 | `scripts/make/hooks.mk` | OWED: S2277, S2299 |
| a git command | 0.24 | 33 | none of ours | yes |
| a read (cat, sed, head, grep) | 0.08 | 313 | none of ours | yes |
| a turn of the model | 2.20 | 4,240 | none of ours | yes |

The last column was filled on 2026-12-28 from the titles of the commits to each step's code since those hours, not from new timings: **most steps were
mended the same day**, so their figures here are the old code's and no more than an upper guess. Before you rest a decision on any row, read
`git log --oneline 02583a71a3..HEAD -- <its code>` for a change to what the step does.

## Taking one again

- **You changed what a step does**: write its new quiet time with its day and commit, or `OWED: <what changed, the task>` in its last column. A change of
  words, or of code the step does not run, owes nothing.
- **From the logs**, once a stretch with 0 to 2 code builders has passed: copy `steps_by_load.py` from beside S2551's results to a measurement folder of
  your own at the same depth, move the dates at its head and those of its samples, and run it with `python3 -I`. The column `quiet` is the figure.
- **By hand**: run the step alone, three times, at a load under 4 (`/proc/loadavg`), and write the middle one.
- **No quiet hour in reach**: do not wait for one, nor stop builders for it. Write `no quiet time: load <n>` in your answer. The estimate is then a GUESS.
