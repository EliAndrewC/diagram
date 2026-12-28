# Fifteen real small tasks timed step by step (S2261)

**Figures.** measured 2026-12-28 (`make standard-change TASKS=`, `make pace`'s rows in `l7r-lane/pace.jsonl`, `make task-time`, `make
task-time-turns-and-tokens`, and the two scripts beside this file over the event log; nothing was run to be timed)

The GM asked for real small tasks in place of five runs of one 4-line change (2026-12-28). The coordinating session put 15 first in the
queue at 04:52Z to 05:03Z (S1667 S1682 S2020 S2030 S1404 S1175 S72 S1418 S1935 S1503 S1494 S1023 S1131 S1178 S2025); all 15 were handed in
by 05:40Z and stand on `develop`.

## What came out

- **Only 3 of the 15 are changes of 10 code lines or fewer**: S1494 (6 lines), S1503 (4) and S1404 (8). The other 12 change 18 to 156.
- **The three took 4.2, 6.1 and 9.0 minutes** from the taking of the tree to `staging`: the middle 6.1, twice the GM's aim of about 3. None met it.
- All 15 together: the middle 12.6 minutes, 4.2 to 35.7.
- `make pace` counts nine tasks of that size in its looks of 06:19Z to 10:19Z, these three among them. By `make standard-change` their
  middle is 9.9 minutes, 4.2 to 55.8. The three longest are no small work: S2308 rewrote a slow test (141 lines of it), S1988 waited on
  `make guard-messages`, S1921 ran one shell suite again and again.
- Against 14.3 minutes, the median of 18 such changes on 2026-12-27: **CANNOT TELL** with three (`make how-sure` gives no other word under
  four figures a side), and the three were chosen by hand.
- The machine was busy: from 04:50Z to 05:35Z a load of 52 at the median on 22 cores, work waiting for a processor about a third of the
  time (`make sampler-report`, `make task-time`). On a quiet machine each step of the machine's is shorter; how much was not measured.

## The steps, seconds a task

The three of 10 lines or fewer, then the six others `make pace` counts:

| step | the middle of nine | least to most | S1404 | S1494 | S1503 | S2239 | S2249 | S1921 | S2308 | S1988 | S2001 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| make builder-checks, rust-test | 137 s | 64 s to 1357 s | 212 s | 71 s | 105 s | 126 s | 137 s | 64 s | 1357 s | 250 s | 288 s |
| reading and other calls | 83 s | 26 s to 691 s | 141 s | 26 s | 83 s | 55 s | 90 s | 571 s | 691 s | 47 s | 40 s |
| the model, after it | 57 s | 19 s to 322 s | 57 s | 19 s | 46 s | 57 s | 147 s | 97 s | 322 s | 137 s | 39 s |
| other make targets | 48 s | 2 s to 1247 s | 2 s | 6 s | 28 s | 49 s | 186 s | 48 s | 544 s | 1247 s | 8 s |
| make builder-done, to staging | 41 s | 19 s to 94 s | 29 s | 46 s | 19 s | 34 s | 94 s | 52 s | 41 s | 39 s | 68 s |
| the model, before its first edit | 39 s | 4 s to 68 s | 35 s | 28 s | 36 s | 39 s | 59 s | 47 s | 41 s | 4 s | 68 s |
| make decide and the plan review | 23 s | 0 s to 65 s | 9 s | 23 s | 22 s | 10 s | 0 s | 63 s | 26 s | 37 s | 65 s |
| tree taken, to the builder's first word | 19 s | 10 s to 27 s | 19 s | 27 s | 26 s | 10 s | 19 s | 17 s | 12 s | 20 s | 19 s |
| edits | 9 s | 1 s to 317 s | 35 s | 9 s | 1 s | 7 s | 17 s | 217 s | 317 s | 7 s | 1 s |
| the whole | 596 s | 254 s to 3350 s | 540 s | 254 s | 366 s | 387 s | 750 s | 1176 s | 3350 s | 1788 s | 596 s |

The middle of the three alone, and each step's share of their 1,160 seconds: `make builder-checks` 105 s (33%), reading and other calls
83 s (22%), the model after its first edit 46 s (11%), the model before it 35 s (9%), `make builder-done` 29 s (8%), the tree taken to the
first word 26 s (6%), `make decide` 22 s (5%), edits 9 s (4%), other make targets 6 s (3%). The model's own turns are 11, 14 and 18.

All 15 (12 of them larger than was asked for, so nothing is decided on these):

| step | the middle run | least to most | S1667 | S1682 | S2020 | S2030 | S1404 | S1175 | S72 | S1418 | S1935 | S1503 | S1494 | S1023 | S1131 | S1178 | S2025 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| make builder-checks, rust-test | 289 s | 71 s to 1432 s | 431 s | 669 s | 751 s | 752 s | 212 s | 232 s | 289 s | 182 s | 1432 s | 105 s | 71 s | 218 s | 561 s | 185 s | 526 s |
| the model, after it | 86 s | 0 s to 325 s | 0 s | 0 s | 91 s | 109 s | 57 s | 86 s | 115 s | 100 s | 325 s | 46 s | 19 s | 65 s | 92 s | 49 s | 139 s |
| reading and other calls | 71 s | 12 s to 256 s | 116 s | 71 s | 88 s | 22 s | 141 s | 12 s | 30 s | 256 s | 160 s | 83 s | 26 s | 57 s | 20 s | 32 s | 200 s |
| the model, before its first edit | 59 s | 10 s to 118 s | 100 s | 118 s | 84 s | 98 s | 35 s | 59 s | 35 s | 58 s | 10 s | 36 s | 28 s | 68 s | 66 s | 67 s | 48 s |
| make builder-done, to staging | 36 s | 17 s to 101 s | 36 s | 36 s | 26 s | 101 s | 29 s | 25 s | 39 s | 35 s | 87 s | 19 s | 46 s | 17 s | 46 s | 79 s | 24 s |
| make decide and the plan review | 23 s | 6 s to 69 s | 37 s | 69 s | 6 s | 25 s | 9 s | 18 s | 19 s | 39 s | 44 s | 22 s | 23 s | 28 s | 12 s | 50 s | 10 s |
| tree taken, to the builder's first word | 12 s | 9 s to 29 s | 9 s | 9 s | 18 s | 12 s | 19 s | 12 s | 29 s | 9 s | 18 s | 26 s | 27 s | 11 s | 12 s | 18 s | 11 s |
| edits | 9 s | 0 s to 113 s | 0 s | 0 s | 4 s | 6 s | 35 s | 6 s | 3 s | 113 s | 58 s | 1 s | 9 s | 90 s | 9 s | 23 s | 15 s |
| other make targets | 7 s | 2 s to 284 s | 24 s | 37 s | 7 s | 3 s | 2 s | 284 s | 72 s | 4 s | 6 s | 28 s | 6 s | 5 s | 38 s | 4 s | 79 s |
| the whole | 753 s | 254 s to 2139 s | 753 s | 1009 s | 1075 s | 1128 s | 540 s | 735 s | 631 s | 795 s | 2139 s | 366 s | 254 s | 559 s | 855 s | 508 s | 1051 s |

## Inside the slow steps (`steps-inside.txt`, by `steps.py`)

1. **`make builder-checks`**, two or three runs a task. In the three: check process-idents 38, 11 and 43 s; compiling 43, 31 and 0 s; the time
   no step named 42, 15 and 2 s, most of it at the two ends of the test run; reading the tree for the green 6, 2 and 5 s. Check
   process-idents has come down since: a run took 17 s at the median in the hour 05Z and 6 to 8 s from 09Z to 12Z. It should take about 0.4
   processor seconds (S2288).
2. **Reading and other calls**. Much of it is the reading the change needs. The largest call, 121 s of S1404's 141, was one odd mistake:
   `git log -1 503f`, a commit named by four letters, which takes git over 100 s to look up in this repository (1.5 minutes of processor
   time, tried again here). No step, and seen once, so no task.
3. **`make builder-done`**. Its own parts are 15 to 21 s in the three. Then comes a stretch that no step names, between its `end` line and its
   `lane-start` line: 4, 4 and 20 s here, and over the 183 hand-ins from 04:00Z to 12:06Z 8.6 s at the median, 22.7 at the ninth tenth, 34
   minutes in all (`hand_in_tail.py`). S2351 took the reading of transcripts out of it at 10:18Z; the 34 hand-ins from 10:24Z on still
   show 11 s at the median. This stretch lies after the `done` line, so `make standard-change` counts none of it.

`make task-time` agrees where it was read: S1494's own path is 4.1 minutes, `make builder-checks` 2.1 of it in 2 runs. The figures of `make pace`
for the three (4.1, 6.1, 8.8 minutes) are within 0.2 of these.

## What was filed

| slow step | its task |
|---|---|
| `make builder-checks`: check process-idents | S2391, open; put first |
| `make builder-checks`: the two ends of the test run | S2373, open, on the priority list already |
| `make builder-done`: its parts | S2349, open, on the priority list already |
| `make builder-done`: the stretch after its last step | S2403, filed here |

Each shows in real tasks of every size, so none is a step of small changes alone. The model's turns and its reading got no task: no needless
part of them was found that recurs. Every one of these tasks together would take off about one minute of the six (a guess).

## Weak points

- Three tasks. One more or less moves the middle by a minute or two.
- Two of the three (S1494, S1503) change a printed line, so they ran few tests or none.
- `make standard-change` gives a call beside another only the time it adds, and books a command that edits and then runs
  `make builder-checks` to the checks.

Again: `make standard-change TASKS="S1404 S1494 S1503"`; `python3 steps.py <git common dir>/l7r-events/standalone-tasks.jsonl S1404 S1494 S1503`;
`python3 hand_in_tail.py`. The transcripts are kept 10 days.
