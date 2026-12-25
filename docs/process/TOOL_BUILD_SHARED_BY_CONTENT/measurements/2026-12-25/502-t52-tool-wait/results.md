# The lane's wait for its tools, a day after its refresh gives way (502 T52, 2026-12-25)

Load this file when: you ask what 502 T38 did to promotion's wait for its tools, or how long the lane stands between two snapshots.

**The answer.** No wait behind a refresh of a commit `develop` had left was found after the landing. The wait from a promotion to the next snapshot
did not get shorter: its median went from 34.5 s to 44.5 s. Three tool waits still ran past 400 s, each for a build of the very commit
wanted. Those ended when promotion stopped waiting for builds at all: since 2026-12-24T20:00Z no `rebuilt` line passed 0.9 s.

Windows: the day to 2026-12-22T20:00Z (before); 24 h from 502 T38 reaching `develop`, 2026-12-23T16:52:49Z (the day after); from there to
2026-12-25T13:30Z (the rest). Source: `/diagram/.git/l7r-lane/lane.jsonl`, the correctness tier's lines, and `~/.cache/l7r-tools/build.log`.
`waits.sh <from> <to>` and `gaps.sh <from> <to>` print every figure of the two tables; p90 is the nearest rank. The before row gives the task line's own figures again.

| promoted to next snapshot | waits | median | p90 | most | over 300 s |
|---|---|---|---|---|---|
| before | 48 | 34.5 s | 239 s | 2,107 s | 3 |
| the day after | 102 | 44.5 s | 254 s | 698 s | 10 |
| the rest, 20.6 h | 53 | 56 s | 263 s | 2,143 s | 5 |

| `rebuilt` lines | lines | median | p90 | most | over 300 s |
|---|---|---|---|---|---|
| before | 113 | 0.1 s | 4.9 s | 981.9 s | 1 |
| the day after | 202 | 0.15 s | 5.2 s | 536.8 s | 1 |
| the rest | 76 | 0.1 s | 0.7 s | 659.4 s | 2 |

A promotion followed by another before any snapshot is left out: 4 in the day after, 2 in the rest.

## The three long rebuilds

| `rebuilt` | seconds | what `build.log` and the lock lines show |
|---|---|---|
| 2026-12-24T04:56:22Z | 536.8 | no lock wait logged; the build of b81e664e90, the commit just promoted, began as the query did |
| 2026-12-24T18:30:06Z | 659.4 | 652 s on the tools' lock, held by a refresh of ad7bafb3db, the commit just promoted, begun 9 s before the query |
| 2026-12-24T19:45:56Z | 413.2 | 403 s on the tools' lock, held by a refresh of f9e7e4b36c, the commit just promoted, begun 13 s before the query |

502 T38's falsifier reads "a `rebuilt` line of over 300 s whose `build.log` shows another refresh holding the lock for most of it". By its words the
second and the third meet it. They are not the fault it was written for: the holder was building what the runner wanted, which the rule
lets go on, and cutting it would only have lost time. The rule stands, and the falsifier now says the holder builds another commit.

## The lock lines and the refreshes that gave way

- The day after: 19 `lock-wait` lines, 17 of them on a pool tree's `guard.lock`, one on the pool's turn, one on the store's lock of a tool key (924 s).
- The rest: 59, of them 56 on a pool tree's `guard.lock`, two on the tools' lock (the table above) and one on the store's lock.
- `gave way` lines of `build.log`: 20 in all. Of `develop`'s refreshes 5 (3 in the day after): 4 to a newer tip and 1 to a lane step that waited.
  The other 15 are `staging`'s builds (516 T54), all in the day after.

## What the wait is made of now

- In 4 waits of the day after and 2 of the rest the tier was still testing the same snapshot, having promoted a part of it. Before there was
  none. Without them: 98 waits, median 43 s, p90 179 s, most 599 s; then 51, median 55 s, p90 152 s, most 717 s.
- The runner starts again when its tool moves. From its `stop` line to its `start` line took 3,245 s over the 98 waits, against 862.6 s of
  rebuilds, and 7 s in all the day before. The most in one wait was 578 s. Nothing in the log says what it waited for. Since
  2026-12-24T20:00Z the most is 103 s.
- One wait of 591 s (2026-12-24T01:38:31Z) ended 50 s after two lock waits of 924 s did. Whether promotion itself was the waiter is not logged.

## The bounds

- A wait counts everything between the two lines, so a lane with nothing staged reads as one. The before day's most, 2,107 s, holds no `rebuilt`
  second at all.
- Other changes to the lane landed in these windows, with other numbers of builders, so no difference of the medians is 502 T38's alone.
- `lock-wait` lines did not exist before 502 T38, so they have no before.
