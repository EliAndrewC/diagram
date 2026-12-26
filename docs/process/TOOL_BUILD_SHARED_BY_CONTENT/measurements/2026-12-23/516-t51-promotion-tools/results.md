# What a promotion does before its first test (516 T51)

2026-12-23. Question: how long does a promotion take from its start to its first test, how much of that is waiting and how much compiling,
and which of it did the promotion stand behind rather than run beside? The window is 2026-12-21T17:00Z to 2026-12-23T17:00Z.

**Answer.** The tools are the smaller part. Before their first tests, promotions spent 172 minutes on tools (10%) and 1,297 minutes on the
test programs of the changed crates (78%). The promotion stood behind all of both. 23 of the 40 promotions that waited for tools or built
them had not changed the checks' own crates, so develop's kept build could have served them.

Population: 240 promotion runs ended in the window. 188 ran a test and are counted here. 51 ran none (33 minutes in all). One, check-3555,
is left out: the whole machine logged nothing from 09:02Z to 12:01Z on 2026-12-22, in the middle of it.

## From start to first test (188 runs)

1,661 minutes of the runs' 1,968. Median 3.1 minutes, 90th percentile 24.2, longest 113.2 (check-3647).

| part | minutes | share | runs with over 0.1 min | longest, min |
|---|---|---|---|---|
| waiting for the shared build of staging's tools | 90 | 5% | 33 | 17.2 |
| waiting for a compiler token, to build tools | 13 | 1% | 13 | 2.7 |
| compiling its own `l7r-rust` | 69 | 4% | 25 | 10.2 |
| waiting for a compiler token, to build test programs | 262 | 16% | 63 | 56.3 |
| compiling test programs | 1,035 | 62% | 152 | 99.0 |
| asking what must be built (`slot-tell`) | 20 | 1% | 48 | 2.1 |
| the rest: starting, reading the tree | 170 | 10% | 182 | 7.4 |

Every row is blocking: no test ran beside any of it, since tests start only when the last group of test programs is built.

## check-3717, the run the task names

It started at 16:38:39Z and ran its first test at 16:49:42Z, not about 16:46Z: 11.1 minutes.

- Tools: 0.6 minutes waiting for the shared build, then 0.5 compiling its own `l7r-rust` (16:39:13Z to 16:39:41Z).
- Test programs: 8.8 minutes. `rust/gate`'s took 16:40:37Z to 16:46:24Z, `rust/guard`'s went on to 16:49:12Z.
- The rest: 1.3 minutes.

Staging's or develop's shared builds ran beside it nearly the whole time. It waited for them only in the first 0.6 minutes.

## Which promotions needed new tools

`l7r-rust`, the program that runs these checks, has two crates of its own (`rustc`, `rustc_base`) and builds on ten more. By what the
snapshot changed against develop:

| snapshot changed | runs that waited or built | waiting for the shared build | token waits | compiling | total, min |
|---|---|---|---|---|---|
| the checks' own crates | 17 | 32 | 6 | 43 | 81 |
| only crates they build on | 21 | 56 | 7 | 26 | 88 |
| neither | 2 | 2 | 0 | 0 | 2 |

The other 148 runs waited for no tools and built none; 26 of them had changed one of those crates too.

An own build, its token waits counted, took a median 2.7 minutes over 25 runs (0.5 to 10.3).

## The shared builds beside promotions

191 shared builds ran in the window, 797 minutes. Matched to the tools' build log in order of start:

| shared build of | builds | minutes | minutes beside a promotion |
|---|---|---|---|
| staging, a promotion's snapshot | 13 | 78 | 64 |
| staging, a tip no promotion tested | 56 | 173 | 125 |
| develop | 122 | 546 | 414 |

The match is by time alone, and staging's and develop's builds overlap, so the split between the rows is approximate. Another 72 staging
builds left the line without compiling. Of 275 minutes of token waits in all runs, 135 passed while some shared build ran. How much of
that a build giving way would return is not measured.

## The levers

| lever | reach over the two days | filed |
|---|---|---|
| develop's kept `l7r-rust` runs unless the checks' own crates changed | 90 min | T54 (1) |
| where they changed, build at once and never wait for the shared build | up to 32 min, less four builds made in its place | T54 (2) |
| a staging build nobody waits for gives up its tokens while compiling | under 125 min of builds beside; the gain unmeasured | T54 (3) |
| tests start as soon as the first group of programs is built | 1,013 min pass between the two in 127 runs; a run can save at most its tests' own time, 307 min in all | T55 |

## Method and limits

    D=docs/process/TOOL_BUILD_SHARED_BY_CONTENT/measurements/2026-12-23/516-t51-promotion-tools
    python3 -I $D/first_test.py /diagram/.git 2026-12-21T17:00:00Z 2026-12-23T17:00:00Z $D/runs.tsv
    python3 -I $D/tool_changes.py /diagram/.git . $D/runs.tsv
    python3 -I $D/beside.py /diagram/.git ~/.cache/l7r-tools/build.log 2026-12-21T17:00:00Z 2026-12-23T17:00:00Z

- `first_test.py` reads each run's end and length from the lane's log, its phases from `l7r-events/`, and its attempt log for the words
  "waiting for the shared build". Each second before the first test counts once, in the table's order of precedence. `runs.tsv` has a line a run.
- The wait for the shared build writes no phase. It is taken as the time from the run's start to its first phase, so it includes some
  seconds of starting up.
- `tool_changes.py` compares each snapshot with the develop it was cut against, test files left out. The crates are those of today's manifests.
- A run is one attempt: check-3486 and check-3488 ran three times each while their red was traced.
- One window of two days on a loaded machine. 502 T67 and 511 T14 changed these waits inside it.
