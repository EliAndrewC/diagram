# `compiler-places`: the compilers at once

Load this file when: you set `compiler-places`, or judge a value of it.

| figure | part | command | counts from |
|---|---|---|---|
| tasks landed an hour, in all | judged by | `make tasks-landed SINCE=<from> UNTIL=<to>` | 2 an hour (GUESS) |
| compiled tasks landed an hour | judged by | `make tasks-landed SINCE=<from> UNTIL=<to>` | 2 an hour (GUESS) |
| documentation tasks landed an hour | judged by | `make tasks-landed SINCE=<from> UNTIL=<to>` | 2 an hour (GUESS) |
| research tasks landed an hour | judged by | `make tasks-landed SINCE=<from> UNTIL=<to>` | 2 an hour (GUESS) |
| middle minutes of a compiled task, take to hand-in | judged by | `make tasks-landed SINCE=<from> UNTIL=<to>` | 20% (GUESS) |
| price of a finished task, in thousands of tokens weighed by price | must not get worse | `make tasks-landed SINCE=<from> UNTIL=<to>` | 20% (GUESS) |
| reds of a hundred handed in: put out of promotion for a red | must not get worse | `make tasks-landed SINCE=<from> UNTIL=<to>` | 5 (GUESS) |
| minutes waited for a first compiler place, its slot-wait minutes a tree-hour | explains | `make sampler-report SINCE=<from> UNTIL=<to>` | not measured |
| minutes a started build had no further place to take, at most | explains | `make sampler-report SINCE=<from> UNTIL=<to>`, for hours since 529 T10 landed | not measured |
| anonymous memory, memory stall and kills | explains | `make sampler-report SINCE=<from> UNTIL=<to>` | not measured |
| processor stall and load against the cores | explains | `make sampler-report SINCE=<from> UNTIL=<to>` | not measured |
| waits on the disk, its "io full avg60" and "io full avg300" | explains | `make sampler-report SINCE=<from> UNTIL=<to>` | not measured |
| compile minutes, and the minutes work was blocked on a compile or a place | explains | `make measure-compare A=<before> B=<after>` | not measured |
| hand-in to `develop`, and `develop` to `main` | explains | `make tier-counts SINCE=<from> UNTIL=<to>` | not measured |

Read too, before a value is kept: how many builders waited over 4.5 minutes between two calls, since a builder's prompt cache lives 5 minutes
and all it holds is paid for again after such a wait. `life.py` in `docs/process/AGENT_SHARED_PROMPT_IN_FILE/measurements/2026-12-28/builders-cache-life/` counts them:
2 of 91 with 6 builders, 8 of 48 with 12, 84 of 254 in the slow hours of 2026-12-28. Past one in four the cache goes back to an hour, or the builders down.

How the seven are read together, and what a kind put first changes: [CLAUDE.md](CLAUDE.md), "How a value is judged".

Compile minutes and waiting minutes are read together: a place more turns waiting into compiling, and past what the processor carries each
compile grows by as much as the wait falls.

## Span

Look after: 4 hours (GUESS), taken by itself; seldom long enough to be sure.

By turns of two hours, the first half hour of each left out as a warm-up (GUESS): 7 turns a side show 2 compiled tasks an hour, 22 show 1, 22 show 2 in
all and 46 a fifth of a compiled task's minutes. One run cannot, however long up to 48 hours. Ask again before a trial: `make how-sure MATTERS=2 FIGURE=compiled`. A build already running keeps the
count it began with.

## Other settings that do affect a trial of it

- `builders`: it sets how many ask for a place. At 8 places the wait was 33 minutes an hour with 8 builders and 138 with 12 (2026-12-25).
- `builders-light`: at 25 of them the processor stall stood at 52% of the time (2026-12-25), and it is the processor that bounds the places.

Looked at and left off: `research-trees`, which has no trial that shows it. `critical-places`, `short-places` and `build-wide` share out the
same places and were never moved in a trial.

## Past trials

Which still stand, asked before another trial: `make settled SET=compiler-places TO=<value>` ([CLAUDE.md](CLAUDE.md), "Before a trial").

Since 529 T11: `make trials SET=compiler-places`. Before it, by hand:

Rates are tasks an hour: all, compiled, documentation; then the middle minutes of a compiled task.

| from (UTC) | value | first | what else was set | before | after | word |
|---|---|---|---|---|---|---|
| 2026-12-21 | 12, with 8 builders | not said | not read | not taken | compiles took about twice as long, load 44 | none; taken back |
| 2026-12-24T00:22 | 8 to 10 | not said | `builders` 6 to 9, in three sets | 8.6, 6.5, 2.1; 35.6 | 11.0, 8.9, 2.1; 47.8 | CANNOT TELL, a possible squeeze by the minutes, and no trial of the places alone |
| 2026-12-24T04:12 to 15:48 | 10 to 2 and back to 8, twelve sets | not said | `builders`, seven sets | not taken | not taken | none; each was set on memory or the disk |
| 2026-12-26T05:00 | 8 to 10, with 12 builders | none | nothing | 17.4, 12.9, 4.5; 43.0 | 14.2, 11.1, 3.1; 36.2 | CANNOT TELL, on each; 10 kept |

In the last the wait for a place fell by 88 minutes an hour and compile time rose by 66, and the processor stall went from 19% to 28% of the
time: the processor is the nearer limit from there. The trials before 2026-12-21: `docs/process/audits/build-slot/`.
