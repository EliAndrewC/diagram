# The staging check on a move of many files, by the program the checks run (S1956, 2026-12-26)

Load this file when: you are judging `CONFLICT_ASKED_BEFORE_COMPILE.silence_refused`, or asking why a check of a large move is slow.

**The answer.** On a move of 900 files or more the kept optimized program answers in 4 to 6 s at the middle, not in the 3 s S1924 aimed at. One ask
of 100 went past the 10 s limit, by 0.1 s. What sets the time is the processor: an ask uses 3 to 4 s of it and waits 2 to 3 s for its turn.
The build hardly matters, since most of the time is git's. S1924's one slow write (12.6 s) did not come back in 160 asks, so its cause stays unknown.

## What was asked

- The ask of `scripts/gates/meets-staging.sh`, without its limit, in S1924's two replays of feature 503's moves: T68's (1,860 files gone,
  550 edited, 119 new; it conflicts) and T67's (434 gone, 482 edited, 3 new; it does not).
- The kept program of develop `e3916e5024`, through its launcher as the check starts it, and S1924's unoptimized build, by turns.
- Warm: 30 rounds, 17:31Z to 17:42Z. Dropped: 20 rounds of the kept program alone, 17:42Z to 17:53Z, the tree's own files taken out of memory
  before each ask (asked of the system, not checked file by file).
- The load was 42 to 83 on 22 processors. A builder's compile waits for this answer.
- Left out: moves of other shapes, a quiet machine, and the few hundredths of a second the check's shell takes.

## The whole ask, in seconds

| move | build | files | asks | least | middle | most | past 3 s | past 10 s |
|---|---|---|---|---|---|---|---|---|
| T68 | optimized | warm | 30 | 1.6 | 5.0 | 10.1 | 25 | 1 |
| T68 | unoptimized | warm | 30 | 1.6 | 5.8 | 9.9 | 24 | 0 |
| T67 | optimized | warm | 30 | 1.4 | 4.2 | 6.8 | 21 | 0 |
| T67 | unoptimized | warm | 30 | 1.4 | 5.3 | 9.3 | 22 | 0 |
| T68 | optimized | dropped | 20 | 2.2 | 6.3 | 9.3 | 17 | 0 |
| T67 | optimized | dropped | 20 | 1.5 | 5.9 | 7.8 | 16 | 0 |

- Every ask of one move gave the same answer, byte for byte.
- `make how-sure`, a second named as what would matter: optimized against unoptimized is CANNOT TELL on both moves (T68 -0.8 s, from -2.1 to +0.6; T67
  -1.1 s, from -2.8 to +0.4).
- One past the limit in 100 may be anything from none to 5 in 100.
- Dropped and warm were not taken by turns, so their difference is no finding.

## Where the time goes (optimized, warm)

| move | processor used, middle | some work on the machine waited for a processor | some work waited for the disk |
|---|---|---|---|
| T68 | 3.7 | 2.5 | 0.1 |
| T67 | 3.3 | 2.1 | 0.2 |

- The two waits are the whole machine's (`/proc/pressure`), not the ask's own, and may overlap its work: they are not to be added.
- The whole ask follows the wait for a processor (correlation 0.89 and 0.95) and hardly the disk (0.27 and 0.05). The ask of 10.1 s: 3.9 s used,
  7.7 s of processor wait, 1.1 s of disk wait.
- The same work used 1.2 to 1.4 s of processor time in the quickest asks, so a busy machine also makes the work itself dearer. Why was not measured.
- By git call, at the middle. T68: the merge that finds moved files 1.4 s with its small companions, the two later diffs 0.7, `update-index` 0.4.
  T67: `update-index` 1.0 s, the merge 0.6, `git status` 0.6. An ask makes 44 and 30 git calls; 1.0 and 0.7 s pass outside them.
- The write took 4.8 s at most in the 100 optimized asks and 5.0 s in the 60 others.

## What it should take

About 0.4 s (GUESS): one reading of an index of 43,394 rows, one look at each file's time, 8.4 MB of changed files read, one merge of two trees. The quickest
asks took 3 to 4 times that, because each git call reads the index anew. The middle ones took 10 to 16 times: the same work at nearly three times
the processor time, and the waits.

## Since the program went live

The first kept program with S1924 was made at 16:34Z. In the transcripts written from then to 17:52Z no check went unanswered, and 5 conflicts were told
(b1, b4, b6 and b14 twice). A check that passes prints nothing, so how many were asked is not known.

## What was decided

- The limit and the program stay as they are.
- Turned down: the first three reads of the ask side by side. It would save 0.2 s at the middle and 0.6 s at most.
- What would change this: a builder's check unanswered in 10 s, the decision's own reopening test.

## To get it again

`python3 ask.py <rounds> <out.jsonl> warm|cold`, then `sum.py` and `calls.py` on what it wrote. It needs S1924's two replays, which the hourly sweep takes
after 3 days. `asks.tsv` holds each ask; the traces of single git calls, 1 MB, were not kept.
