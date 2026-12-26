# What research cost in blocking, before and after it ran in trees of its own (S1602, 2026-12-25)

The one point of feature 455 left open. It asked for `make task-time`'s blocking column for research, over a window before 501 T97
(landed 2026-12-22, 18:34 UTC, several research queues at once, each in a tree of its own) and one after it.

## The answer

**The column says 0.0 minutes on both days, and that zero is a default, not something seen.** The report counts a research session as
holding up a task only where the session's brief names that task on a `Blocks:` line. None of the 417 page-session lines in the event
logs, from 2026-11-22 to 2026-12-25, carries one, and only 1 of the 142 research-pass agents since 2026-11-22 does. So the column cannot
tell whether anything waited on research, before or after.

**What was seen is small.** The main session stood idle with nothing running but a page session for 0 minutes on the day before and 40.2
on the day after, 0.2% of that day's blocking minutes. That is not proof that it waited on the research. It also misses a task that waited
on a finding while other work went on.

**"Before" already ran beside the build in time.** On the November day the page sessions ran one after another in the tree the build
itself used (`diagram-backlog`) while other work went on. By 2026-12-23 they ran in 11 trees of their own, up to nine at once.

## The two days

Both are 00:00 to 24:00 UTC. Rows marked (B) block; (P) runs beside the work or overlaps. The two are never added.

| | before, 2026-11-24 | after, 2026-12-23 |
|---|---|---|
| (B) research and page sessions, as booked | 0.0 min, by default | 0.0 min, by default |
| (B) all the tasks' side | 1,191.3 min | 21,839.5 min |
| (not booked to a task) session idle beside a page session alone | 0 min | 40.2 min |
| (P) research and page sessions | 395.2 min | 10,051.7 min |
| (P) all the tasks' side | 2,643.6 min | 57,353.7 min |
| research's share of the machine minutes | 14.9% | 17.5% |
| page-session phases, and trees they ran in | 47 in 1, the build's own | 107 in 11 of their own |
| most page sessions at once | 1 | 9 |
| tasks landed | 56 | 234 |

The 417 count each phase once, on the day it began; the table's 47 and 107 count each phase that touched the day.

## How far it can be trusted

- **The parts beside a total found another way**: the page sessions' own lines add up to 371 minutes on 2026-11-24 and 8,886 on
  2026-12-23. The rest of the row, 24 and 1,166 minutes, is taken to be the research-pass agents (3 and 51 sent), and was not added up.
- **The days are not alike**: four times the tasks landed on the later day, with more builders. So a change in blocking between them
  could not be laid to 501 T97 even if the column had seen one.
- **One day a side.** Two more, 2026-11-23 and 2026-12-24, were planned; the first was stopped and the second not begun: with no brief naming a task on them either, the
  column could only say 0.0 again.
- **Not looked at**: tasks held in the queue for a research task to land, and page sessions that waited for a builder to leave the shared
  tree, which feature 455's spec also names. The report books only what a session or a builder waits on.

## What follows

Feature 455's point closes with "not known, and not knowable from these logs". Nothing about the research trees changes on it. To know
it from now on, a page brief has to say what it blocks, `none` included. Filed as S1720.

## The cost of the report itself

A day took 7.0 and 8.5 minutes on a busy machine, at 461 and 457 MB, with S128's change in. Before that change the same command was
stopped three times by the coordinating session: its build had taken 2.6 GB and had the machine out of memory.

## To get it again

`make task-time SINCE=2026-11-24T00:00:00Z UNTIL=2026-11-25T00:00:00Z`, and the same for 2026-12-23. The rows used are in
`windows.txt`. `phases.py` and `clues.py` here read the event logs and print `clues-and-phases.txt`.
