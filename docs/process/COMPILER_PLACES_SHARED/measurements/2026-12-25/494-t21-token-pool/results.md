# 477 T700's compiler token pool, before and after (494 T21, 2026-12-25)

Load this file when: you are judging the count of compiler places (8, `L7R_BUILD_TOKENS`, since 2026-12-23 the setting
`compiler-places`) or the two kept for the critical builds (`L7R_BUILD_TOKENS_RESERVED`), or re-reading 477 T700's falsifier
(`docs/process/audits/build-slot/part-3.md`, "The token pool").

**The answer.** Both stand: 8 places, 2 of them kept. The pool bounds the compilers at once, no compiler was killed for memory in its
first 60 hours against five in the 24 hours before, and the critical builds wait about half as long a snapshot, while the builders start
twice as many test builds an hour. The falsifier's words were met later, from 2026-12-22, by kills with 8 compilers or fewer. In those the memory was held by
processes that are not compilers, which fewer places would not free.

## The windows

`477 T700` (`4f0020e880`) reached `staging` at 2026-12-17T07:14Z and `develop` at 11:37Z (`develop`'s reflog). The pool changed again on
2026-12-20 (494 T22: no slots, idle places lent), so the clean "after" is window A.

| window | from, to (UTC) | hours | trees held, mean | memory cap, GiB |
|---|---|---|---|---|
| before | 12-16T07:14, 12-17T07:14 | 24.0 | 3.5 | 10 |
| A: the pool under the old slots | 12-17T19:00, 12-20T07:06 | 60.1 | 5.2 | 10 |
| B: no slots, places lent | 12-20T07:06, 12-23T19:22 | 84.3 | 7.1 | 8 to 12 |
| C: the count changed by hand | 12-23T19:22, 12-25T13:00 | 41.6 | 7.5 | 10, 12 |

The count was set between 2 and 10 in window C, so C judges no one count. The 11.8 hours between "before" and A are left out: a tree
holding the older code still built outside the pool.

## Compilers at once, and memory

Every sample the sampler kept was read (`mem.py`; one about every 10 s). Its memory rows start "before" at 12-16T06:44Z, A at 12-17T18:53Z
and end C at 12-25T13:29Z, a few minutes off the table above.

| figure | before | A | B | C |
|---|---|---|---|---|
| samples | 8,293 | 20,372 | 23,469 | 10,674 |
| `rustc` at once: median / p90 / p99 / most | 4 / 8 / 18 / 31 | 5 / 8 / 9 / 23 | 7 / 10 / 12 / 15 | 8 / 9 / 19 / 28 |
| samples over 8 `rustc` | 8.4% | 1.4% | 16.2% | 18.9% |
| samples at 7 or 8 | 9.3% | 24.5% | 46.9% | 53.0% |
| shared memory in use, GiB: median / p99 / most | 5.29 / 8.69 / 9.73 | 4.55 / 7.25 / 9.87 | 5.96 / 10.74 / 11.83 | 7.15 / 9.65 / 10.48 |
| the same with 5 to 9 `rustc`: median / p99 | 5.99 / 8.05 | 4.83 / 7.22 | 6.37 / 10.87 | 7.14 / 9.62 |
| the same with 1 to 4 `rustc`: median | 4.97 | 4.23 | 4.71 | 7.82 |
| samples at 9 GiB or over | 0.41% | 0.16% | 9.06% | 5.84% |

- Against 477 T621's reading (p99 7.94 GiB at 5 to 9 `rustc`; 10 or more in 819 of 12,861 samples, 6.4%) window A reads 7.22 GiB, and
  10 or more in 150 of 20,372 (0.7%). Against 477 T689's worst case of 17 to 22 at once, p99 in A is 9.
- What A still had over the count came in 15 bursts over 9 `rustc` (`over.py`), 23 at the most. 497 T54 and T69 traced such bursts to
  cargo calls outside the pool, in part. In B and C an extra ninth place, a count set at 10 for a time and calls outside the pool are
  mixed; this reading does not part them.
- In C memory with 1 to 4 compilers is as high as with 5 to 9: the compilers no longer decide it.

## Memguard's kills

`kills.txt`, one line a kill. From 2026-12-19T20:58Z they are memguard's own notices to the session it killed (`notices.sh`), all of them.
Before that those files are gone, and the kills are the notices found in the sessions' transcripts (`kills.py`), which reads one form of
the notice: a whole command killed, or a kill no session was told of, would be missed there. The sampler's `oom_kill` stayed 0 through
all of them. `killctx.py` reads the samples beside each.

| window | kills | of `rustc` |
|---|---|---|
| before, 24.0 h | 8 | 5 |
| between, 11.8 h | 2 | 0 |
| A, 60.1 h | 2 | 0 |
| B, 84.3 h | 21 | 4 |
| C to 13:30Z, 42.1 h | 15 | 0 |

- Before: 12 to 23 `rustc` ran at the memory peak beside each of the eight.
- A: a 2.8 GB `l7r-gate measure tool-yield` with 18 `rustc` live (2026-12-19T20:58Z), and a 4.8 GB `python3` with 4 (2026-12-20T04:01Z).
  All 24 of A's samples over 9 GiB at 8 `rustc` or fewer had that `python3` on top.
- B: the `rustc` killed were 0.2 to 0.5 GB each, in three episodes: 12 live with 13 trees held (12-23T01:44Z, two of them), then 8 live
  with 9 trees (09:42Z and 12:18Z). No process over 0.4 GB was on top in the samples beside them.
- B and C: the other 32 kills were `l7r-embed` (15, 0.8 to 1.2 GB with its command), `l7r-gate` (10, 0.3 to 3.8), `python3` (four, 0.8 to
  3.4) and one each of `script`, `grep` and `l7r-rust`.

## The correctness tier's compile time

As 477 T694 counted it: the union of the check tree's `build` and `tool-build` lines inside each code-changing snapshot (`snap.py`,
`snapshots.tsv`). It gives 194.5 min for T694's own 19 snapshots, where T694 wrote 192.3. The checks wait on this time. "Before" here
takes every such snapshot from 12-16T12:00Z whose commit does not hold T700, and A those that hold it, to 12-20T07:06Z.

| figure | T694's 19 | before | A | B | C |
|---|---|---|---|---|---|
| code-changing snapshots | 19 | 41 | 186 | 201 | 180 |
| compile minutes, a snapshot | 10.2 | 7.5 | 7.8 | 10.5 | 7.1 |
| crates compiled, a snapshot | 17.6 | 19.2 | 28.0 | 43.3 | 53.0 |
| compile seconds, a crate | 34.8 | 23.3 | 16.7 | 14.6 | 8.1 |
| minutes waiting for a place or slot, a snapshot | 3.5 | 3.0 | 1.6 | 2.4 | 0.6 |
| wall minutes, a snapshot | 14.4 | 12.7 | 10.7 | 14.7 | 9.2 |

- The falsifier names T694's 19, and A is under them: 7.8 minutes against 10.2. Against all 41 it is level, for 1.5 times the crates.
- By size the median snapshot fell in A from 7.4 to 6.7 minutes at 16 to 40 crates, and from 19.1 to 13.8 at 41 or more.
- Not the pool's alone: crates were split in the same days, so one is smaller, and 477 T689 had raised the critical builds from 3 to 8
  compilers 2.6 hours before the pool. Five of the 41 ran on that.

## The builders' build time

The `Phase` lines of the pool trees `b<N>` (`build.py`), each tree's lines joined so no minute counts twice. The builder waits on them,
except a pre-warm's.

| figure | before | A | B | C |
|---|---|---|---|---|
| compile minutes, an hour of the clock | 52.2 | 176.9 | 159.1 | 195.9 |
| compile minutes, an hour of a held tree | 14.7 | 34.3 | 22.5 | 26.3 |
| waiting minutes, an hour of the clock | 21.3 | 98.4 | 85.0 | 113.0 |
| waiting minutes, an hour of a held tree | 6.0 | 19.1 | 12.0 | 15.2 |
| test builds that compiled one crate: median seconds | 17.3 | 25.6 | 28.0 | 33.4 |

- The builders waited three times as long a tree-hour in A, and a single crate took them half as long again. 45 kinds of build (one crate
  asked, and 1, 2 or 3 and more crates compiled) ran three times or more on both sides: 35 were slower in A, the median by 1.52 times (`like.py`).
- That is not a price of the pool alone. The trees held rose from 3.5 to 5.2 and the test builds from 55 to 116 an hour, over the same
  22 cores. The two cannot be parted here, since no window has the one without the other.

`make task-time`'s own reading, a day of each side (`compare.txt`, from `make measure-compare A=2026-12-16T07:14:00Z..2026-12-17T07:14:00Z
B=2026-12-18T07:14:00Z..2026-12-19T07:14:00Z`): the landed tasks' blocking minutes, which the work waits on. It leaves out a build that
outlives its call (489 T95), so its figures are lower.

| figure | before | a day of A |
|---|---|---|
| tasks landed; tree-hours held | 67; 84.7 | 90; 107.9 |
| compile, blocking minutes: in all, a landed task, a tree-hour | 827.3, 12.3, 9.8 | 1,281.5, 14.2, 11.9 |
| waiting on a build slot or place: the same | 142.4, 2.1, 1.7 | 879.7, 9.8, 8.2 |

It says the same: builders wait more in the pool. Tasks landed a tree-hour were level, 0.79 and 0.83.

## The two knobs

- **Eight places: kept.** Fewer would free little: a `rustc` adds about 0.2 GiB (0.235 in 477 T621, 0.203 in 497 T53), so 8 to 6 frees about
  0.4 GiB, under one `l7r-embed`, and the builders already wait 12 to 19 minutes a tree-hour. More was weighed by 501 T18, which found no
  spare memory in the hours it would help.
- **Two kept for the critical builds: kept.** The check tree's waits went from 8.1 to 5.6 minutes an hour and the landing tree's from 25.5
  to 12.8 (`waits.py`), while the builders' rose. No other count of kept places was tried.
- **The falsifier's memory clause no longer tells the pool from the rest.** It fires on any kill with 8 `rustc` or fewer live. Read it as a
  `rustc` killed with 8 or fewer live and no other process over 1 GiB; that was met twice, on 12-23 at 09:42Z and 12:18Z, both with nine
  trees held.

## What holds the memory now, and where it is filed

- `l7r-gate`'s reports: 3.8 GB in `make task-time` (killed 12-25T13:30Z), 2.4 GB in `make tier-counts` and in `make measure-compare`. S128
  holds the first, 494 T09's line the second.
- `l7r-embed`, 0.9 GB, 15 of the last 36 kills: 519 T82.

## How to run it again

    G=$(git rev-parse --path-format=absolute --git-common-dir); W=/tmp/494-t21-w; mkdir -p $W
    grep -ah '"ev":"Phase"' $G/l7r-events/*.jsonl > $W/phases.jsonl
    jq -c 'select(.tier=="check" and (.event=="snapshot" or .event=="run"))|{utc,event,id,snapshot,code,minutes,red}' \
      $G/l7r-lane/lane.jsonl > $W/checks.jsonl
    bash notices.sh; python3 -I kills.py ~/.claude/projects > $W/kills.txt; python3 -I killctx.py; python3 -I over.py; python3 -I like.py
    python3 -I waits.py
    python3 -I snap.py > $W/snapshots.tsv          # every snapshot; the file here keeps those that compiled
    python3 -I mem.py before=2026-12-16T00..2026-12-17T07:14 A=2026-12-17T18:33..2026-12-20T07:06 B=2026-12-20T07:06..2026-12-23T19:22 C=2026-12-23T19:22..2026-12-26
    python3 -I build.py before=2026-12-16T07:14..2026-12-17T07:14 A=2026-12-17T19:00..2026-12-20T07:06 B=2026-12-20T07:06..2026-12-23T19:22 C=2026-12-23T19:22..2026-12-25T13:00

The sampler keeps seven files, about nine days: the "before" samples are the next it drops.
