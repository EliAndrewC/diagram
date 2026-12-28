# How much of tasks' unchanged libraries does the shared compiler cache serve? (S1811)

2026-12-27. **Answer**: 78%: 5,407 of the 6,928 libraries tasks' builds asked it for in the 24 hours after promotion's first fill. The line for taking it out
was 19% or less, so it stays and its trial is closed. The slowest tenth of promotion's runs did not grow with the fill: 10.7 minutes before, 10.5 after.

## The day

2026-12-26T17:43:05Z, the end of promotion's first `shared-fill` line, to 2026-12-27T17:43:05Z. All builders' trees, every make target but promotion's `check-tier`.

| | lines | that asked | hits | misses | served |
|---|---|---|---|---|---|
| tasks' builds | 1,129 | 440 | 5,407 | 1,521 | **78%** |
| the same without the five that asked most | 1,124 | 435 | 5,138 | 1,436 | 78% |
| promotion's own, left out of the verdict | 168 | 125 | 1,918 | 3,814 | 33% |

By tree it was 46% to 95%; by six hours 78%, 84%, none asked (05:43Z to 11:43Z was all but idle), 66%. A task's changed crates are never asked for, so this is a
share of the unchanged ones, not of all it compiles.

## What promotion pays

- 67 fills, 236 minutes in all, median 46 s, the slowest tenth from 10.5 minutes, the longest 19.2 (the first ones, from nothing). Over the day's 247 tasks
  that is about 1 minute a task.
- They left 5,938 of 7,236 libraries standing (82%): for some hours 54 or 66 of 108. Why was not looked for.

| promotion's runs that compiled | runs | median | mean | slowest tenth from | sum |
|---|---|---|---|---|---|
| the 23.4 hours before S1947 | 177 | 2.8 min | 4.6 | 10.7 | 818 |
| this day, fill included | 135 | 1.9 min | 3.7 | 10.5 | 502 |
| this day, its fill taken off | 135 | 0.9 min | 2.0 | 4.9 | 266 |

Promotion reads the cache too, which is why it is no slower. S1947's limit was a slowest tenth longer by a half.

## Tasks' compile minutes by cause (S1516's split of the same day)

247 tasks, 1,664 minutes. S1516's day, before the fill, had the same number of tasks and 3,522 minutes.

| why it was built | S1516's share | this day | minutes |
|---|---|---|---|
| the task changed the crate | 61% | 53% | 890 |
| it is built on one the task changed | 17% | 25% | 418 |
| neither | 19% | 20% | 334 |
| a crate from outside | 3% | 1% | 22 |

"Neither" has not fallen as a share, but it is now two things, and its minutes halved (653 to 334):

| of the 334 minutes | minutes | share of all |
|---|---|---|
| served by the cache: the time taken to fetch it | 114 | 7% |
| compiled, a library `staging` had and `develop` not yet | 117 | 7% |
| compiled, a library `develop` had | 73 | **4%** |
| compiled, a crate's tests, which the cache is not filled with | 29 | 2% |

- **The 4% is what copying `develop`'s files could still have saved**, under the 10% at which S1516's decision reopens. 39 of its 73 minutes fell before 19:00Z, each
  tree's one rebuild after S1947. S2118, which mends another part, landed 16:31Z, an hour before the day's end.
- Compiled for crates it did not touch: 0.9 minutes a task, 0.0 at the median, against 2.6 and 1.4 on S1516's day (which knew no served crate).
- `moved-s`, which this task was also to read: S2120 has since recounted it, at 3.9 s a task over most of this day
  (`docs/process/TARGET_TIME_RATCHETED/history.md`), so it was not read again.

## How it was got

`python3 served.py /diagram/.git/l7r-events 2026-12-26T17:43:05Z 2026-12-27T17:43:05Z`; `python3 promotion.py /diagram/.git/l7r-events`;
`python3 split.py /diagram/.git 2026-12-26T17:43:05Z 2026-12-27T17:43:05Z <out.json>`. All read only.

**Not sure**: the minutes are of two different days of work on a loaded machine, so the halves are no measure of the cache alone; the counts of hits and
misses are. A build's minutes are shared over its crates by each one's own seconds. "`develop` had" goes by `develop`'s reflog and the text of the crate and
all below it, not by the cache's own key. The machine's sleep of 19:40Z on 2026-12-27 is outside the day.
