# `builders`: the builders at once

Load this file when: you set `builders`, or judge a value of it.

| figure | part | command | counts from |
|---|---|---|---|
| tasks landed an hour, in all | judged by | `make tasks-landed SINCE=<from> UNTIL=<to>` | 2 an hour (GUESS) |
| compiled tasks landed an hour | judged by | `make tasks-landed SINCE=<from> UNTIL=<to>` | 2 an hour (GUESS) |
| documentation tasks landed an hour | judged by | `make tasks-landed SINCE=<from> UNTIL=<to>` | 2 an hour (GUESS) |
| research tasks landed an hour | judged by | `make tasks-landed SINCE=<from> UNTIL=<to>` | 2 an hour (GUESS) |
| middle minutes of a compiled task, take to hand-in | judged by | `make tasks-landed SINCE=<from> UNTIL=<to>` | 20% (GUESS) |
| price of a finished task, in thousands of tokens weighed by price | must not get worse | `make tasks-landed SINCE=<from> UNTIL=<to>` | 20% (GUESS) |
| reds of a hundred handed in: put out of promotion for a red | must not get worse | `make tasks-landed SINCE=<from> UNTIL=<to>` | 5 (GUESS) |
| anonymous memory, memory stall and kills | explains | `make sampler-report SINCE=<from> UNTIL=<to>` | not measured |
| processor stall and load against the cores | explains | `make sampler-report SINCE=<from> UNTIL=<to>` | not measured |
| waits on the disk, its "io full avg60" and "io full avg300" | explains | `make sampler-report SINCE=<from> UNTIL=<to>` | not measured |
| minutes waited for a first compiler place, its slot-wait minutes a tree-hour | explains | `make sampler-report SINCE=<from> UNTIL=<to>` | not measured |
| minutes a started build had no further place to take, at most | explains | `make sampler-report SINCE=<from> UNTIL=<to>`, for hours since 529 T10 landed | not measured |
| hand-in to `develop`, and `develop` to `main` | explains | `make tier-counts SINCE=<from> UNTIL=<to>` | not measured |
| builders' trees held against the count, the `held` column | explains | `make sampler-report SINCE=<from> UNTIL=<to>` | not measured |

Read too, before a value is kept: how many builders waited over 4.5 minutes between two calls, since a builder's prompt cache lives 5 minutes
and all it holds is paid for again after such a wait. `life.py` in `docs/process/AGENT_SHARED_PROMPT_IN_FILE/measurements/2026-12-28/builders-cache-life/` counts them:
2 of 91 with 6 builders, 8 of 48 with 12, 84 of 254 in the slow hours of 2026-12-28. Past one in four the cache goes back to an hour, or the builders down.

How the seven are read together, and what a kind put first changes: [CLAUDE.md](CLAUDE.md), "How a value is judged".

A longer wait for a compiler place is no fault of the count by itself: a builder past the places reads and writes while another compiles
(RN-252). A longer middle task takes no count back by itself either, but it is told, as a squeeze or a possible one. A count that is never reached while tasks wait has not been tried.

## Span

Look after: 4 hours (GUESS), taken by itself; seldom long enough to be sure.

By turns of two hours, the first half hour of each left out as a warm-up (GUESS): 22 turns a side show 2 an hour in all, 7 show 2
compiled tasks an hour and 22 show 1, and 46 show a fifth of a compiled task's minutes. One run cannot show any of them, however long up to 48
hours: with two hours a side the minutes show a difference of 60 and no less. Ask again before a trial: `make how-sure MATTERS=2`, with
`FIGURE=compiled`, and `MATTERS=20% FIGURE=minutes`.

## Other settings that do affect a trial of it

- `compiler-places`: it sets how many of the builders compile and how many wait. On 2026-12-26, at 12 builders, two places more took the wait
  for one from 158 to 70 minutes an hour.
- `builders-light`: documentation tasks use the same processor, and count in the total. On 2026-12-25 the processor stall went from 29% to 52%
  of the time as their places went from 9 to 25.

Looked at and left off: `research-trees`, whose one move showed no more processor or memory for the builders than the evening explains.

## Past trials

Which still stand, asked before another trial: `make settled SET=builders TO=<value>` ([CLAUDE.md](CLAUDE.md), "Before a trial").

Since 529 T11: `make trials SET=builders`. Before it, by hand:

No trial before 2026-12-25 said which kind was put first. Rates are tasks an hour: all, compiled, documentation; then the middle minutes of a compiled task.

| from (UTC) | value | first | what else was set | before | after | word |
|---|---|---|---|---|---|---|
| 2026-12-17T23:17 | 5 to 6 | not said | not read | all 3.6 | all 3.9 | CANNOT TELL; split not taken |
| 2026-12-21T15:28 | 6 to 8 | not said | not read | all 6.8 | all 6.6 | CANNOT TELL; split not taken |
| 2026-12-22T19:51 | 8 to 9 | not said | not read | all 4.5 | all 6.3 | CANNOT TELL; split not taken |
| 2026-12-26T02:29 | 8 to 12 | none | `builders-light` to 14 and back within a minute | 18.5, 17.0, 1.5; 19.2 | 18.8, 13.9, 4.8; 43.0 | CANNOT TELL, on each; a possible squeeze, by compiled tasks and by the minutes |
| 2026-12-26T05:30 to 13:30, by turns, two a side | 8 against 12 | none | nothing | 12.0, 11.2, 0.8; 24.6 | 14.0, 11.2, 2.8; 40.3 | CANNOT TELL, on each; a possible squeeze, by the minutes; 12 kept |
| 2026-12-28T18:20 and 19:59, an hour each | 6 against 12 | tokens | 7 places in both; power cap, battery and low effort moved (`docs/process/MEASURED_MAX_BUILDERS/measurements/2026-12-28/s2505-six-and-twelve/results.md`) | 18.9, 13.4, 5.5; 18.0 | 22.8, 19.7, 3.1; 25.6 | not asked of `make how-sure`; 6 kept while tokens are short |

At 12 a compiled task's middle time was longer in both trials, and as many or nearly as many landed. The count moved about 45 times from
2026-11-29 to 2026-12-26; no figures were taken of the others, but for memory: the reasons are in `docs/process/MEASURED_MAX_BUILDERS/history.md`
and the commits.
