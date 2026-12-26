# The coordinating session's own commands in a row, and its two rates by day (S1780, 2026-12-25)

Load this file when: you are moving `coordinator-by-hand`, `coordinator-wakes-hour` or `coordinator-commands-hour`, or measuring again
what the refusal past the first of them did.

**A small share of the session's work is long rows of its own commands, and they are hunts and mends.** On 2026-12-25 30 of its 429 rows
went past 8 commands, and those 30 held 27% of all its commands. On 2026-12-19 and 12-20, two ordinary days, 2 and 7 rows did.

## Rows

A row is what the refusal counts: messages that read, edit or run a Bash command with no `make` target in it, one after another. A message
of the GM's or another session's, a wake by the watchdog, an agent's end or a timer, and a hand-over end it; the end of a command of its own
does not. `rows.py` counted them from the session's transcripts; `rows.txt` is its table.

| day | rows | commands | rows past 8 | their share of the commands | commands past the 8th |
|---|---|---|---|---|---|
| 12-18 | 146 | 449 | 7 | 23% | 47 |
| 12-19 | 211 | 471 | 2 | 4% | 5 |
| 12-20 | 207 | 519 | 7 | 13% | 14 |
| 12-21 | 153 | 677 | 16 | 35% | 111 |
| 12-22 | 259 | 938 | 24 | 31% | 102 |
| 12-23 | 369 | 1,380 | 30 | 28% | 144 |
| 12-24 | 409 | 1,540 | 38 | 31% | 170 |
| 12-25 | 429 | 1,366 | 30 | 27% | 132 |

16 of the rows past 8 of 12-24 and 12-25 were drawn at random, counted there call by call, and up to 7 commands of each read by one
reader, the task's builder. ROUGHLY 12 were hunts or mends, the others a round of checks or work the GM had just asked for. So about one
refusal in four may meet work that is rightly the session's, which is what the escape is for.

## Why 8

At 8 the refusal meets 2 to 7 rows a day of 12-18 to 12-20 and 16 to 38 a day after. At 6 it would meet 7 to 17 and 28 to 65, more of
them short looks. At 12 it would reach 51 of 12-25's commands in place of 132. The number is a choice among these, not a limit found.

## The two rates

From `/diagram/.git/l7r-reports/chattiness-2026-12-25.md`, the turns the GM did not start and the tool calls, each an hour at work:

| days | turns an hour | commands an hour |
|---|---|---|
| 12-12 to 12-22 | 5.2 to 10.6 | 25 to 75 |
| 12-23 | 19.4 | 124 |
| 12-24 | 25.1 | 115 |
| 12-25, to 7:25 PM ET | 22.8 | 89 |

The lines, 12 and 80, stand just above the first span. They say that a day is unlike those days, not that it is wrong: on 12-25 the session
landed 455 tasks, against 39 to 161 a day to 12-22, and was woken once a landed task, the fewest of the 14 days. That is why the
task a day files asks first whether its number is wrong at all.

## Not measured

- Whether the work is done as well by a builder as by the session itself.
- How many builders the hand-overs will take.
