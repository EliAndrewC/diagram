# `builders-light`: the documentation places

Load this file when: you set `builders-light`, or judge a value of it.

| figure | part | command | counts from |
|---|---|---|---|
| tasks landed an hour, in all | judged by | `make tasks-landed SINCE=<from> UNTIL=<to>` | 2 an hour (GUESS) |
| compiled tasks landed an hour | judged by | `make tasks-landed SINCE=<from> UNTIL=<to>` | 2 an hour (GUESS) |
| documentation tasks landed an hour | judged by | `make tasks-landed SINCE=<from> UNTIL=<to>` | 2 an hour (GUESS) |
| research tasks landed an hour | judged by | `make tasks-landed SINCE=<from> UNTIL=<to>` | 2 an hour (GUESS) |
| middle minutes of a compiled task, take to hand-in | judged by | `make tasks-landed SINCE=<from> UNTIL=<to>` | 20% (GUESS) |
| price of a finished task, in thousands of tokens weighed by price | must not get worse | `make tasks-landed SINCE=<from> UNTIL=<to>` | 20% (GUESS) |
| reds of a hundred handed in: put out of promotion for a red | must not get worse | `make tasks-landed SINCE=<from> UNTIL=<to>` | 5 (GUESS) |
| what the documentation trees take: GiB a tree and of them all, cores in use | explains | `make sampler-report SINCE=<from> UNTIL=<to>`, its lines by kind of tree, for hours since 529 T10 landed | not measured |
| anonymous memory, memory stall and kills | explains | `make sampler-report SINCE=<from> UNTIL=<to>` | not measured |
| processor stall and load against the cores | explains | `make sampler-report SINCE=<from> UNTIL=<to>` | not measured |
| waits on the disk, its "io full avg60" and "io full avg300" | explains | `make sampler-report SINCE=<from> UNTIL=<to>` | not measured |
| hand-in to `develop`, and `develop` to `main` | explains | `make tier-counts SINCE=<from> UNTIL=<to>` | not measured |

How the seven are read together, and what a kind put first changes: [CLAUDE.md](CLAUDE.md), "How a value is judged".

**What it takes from compiled work: the processor.** Memory does not limit it, by the hours at each count (observed 2026-12-26, method:
`places.py` beside the results below):

| places | hours | light trees with a process, middle / most | GiB of memory, middle / peak, of 10 | memory full stall | processor stall | load, middle |
|---|---|---|---|---|---|---|
| 9 | 6.0 | 1 / 9 | 4.4 / 8.1 | 1.9% | 29% | 42 |
| 25 | 0.5 | 11 / 21 | 4.9 / 6.2 | 2.9% | 52% | 84 |
| 15 | 5.5 | 8 / 15 | 4.0 / 7.3 | 1.9% | 42% | 58 |

A light tree at work uses 0.60 of a processor, of 22, and holds 0.09 GiB at the middle and 0.13 at the 90th percentile (observed 2026-12-26,
method: `docs/process/SETTING_CHANGED_WITHOUT_TASK/measurements/2026-12-26/529-t13-documentation-takes/results.md`; 10 tasks, 0.27 to 0.82 of a processor by task).
So ten more at work take about 6 processors, a quarter of the machine, and one or two GiB: reckoned, as no more than two were at work in
those hours. At 15 places 8 were at the middle, about 5 processors. Whether compiled tasks fell by it no hours show yet.

## Span

Look after: 4 hours (GUESS), taken by itself; seldom long enough to be sure.

By turns of two hours, the first half hour of each left out as a warm-up (GUESS): 22 turns a side show 2 an hour in all. A squeeze is asked by
`make how-sure MATTERS=2 FIGURE=compiled`, 7 turns for 2 an hour, and `MATTERS=20% FIGURE=minutes`, 46 turns. A gain as large as that of 2026-12-25 shows in one run of five hours.

## Other settings that do affect a trial of it

- `builders`: its tasks use the same processor. At 12 builders in place of 8 the load's middle went from 28 to 32 (2026-12-25).
- `compiler-places`: two more took the processor stall from 19% to 28% of the time (2026-12-26).

Looked at and left off: `research-trees`. Its sessions compile nothing too, but no past trial shows what they take.

## Past trials

Which still stand, asked before another trial: `make settled SET=builders-light TO=<value>` ([CLAUDE.md](CLAUDE.md), "Before a trial").

Since 529 T11: `make trials SET=builders-light`. Before it, by hand:

Rates are tasks an hour: all, compiled, documentation; then the middle minutes of a compiled task.

| from (UTC) | value | first | what else was set | before | after | word |
|---|---|---|---|---|---|---|
| 2026-12-25T04:47 | 9 to 17 | documentation | nothing | not taken | not taken | none: set again after 7 minutes |
| 2026-12-25T04:54 | 17 to 25 | documentation | nothing | not taken | 19.8, no split | none: 30 minutes; taken back for the load |
| 2026-12-25T05:24 | 9 to 15, the hours between left out | documentation | `research-trees` 9 to 1 at 01:41; the memory limit at 12 GiB for part of the night | 14.7, 8.9, 3.6; 36.9 | 37.1, 8.7, 28.4; 40.8 | all BETTER, documentation BETTER, compiled CANNOT TELL: no squeeze shown |

The last had many short documents waiting, so it shows what 15 places can do and not what they always do. On 2026-12-26 it went to 14 and
back within a minute, a trial of the command and not of the value.
