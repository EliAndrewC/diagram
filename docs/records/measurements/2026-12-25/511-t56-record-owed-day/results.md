# `make record-owed` and `make apply-edits` over a working day (511 T56, 2026-12-25)

502 T88 made `make record-owed` read each page once a run, and 502 T83 made `make apply-edits` read only the rounds it needs. Both were on
`develop` by 2026-12-23 12:03 UTC. The questions: what do the two cost over a working day since, and should the store that T88 declined
(the parsed notes and their `git log`, kept between runs) be built? No source was changed.

## The answer

**The store stays declined.** It was to reopen if the median run passes 10 s and the notes parse and the `git log` are the larger part of
it. The first holds (median 101 s). The second does not: the two are 39% to 40% of a usual run's processor time, and 9% of a wide one's.

**`record-owed` got no faster over the day.** A run that waits for nothing took 25 to 45 s here, at a load of 36 to 50. Much of the rest is
the wait for one of the three places that heavy record commands share.

**Three cheaper changes are filed**: S145, S146 and S147, below.

## The day

2026-12-24, 00:00 to 24:00 UTC, every call in `/diagram/.git/l7r-events/*.jsonl` whose first make is the command (`runs.py`). A time is the
call's, from its start to its end, so it holds whatever else the command line did.

| command | day | calls | timed | total | median | a tenth took past |
|---|---|---|---|---|---|---|
| `record-owed` | 2026-12-22, before | 94 | 90 | 173 min | 71 s | 277 s |
| `record-owed` | 2026-12-24, after | 97 | 89 | 264 min | 101 s | 507 s |
| `apply-edits` | 2026-12-22, before | 71 | 57 | 590 min | 466 s | 1,301 s |
| `apply-edits` | 2026-12-24, after | 99 | 79 | 438 min | 145 s | 999 s |

The task line's figures for 2026-12-22 (92 runs, 155 min, 69 s, 194 s) were counted another way; the row above is this count's own.

Calls that ran the one make alone, with no loop and no other make (`split.py`, `split.txt`, one row a run in `runs.tsv`), 2026-12-24:

| command | runs | total | median | a tenth took past | the session waits on it | beside its work |
|---|---|---|---|---|---|---|
| `record-owed` | 77 | 233 min | 100 s | 510 s | 48 runs, 70 min | 29 runs, 163 min |
| `apply-edits` | 65 | 303 min | 136 s | 643 s | 39 runs, 97 min | 26 runs, 207 min |

A run in the foreground is counted as waited on, one in the background as beside the work. Whether a session then sat idle for a
background run was not measured. 75 of the 77 `record-owed` runs passed 10 s.

**The wait for a place.** Since 2026-12-23 at most three heavy record commands run at once (the knob `record-places`), and one that waits
says so each minute. Of the 27 `record-owed` runs whose output is still kept, 18 waited. Their waits come to between 17 and 29 of the 27
runs' 51 minutes. The 9 that did not wait had a median of 35 s. Of `apply-edits`, 3 of 17 waited, 2 minutes at most.

## Where a run's time goes

Each run went through make (`one.sh`): gperftools' profiler at 100 Hz inside `l7r-gate` (`profile.py`), and a `git` shim that kept each git
call's time (`git-shim.sh`). "Processor" is user and system together, for make, `l7r-gate` and git.

| run, 2026-12-25 | units owed | wall | processor | the history `git log` | the notes parse | the two, of the processor |
|---|---|---|---|---|---|---|
| this tree, 1 | 9 | 56.3 s | 36.8 s | 9.0 s | 5.2 s | 39% |
| this tree, 2 | 9 | 80.5 s | 32.7 s | 9.2 s | 4.0 s | 40% |
| this tree, 3 | 9 | 59.4 s | 34.6 s | 8.4 s | 5.2 s | 39% |
| a scratch clone against `main` | 20,398 | 109.5 s | 73.0 s | 2.3 s | 4.3 s | 9% |

- **Of the wall** the two are at most 20% to 28% of the first three runs (the log's own wall, 9.6 to 12.0 s, and the parse).
- **How usual the first three are.** Of the day's 38 runs whose count of units is known, 31 owed 5 to 502 and 7 owed 13,436 to 18,495. A run
  owing 9 costs much the same as one owing 100: the whole record is parsed either way.
- **The parse** is the samples under `units::kept_or`, which parses the notes and the pages' note marks.
- **Bounds.** One machine, load 57 to 86 during these four runs. Six runs of the same tree at a load of 36 to 50, three of them plain, took 25 to 45 s.

## The changes filed

| task | the change | measured |
|---|---|---|
| S147 | the shared repository's commit graph gets changed-path filters | the same `git log`, the same output (md5): 4.5 to 4.8 s of processor over three runs, 8.6 s over two without; one write of the filters took 45 s |
| S146 | `apply-edits` computes the owed listing once, not before and after its blocks | one apply of two blocks, 87.8 s of wall: 1,665 of 2,594 samples in the two listings, 14.8 s of processor in their two logs |
| S145 | a wide `record-owed` asks the pop-ups' histories in one walk | 63 `git rev-list --before` calls: 32.1 of 73.9 s of processor, 37.9 of 110.5 s of wall, one run on 20,398 units |

T83's own after-figure (3.0 and 1.2 s) was a dry run, which makes no second listing. A dry run here took 2.8 s in `l7r-gate`.

Each benefit on the task lines is a GUESS: the day's calls times a rough saving a call.

## Running it again

The scripts keep their scratch files at `/tmp/511-t56-*`. Cut a day's lines first, for example
`grep -h '"t":"2026-12-24' /diagram/.git/l7r-events/*.jsonl > /tmp/511-t56-day24.jsonl`, then `python3 -I runs.py <that file>`,
`commands.py` (it reads the sessions' transcripts, 2 minutes) and `split.py`. A kept output is a file the command wrote that still stood
in `/tmp` on 2026-12-25, so a later run finds fewer.
