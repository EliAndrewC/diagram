# Checks cut while waiting for a compile place (502 T47, 2026-12-23)

Load this file when: you think a builder's check loses its place when its call is cut, or you are judging the order waiters are served in.

**The answer.** `scripts/gates/last-run.sh` already carries a cut check on, its wait with it. Of 773 calls cut while their check waited,
658 were followed by a call that joined the same run, and at most 26 (4,748 s of waiting shown, over two days) can have lost a wait.
There is no back of the queue to go to: waiters are not served in the order they came. That is what makes a few waits very long.

Window: 2026-12-21T13:00Z to 12-23T13:00Z. Source: every session transcript changed since its start (3,380 files, 11.5 GB), and the event log.

## The case the task names

502 T34, tree b2, 2026-12-22 (its transcript; the log the task line names is gone):

- From 19:24:55Z to 19:49:39Z every call followed one run, pid 3799824. Its wait lines went on counting across the cuts: 120 s, 300 s, 481 s, 541 s.
- The run before it (pid 2998309) gave way at 19:24:55Z because the builder had edited a test file at 19:24:38Z.
- Its last step was not cut by a call. At 19:49:30Z the coordinating session killed the waiting `l7r-rust test --dependents` on purpose
  and started the same check at critical priority. The builder saw `Terminated` and could not tell why.
- So the quick finish was the critical priority and the greens already kept, not the longer call.

## How the calls ended

`calls.py`, then `cuts.py`: 7,176 calls of a wrapped target in the pool trees, 354 sessions.

| target | calls | 160 s or more | cut, the run goes on | cut with a wait as the last line shown |
|---|---|---|---|---|
| builder-checks | 2,825 | 1,992 | 1,974 | 563 |
| builder-done | 2,267 | 1,706 | 1,566 | 1 |
| rust-test | 1,033 | 497 | 550 | 200 |
| decide | 637 | 117 | 52 | 6 |
| process-refs | 202 | 40 | 21 | 1 |
| plan-delta | 177 | 17 | 5 | 0 |
| crate-checks | 35 | 27 | 9 | 2 |

The next ask after the 773 waiting cuts:

| it found | calls |
|---|---|
| the same run, by its pid | 658 |
| an end to read | 50 |
| another run, the same words | 29 |
| it was asked in other words | 25 |
| never asked again | 11 |

The 29 (`why.py`): in 22 a command between the two calls may have written to the tree, in 1 a file was edited, 1 was a green asked once more, 1 stood
on greens the first run had kept, and 4 showed no write. In the event log
3 of those 4 first runs went on working after the cut; the fourth cannot be told, since two calls ran in its tree at once. That leaves 26.

Separately, 47 calls of any length were ended by make's own `Terminated` with no run carried on. Six are later than 500 T89 (15:17Z on 2026-12-22), which
closed the script-file gap: two in a tree outside the pool (`mem26`), two of one workflow's agent in light4, one a `task-add`, which is not
wrapped, and one run stopped by hand. The first four calls' output shows no stand-in
`make`; the two in `mem26` were waiting, about 120 s each.

## What the waits are

`spread.py`, the builder trees' `slot-wait` lines: 2,382 waits, 314,870 s, median 24 s. 378 of them ran past 170 s, longer than any one such call,
which only a run that outlives its call can book.

| wait | waits | seconds | later-come waits of other trees that ended first: median, most | passed at least once |
|---|---|---|---|---|
| under 60 s | 1,601 | 24,937 | 0, 4 | 9% |
| 60 to 170 s | 403 | 41,042 | 0, 6 | 41% |
| 170 to 600 s | 261 | 81,082 | 1, 19 | 69% |
| 600 to 1,800 s | 93 | 96,177 | 4, 48 | 82% |
| over 1,800 s | 24 | 71,632 | 13, 32 | 96% |

The longest was 5,540 s. Serving waiters in arrival order would shorten the longest waits and lengthen others; it takes nothing off the total.

## What it does not show

- 773 is a floor: a call that filtered its output, or whose last line was not a wait, is not in it.
- The 22 were told by the shape of the command between, not read one by one.
- Some waits passed by a later one were passed by right (a critical build, a one-crate build in the short lane). They are not told apart here.

## Run again

`python3 calls.py <from UTC> <to UTC> calls.jsonl` (about 7 minutes), then in the same directory `python3 cuts.py calls.jsonl` and
`python3 why.py`; and `python3 spread.py <from UTC> <to UTC>`.

The lever filed: arrival order among waiters of one rank, 511 T81.
