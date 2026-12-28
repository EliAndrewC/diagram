What each step of a builder takes on a quiet machine, with six builders and with twelve, beside what it should take (S2551), read on 2026-12-28
from the logs. Nothing was compiled or timed anew.

**The answer.** The larger part is the busy machine. A task that compiles was held up 46.6 minutes with twelve builders. The same work on a quiet
machine comes to about 18 to 20, so 27 to 29 minutes is the most that less load could save. The rows whose better time is stated would give 1.8 more
minutes on a quiet machine; the kinds with no such time could add 6 to 8 at the very most, so the load's part is about three times the other or more.

**The load is not builders alone.** With twelve builders the processor was held to 17.5 W for most of the time from the first reading
(07:42Z) to 15:14Z on 2026-12-28, and to 25 W after, the hours with six among them. The same compiles, with twelve builders both times, took 1.69 times as long at 17.5 W as at 25 W (239 pairs), the same
tests 2.01 times (134 pairs); the clock read 0.69 GHz against 1.63. So about half of the compiles' gap, and most of the tests', is the power limit
and not the count of builders. The limit in the quiet hours was not recorded.

- `python3 -I steps_by_load.py`, run in place in a tree, prints every figure here; its output is `steps_by_load.txt`. It reads the event logs, the
  sampler's lines, the usage log and the transcripts, which are kept 10 days.
- **Quiet**: 0 to 2 code builders, 2026-12-27T15Z to 12-28T04Z, develop from ead235d148 to 02583a71a3, middle load 3.6. **Six**: 5 or 6 builders, nearly
  all 2026-12-28 from 16Z, develop up to 132a537d7f, load 23. **Twelve**: 11 to 13, mostly 2026-12-28 04Z to 15:50Z, develop 02583a71a3 to
  d1b770ab29, load 56. A step changed after its quiet day needs that figure taken again.

## The work held alike

| the same work | pairs | quiet, s | busy, s | times |
|---|---|---|---|---|
| compiles of one crate from one source, six | 217 | 980 | 1,175 | 1.20 |
| the same, twelve | 167 | 489 | 1,542 | 3.15 |
| tests of one crate, six | 117 | 397 | 408 | 1.03 |
| the same, twelve | 170 | 515 | 1,073 | 2.09 (the middle pair 3.13) |

## Each step

Middle seconds of a run. "Load" is twelve less quiet, "step" is quiet less should. Processor seconds are beside the wall of the same runs, at six and at
twelve; no log held them on the quiet days, nor for compiles and tests at all. "Should" is from `builder-steps.json`, most of it a guess there.

| step | runs, quiet / six / twelve | quiet | six | twelve | should | load | step | processor (wall), six | processor (wall), twelve |
|---|---|---|---|---|---|---|---|---|---|
| build of one crate's tests | in `steps_by_load.txt` | 4.24 | 6.99 | 41.2 (work not alike; alike 3.15 times) | 3.5 | 9.1 at 3.15 times | 0.74 | - | - |
| builder-checks: tests | 519 / 88 / 1,115 | 2.06 | 2.28 | 6.39 | 1 | 4.33 | 1.06 | - | - |
| builder-checks: process-idents | 186 / 112 / 1,070 | 2.06 | 2.40 | 10.8 | 0.40 | 8.75 | 1.66 | 4.72 (2.43) | - |
| builder-checks: pick of the tests | 95 / 36 / 942 | 3.83 | 1.87 | 3.86 | 0.36 | 0.02 | 3.47 | 1.30 (1.14) | 2.50 (3.74) |
| builder-checks: green-tree | 12 / 128 / 3,224 | 0.20 | 0.60 | 0.88 | 0.66 | 0.68 | none | - | - |
| builder-checks: md-size | 186 / 112 / 1,052 | 0.11 | 0.15 | 0.73 | 0.07 | 0.62 | 0.04 | 0.17 (0.20) | - |
| builder-checks: comments | 183 / 100 / 973 | 0.11 | 0.11 | 0.40 | 0.10 | 0.29 | 0.01 | - | - |
| builder-checks: feature-sets | 27 / 19 / 99 | 0.16 | 0.07 | 0.36 | 0.10 | 0.20 | 0.06 | 0.06 (0.07) | - |
| builder-checks: format | 867 / 300 / 2,768 | 0.03 | 0.05 | 0.19 | 0.15 | 0.16 | none | - | - |
| hand-in, whole, passed | 46 / 35 / 270 | 6.05 | 12.5 | 40.5 | 2.7 | 34.5 | 3.35 | 8.81 (8.88) | 19.2 (37.0) |
| hand-in: write | 56 / 37 / 272 | 1.22 | 2.28 | 9.70 | 0.36 | 8.47 | 0.86 | 2.24 (2.47) | 5.23 (8.71) |
| hand-in: apply | 51 / 38 / 316 | 0.62 | 1.52 | 5.26 | 0.24 | 4.64 | 0.39 | 1.29 (1.42) | 3.38 (6.22) |
| hand-in: tick | 48 / 34 / 253 | 1.15 | 2.06 | 4.67 | 0.30 | 3.52 | 0.85 | 2.04 (1.98) | 3.02 (6.14) |
| hand-in: keep | 42 / 32 / 183 | 0.83 | 2.53 | 4.62 | 0.35 | 3.78 | 0.48 | 1.44 (1.71) | 3.87 (5.72) |
| make decide, whole call | 152 / 114 / 780 | 3.96 | 5.10 | 18.0 | 0.5 | 14.0 | 3.46 | - | - |
| make rust-test, whole call | 81 / 66 / 802 | 13.1 | 19.8 | 111.6 (work not alike) | 4.2 | - | 8.85 | - | - |
| make guard-messages, whole call | 67 / 14 / 243 | 20.3 | 36.5 | 94.0 (work not alike) | 2.6 | - | 17.7 | - | - |
| make plan-section, whole call | 80 / 57 / 304 | 0.52 | 0.71 | 3.17 | 0.2 | 2.64 | 0.32 | - | - |
| a git command | 33 / 16 / 88 | 0.24 | 0.31 | 0.82 | no row | 0.58 | - | - | - |
| a read (cat, sed, head, grep) | 313 / 232 / 1,709 | 0.08 | 0.08 | 0.35 | no row | 0.27 | - | - | - |
| a turn of the model | 4,240 / 2,945 / 20,039 | 2.20 | 2.20 | 2.68 | no row | 0.48 | - | - | - |
| S2505's fixed compile | 20 at six | - | 6.99 | - | - | - | - | 6.00 (6.99) | - |

The other steps of the hand-in and the checks, all under 4 s at twelve, are in `steps_by_load.txt`.

## A whole task, minutes that held it up

149 tasks that compiled, ended 2026-12-28T04:30Z to 15:54Z, a mean of 46.6 minutes each. Each kind's quiet minutes are its own divided by the ratio of its
row above, so the work is the busy night's.

| kind | twelve | quiet | should | load | step |
|---|---|---|---|---|---|
| compiling | 9.40 | 2.98 | 2.46 | 6.42 | 0.52 |
| the model's turns | 6.53 | 5.99 | - | 0.53 | - |
| shell reads and edits | 5.92 | 1.35 | - | 4.57 | - |
| waiting for a compiler place | 2.87 | 0.13 | 0 | 2.74 | 0.13 |
| git | 2.36 | 0.68 | - | 1.67 | - |
| running tests | 1.49 | 0.71 | 0.35 | 0.77 | 0.37 |
| waiting for the plan review | 1.35 | 0.77 | - | 0.57 | - |
| make guard-messages | 1.24 | 0.27 | 0.03 | 0.97 | 0.23 |
| make builder-done | 1.19 | 0.18 | 0.08 | 1.02 | 0.10 |
| process-idents, pick of the tests, green-tree | 1.53 | 0.57 | 0.14 | 0.96 | 0.43 |
| kinds no row matches, at 2.09 to 3.15 times (GUESS) | 12.77 | 4.05 to 6.12 | - | 6.6 to 8.7 | - |
| **all** | **46.6** | **17.7 to 19.8** | | **26.9 to 28.9** | **1.8 where stated** |

## Limits

- "Load" is the most that could be saved, not what fewer builders would land: at two builders a task is quick and few are done.
- A better step saves more than its quiet seconds on a busy machine, some three times them for a compile, and its work is itself part of the load.
- The code of a step moved between the days. The pick of the tests was mended (S2366), so its quiet figure is of the old code and its load part unknown.
- Six builders is 70 minutes of one day, at 25 W; twelve is mostly at 17.5 W. The two are not compared here to choose a count: S2505 does that.
- Whole calls are of whatever work came, and longer runs were on the busy night. Reads and git are calls that ran one command alone.
