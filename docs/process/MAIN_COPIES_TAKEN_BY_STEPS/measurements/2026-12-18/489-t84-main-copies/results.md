# 489 T84: how many of the lane's main conflicts are copies of one change

Measured 2026-12-18 by 489 T84 over the lane log's 140 `take-main` lines from 2026-12-08 00:38Z to 2026-12-18 21:22Z.

## The short answer

- 31 takings of main stopped in conflict. 16 held copies: commits `staging` already held under another id. The other 15 held none.
- By git's merge alone, the copies caused 14 of the 16 whole and 2 in part.
- Taken by steps, the copies' side kept as `staging` has it, the built tool takes 13 of the 16 with no stop, lane-587's r624 among them.
- The 3 that still stop do so on commits main alone held: r420 a fix-up, r477 two ticks' archive parts, r606 a removed second plan stub.
- The 15 without copies stop as before. Most are a batch's fix-up, made on main over lines `staging` had edited since.

## The takings

| | stopped | taken clean |
|---|---|---|
| every commit of main's a copy | 3 | 0 |
| copies and main's own | 13 | 2 |
| no copy | 15 | 95 |
| no commit but merges | 0 | 12 |

A stop is one line a tip of main, so one cause can count twice: r476 and r477, and r505 and r506, are each one landing met at two tips.

## Method

- `classify.py` (its output `classify.txt`): main's commits the staging side lacked, each a copy where a commit of the staging side has the same author,
  author time and subject. The staging tip is the one the repair entry names, or the merge's first parent.
- `replay.py`: each taking merged again with git alone, once whole and once by steps, its objects written to a scratch directory. A stop is
  the copies' where the recorded file no longer conflicts by steps. It knows no carry rule, so its counts of git's own stops are higher than the log's.
- `replay_tool.py` (its output `replay_tool.txt`): the 31 stopped takings and the 2 clean ones with copies, taken again by the built
  `l7r-gate land --take-main` in a scratch clone with no remote, its lane and pool logs cut at each taking's moment.

An earlier form of the rule, which read any `eject` line as code gone from `staging`, took 8 of the 16.

## Not settled here

- Whether each tree taken by steps equals what its repair's builder committed was not compared, but for r624: its builder kept `staging`'s
  side for every path, as the steps do, beside its own plan files.
