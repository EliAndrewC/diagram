# Who held promotion's two compiler places (S1716, 2026-12-25)

Read 2026-12-25 about 21:40Z from the slots' marks (`holds.jsonl`), the `Phase` lines and the tool build's log, by `day.py` beside this
(window 2026-12-24T21:16Z to 2026-12-25T21:36Z, its default; `day.py <from> <to>` reads another).

## check-4029

- 21:13:38Z: develop's tool refresh, a critical build, starts on place 0. The batch before had started on place 0 at 21:09:11Z.
- 21:16:10Z to 21:16:53Z: three builders' builds and check-4029's ask for a first place, check-4029's last. No build but a short one, on the
  place past the count, is given one until 21:21:11Z.
- 21:21:11.9Z: check-4029 starts on place 1, having waited 258 s, and three builds start on places 4, 5 and 6 within 0.6 s of it.
- So the refresh held the places it had grown by, 1 among them, to its end. The growth itself is written nowhere; the four starts at once
  as it ended are what shows it, and the code let a critical build grow by every place.
- It was no lent place left out: no ordinary build was marked on place 1. Nor was it the shared compile cache, installed as the wait ended.

## The day

| the promotion checks' waits for a place | waits | minutes |
|---|---|---|
| all | 90 | 83.0 |
| a tool refresh running for some of it | 74 | 72.6 |
| none running | 16 | 10.4 |
| the last mark on place 0 a critical build's, on place 1 another tree's | 55 | 45.2 |

- 24 waited 60 s or more, 558 s at the longest. The last row overlaps the others. A mark says who started on a place, not that it still held it, so
  the row is the most a lent place 1 can account for. The look of 2026-12-27 counts that row again.
- 89 refreshes ran, 469 minutes with their own waits.

## What the rule costs

The most places a refresh grew by, and the minutes of those refreshes: 0 to 3, 303 minutes; 4 to 6, 95; all seven, 50.1. One that had
all eight now has seven: at the worst, all its time compiling at full width, it takes a seventh longer, about 7 minutes a day (reckoned, not measured).
