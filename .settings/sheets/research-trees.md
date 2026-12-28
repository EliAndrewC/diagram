# `research-trees`: the research places

Load this file when: you set `research-trees`, or judge a value of it.

| figure | part | command | counts from |
|---|---|---|---|
| tasks landed an hour, in all | judged by | `make tasks-landed SINCE=<from> UNTIL=<to>` | 2 an hour (GUESS) |
| compiled tasks landed an hour | judged by | `make tasks-landed SINCE=<from> UNTIL=<to>` | 2 an hour (GUESS) |
| documentation tasks landed an hour | judged by | `make tasks-landed SINCE=<from> UNTIL=<to>` | 2 an hour (GUESS) |
| research tasks landed an hour | judged by | `make tasks-landed SINCE=<from> UNTIL=<to>` | 2 an hour (GUESS) |
| middle minutes of a compiled task, take to hand-in | judged by | `make tasks-landed SINCE=<from> UNTIL=<to>` | 20% (GUESS) |
| price of a finished task, in thousands of tokens weighed by price | must not get worse | `make tasks-landed SINCE=<from> UNTIL=<to>` | 20% (GUESS) |
| reds of a hundred handed in: put out of promotion for a red | must not get worse | `make tasks-landed SINCE=<from> UNTIL=<to>` | 5 (GUESS) |
| what the research trees take: GiB a tree and of them all, cores in use | explains | `make sampler-report SINCE=<from> UNTIL=<to>`, its lines by kind of tree, for hours since 529 T10 landed | not measured |
| anonymous memory, memory stall and kills | explains | `make sampler-report SINCE=<from> UNTIL=<to>` | not measured |
| processor stall and load against the cores | explains | `make sampler-report SINCE=<from> UNTIL=<to>` | not measured |
| waits on the disk, its "io full avg60" and "io full avg300" | explains | `make sampler-report SINCE=<from> UNTIL=<to>` | not measured |
| hand-in to `develop`, and `develop` to `main` | explains | `make tier-counts SINCE=<from> UNTIL=<to>` | not measured |

How the seven are read together, and what a kind put first changes: [CLAUDE.md](CLAUDE.md), "How a value is judged".

The research tasks counted are the sessions that the lane's runner started on a named task. One started by hand is in no log: add it by hand,
and say so. The price of a session is read from the transcripts of its tree.

**What it takes from compiled work**: not measured until samples taken since 529 T10 cover hours with research in them; F529.T16 writes it here then. A session compiles
nothing, as a documentation builder does, so the processor is the first to look at (GUESS, from `builders-light.md`). One archive search holds
about 1.3 GB while it runs (`make tiers`, the row of the archive searches), which a documentation builder does not.

## Span

Look after: 4 hours (GUESS), taken by itself; seldom long enough to be sure.

By turns of two hours, the first half hour of each left out as a warm-up (GUESS), while research tasks wait. How many is not known: in the
week to 2026-12-26 a log counts them for a few hours alone. For the tasks they may squeeze, `make how-sure MATTERS=2 FIGURE=compiled`: 7 turns
for 2 an hour, and `MATTERS=20% FIGURE=minutes`: 46 turns.

## Other settings that do affect a trial of it

None is shown by a past trial. The one move below was looked at, and `builders`, `builders-light` and `compiler-places` stood still over its
hours.

## Past trials

Which still stand, asked before another trial: `make settled SET=research-trees TO=<value>` ([CLAUDE.md](CLAUDE.md), "Before a trial").

Since 529 T11: `make trials SET=research-trees`. Before it, by hand:

9 since 2026-12-24, when it became a setting; no value has been tried to see how it goes. One move was made for another reason:

| from (UTC) | value | first | what else was set | before | after | word |
|---|---|---|---|---|---|---|
| 2026-12-25T01:41 | 9 to 1 | none: a fault, the runner starting finished trees in a loop | nothing | 8.7, 6.5, 2.2; 37.2 | 18.7, 10.3, 4.5; 38.9 | all BETTER, compiled BETTER by a hair (+0.0 to +7.6); no trial of the places |

Rates are tasks an hour: all, compiled, documentation; then the middle minutes of a compiled task. The fault itself was the load.
