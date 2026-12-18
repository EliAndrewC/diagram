# Why trees sat idle, and whether a build's length can be told before it starts (489 T56)

Window: 2026-12-17 21:00Z to 2026-12-18 15:05Z, 18.1 h, the earlier record's own. Part 2 is also given to 16:00Z. Read-only:
the logs and transcripts of the live pool, no source changed.

## What it found

- **Idle trees were mostly a run list with nothing left to start, not a queue for compilers.** Trees free under the cap came to
  3,727 tree-minutes. The builders waited 270 minutes for a build slot in the same window.
- **The length of a build can be guessed only roughly.** The best pair of signals ranks builds at 0.62 (1 is perfect). Ordering
  the wait by that guess saves 19% of it, against 18% for the build's kind alone and 34% for perfect knowledge.
- **An express lane admitted by predicted length saves what one more ordinary place saves, and no more.** Both cut the replayed
  wait by 69%. The gain is the place, not the prediction.
- **489 T58 is not earned by these figures.** Its bar was a cut worth its cost beyond the 18% the kind alone gives. The session
  decides; this record withdraws nothing.

## Part 1: the earlier record

`earlier/results-1505Z.md` and `earlier/results-1505Z-part-2.md` are the coordinating session's reading of the build slots, as it
wrote it, cut in two for size; its scripts, per-minute table and printed output are beside it. The free-tree figure below was
computed again from the pool's log by a new script and agrees (3,727 against 3,728).

## Part 2: why trees sat idle

`idle.py` steps through the window 10 s at a time. It takes the trees free under the cap, then the run list's tasks that were
listed but not started, and gives each free tree one of those tasks' reasons. Trees left over had no listed task to take.

| why the tree was free | tree-minutes | share | to 16:00Z | what would fix it |
|---|---|---|---|---|
| the run list had no further task | 2,700 | 72% | 2,700 | a line to the session while the GM is there to lift holds (T73) |
| the listed tasks overlapped a held tree | 674 | 18% | 747 | a narrower overlap rule (T59) |
| the one task left on the list was held for the GM | 250 | 7% | 250 | the same line (T73) |
| 489 T27 passed over in error | 47 | 1% | 47 | 489 T31, handed in 08:37Z |
| its antecedent not yet promoted to develop | 15 | 0.4% | 15 | none proposed |
| listed, then started at the runner's next look | 15 | 0.4% | 15 | none proposed |
| waiting on another listed task | 13 | 0.4% | 13 | none: a true dependency |
| refused by `make builder-brief` | 11 | 0.3% | 11 | none proposed |
| no open task at all | 0 | 0% | 0 | - |

The task line asked for four groups. Held tasks are the first and third rows, since a list with nothing left stands beside open
tasks that are held. Serial waits are the fifth and seventh. Ready but not dispatched is the second, fourth, sixth and eighth.
No open task is the last. "To now" is 16:00Z, when this was run.

Reading it:

- **The list ran dry at night.** 2,051 of the 2,700 minutes, and all 250 of the held task's, fall between 05:00Z and 13:16Z.
- **There was open work, held on purpose.** Four printed walks of `make builder-next` show 94 (00:14Z), 122 (00:34Z), 97 (05:55Z)
  and 135 (15:22Z) tasks stopped only by `make pool-hold`. The walk checks overlap before holds, so none of those overlapped a
  tree then held, though many would overlap one another. At 15:22Z 89 of the 135 were the move's hold. The GM asked on
  2026-12-18 for the talk's holds to stay.
- **The overlap rule turned the list into a chain.** From 01:15Z to 03:10Z five listed tasks started one after another, each
  within 40 s of the last one's tree being released, with two to four trees free: 486 T24, T21, T23, 477 T752, 486 T20.
- **Serial waits and refusals were small**, 24 minutes together while another listed task was not also free to start.
- **One tree was held with nobody in it**: b2, by 477 T656, for 587 minutes. It is counted as held above, so it is on top of the
  3,727. `make builder-next` leaves such a tree out of its count, and no more than nine trees were ever held, so it cost no start.

Limits. The overlap cause is inferred: the task started within 120 s of another tree's release. Only 486 T20's is also named by a
printed walk (00:34Z). Eight intervals' causes were read by hand from the walks and the lane's log; they are the `HAND` table in
`idle.py`. A free tree is given one reason, the first that applies in the order the script lists.

## Part 3: can a build's length be told before it starts?

4,281 builds took a wide place (the two wide slots, the overflow and the room slot); 3,994 were in builders' trees. `signals.py`
gives each the signals it could have read before starting. `predict.py` scores them. Rank correlation (Spearman's rho) is 1 where
the signal orders builds exactly by their seconds, and 0 where it says nothing.

| signal, builders' trees | rho | within test builds | within tool builds |
|---|---|---|---|
| the median of earlier builds of the same step and crates | 0.58 | 0.46 | 0.33 |
| changed crates among those the build reads | 0.42 | 0.49 | 0.54 |
| the same build's last time in this tree | 0.37 | 0.21 | 0.31 |
| source lines of the crates to rebuild | 0.34 | 0.42 | 0.49 |
| files changed since this build last ran here | 0.32 | 0.37 | 0.59 |
| lines changed since | 0.32 | 0.37 | 0.60 |
| changed crates, all | 0.28 | 0.33 | 0.52 |
| seconds since this build last ran here | 0.28 | 0.33 | 0.58 |
| crates to rebuild | 0.26 | 0.34 | 0.49 |
| step kind | 0.20 | - | - |
| first build of these crates here (cold) | 0.20 | 0.16 | 0.24 |
| crates that build on a changed one (fan-in) | 0.19 | 0.19 | 0.46 |
| crates named | 0.11 | - | - |

**The best two-signal rule** is the earlier builds' median with the seconds since this build last ran in the tree: 0.62, held out
(the window in six blocks, each predicted from the other five). The earlier median with files or lines changed ties it at 0.61.
Told "under 30 s" by that rule, 88% are, and the longest let in ran 300 s. Under 60 s tells little: 91% of builds are that short.

### The replays

Three wide places, as the earlier record's nearest fit (20,032 s of wait against 24,001 s observed). Waits in seconds.

| order of the wide wait, three places | wait | change |
|---|---|---|
| arrival | 20,032 | |
| shortest first by the kind's median | 16,400 | -18% |
| shortest first by the best pair | 16,216 | -19% |
| the same, less a quarter of the time already waited | 15,873 | -21% |
| shortest first by step kind and changed crates read | 16,079 | -20% |
| shortest first by the true seconds | 13,233 | -34% |

Shortest first alone made the longest wait 267 s, from 215 s; with the aging it was 228 s.

The next table adds the express lane's own 810 builds. A lane build that finds the lane full takes a free wide place, as now.

| places | wait | change |
|---|---|---|
| three wide and a lane of 1, today's telling | 21,422 | |
| the lane also takes builds told under 30 s by the best pair | 7,886 | -63% |
| the lane also takes builds told under 60 s by the best pair | 6,628 | -69% |
| the lane also takes builds told under 60 s by the kind's median | 6,736 | -69% |
| **four places for any build, arrival order, no telling** | **6,662** | **-69%** |
| a lane of 2, today's telling (489 T57) | 20,032 | -6% |
| a lane of 2, also builds told under 60 s by the best pair | 620 | -97% |
| **five places for any build, arrival order, no telling** | **609** | **-97%** |

The rows in bold are the control. A told lane looks strong because nearly every build is told short (4,131 of 4,281 under 60 s,
371 of them wrongly), so it works as one more place for anything. The earlier replay's 4% for an express class shared the three
places and added none, which is why it looked so weak.

What these waits are worth: 94% of the replayed wait (18,745 of 20,032 s) fell in the window's first half, before about
06:00Z, when the pool was busy.

Limits:

- **The replay charges nothing for a fourth build running.** It does not slow the others down on 22 cores, and it ignores memory.
  The wide slots exist for memory, so the 69% is a ceiling. T74 files the trial that would measure both.
- The replay keeps each build's arrival fixed, though a shorter wait would bring the next build forward.
- Edits are read from the builders' transcripts (a shell edit by the `.rs` paths its command names) and from each tree's HEAD
  moves, so the changed-file signals are approximate. Their rho may be low for that reason; the earlier-median signal is exact.
- The pair was picked as the best of all pairs on this one window, so its 0.62 is slightly flattered.

## The levers

| lever | tree-minutes or seconds in 18.1 h | filed |
|---|---|---|
| say the run list is running dry while someone can lift a hold | up to 2,950 tree-minutes | 489 T73 |
| narrow the overlap rule | up to 674 tree-minutes | 489 T59, already open |
| a fourth wide place, on trial for memory and slowdown | up to 14,760 s of slot wait | 489 T74 |
| shortest first by prediction | 3,816 s of slot wait, 184 s better than by kind alone | 489 T58, not earned |

## Running it again

    python3 -I idle.py 2026-12-17T21:00:00Z 2026-12-18T15:05:00Z      # idle-output.txt
    # in a scratch directory holding ph.jsonl, with this directory's earlier/*.py copied in:
    python3 -I main.py 2026-12-18T15:05:00Z 60                          # hp.pkl
    python3 -I main2.py                                                 # res.pkl
    python3 -I <this directory>/signals.py <a tree of the repository>   # signals.json
    python3 -I <this directory>/predict.py                              # predict-output.txt

`ph.jsonl` is the `Phase` lines of `/diagram/.git/l7r-events/*.jsonl` whose `t0` is 2026-12-17T19:00Z or later (22,469 lines,
32 MB, so not kept here). This run used the coordinating session's own `hp.pkl` and `res.pkl`.
