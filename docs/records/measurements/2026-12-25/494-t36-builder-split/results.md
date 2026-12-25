# Where a builder's wall time goes, before and after the faster compiles (494 T36)

2026-12-25. Question: the GM, 2026-12-17: "how soon do you think we should be able to see massively faster compile times, and thus ...
significantly faster builders". How does a builder's clock split, on 2026-12-16 and once the token pool, opt-level 0 and the pre-warm were
live (from 2026-12-17T12:30Z), and what is the next lever?

**Answer.** Builders did not get faster. A fix builder that compiles took 25.6 minutes at the median on 12-16, 40.5 in the day after the
change and 39.7 in the last day. Compiling and waiting for a compiler place were 34% of its clock, then 66%, and are 60% now. The model's
own turns are 8% now. The largest share, and the next lever, is the wait for a place: 32%.

## The split

Fix builders in a tree that compiles that handed in. Every minute here is one the builder waited on, or worked: each second of its clock
is booked once. The rows run by today's share. Medians of single rows do not add up to the median wall.

| | 12-16 (67): median min | share | from 12-17T12:30Z (36): median min | share | 12-24T08Z to 12-25T08Z (113): median min | share |
|---|---|---|---|---|---|---|
| wall | 25.6 | 100% | 40.5 | 100% | 39.7 | 100% |
| waiting for a place (slot, token) | 0.8 | 7% | 6.9 | 23% | 8.5 | 32% |
| compiling | 6.6 | 27% | 16.1 | 43% | 10.4 | 27% |
| checks, beside their builds and tests | 1.8 | 9% | 2.0 | 6% | 6.2 | 15% |
| the model's turns | 4.7 | 16% | 4.4 | 11% | 4.0 | 8% |
| hand-in, the tick in it | 3.0 | 11% | 0.4 | 2% | 2.7 | 7% |
| its own background runs and scripts | 0.0 | 8% | 0.2 | 2% | 0.0 | 5% |
| other tool calls | 1.0 | 5% | 1.0 | 3% | 1.1 | 4% |
| tests | 1.6 | 12% | 3.0 | 8% | 0.2 | 1% |
| review waits | 0.8 | 4% | 1.0 | 4% | 0.0 | 0% |

Compiles of a second or more: 10, 28 and 6 at the median; waits of a second or more: 2, 15.5 and 3. So a builder now compiles less
often than on 12-16, and pays more for each. The middle half of the walls ran 17 to 42, 22 to 69 and 28 to 67 minutes.

`output.txt` holds the same table for every builder launched (127, 71, 466) and for all that handed in (71, 41, 306). In the last day 277
of the 466 were in light trees, which compile nothing, so its medians there are not to be set beside the earlier days'.

## Why the wait is long

All pool trees (`b<n>`), waits taken out of the builds. Whether a builder waited on each is not measured here.

| | 12-16 | from 12-17T12:30Z | last day |
|---|---|---|---|
| waits of 1 s or more | 285 | 1,510 | 802 |
| their minutes | 224 | 927 | 3,404 |
| median, 90th percentile, s | 25, 122 | 12, 98 | 113, 699 |
| share of the minutes in waits over 5 min | 13% | 17% | 78% |
| test builds: count, minutes | 1,515, 668 | 2,518, 704 | 2,481, 2,552 |
| tool builds: count, minutes | 396, 275 | 317, 352 | 110, 354 |

- **The places are in use.** At 53% of the samples taken during a pool tree's wait 8 or more compilers ran (the setting is 8), and at 83%
  6 or more, which is all an ordinary build may take while the critical two are kept.
- **A few long builds hold them.** 158 of the 2,481 test builds ran over 5 minutes and took 1,337 of the 2,552 minutes (52%). 40 over 10
  minutes took 510.
- **Others share them.** Minutes of compiling: pool trees 2,918, the sessions' own named trees 1,855, the promotion's `check` tree 894, the
  coordinator's 576.
- **More places have no cores to run on.** Over 81 s at 13:55Z the machine was busy on 21.3 of 22 cores, 7.8 of them `rustc` and 4.6
  `l7r-gate`. One look, not a day.

## The levers, by share

| lever | what it could reach | where |
|---|---|---|
| the long test builds: find what makes them long and cut it | the wait (32%) and the compile (27%); how much is unknown until their causes are read | filed as S148 |
| `check process-idents`, inside `make builder-checks` | 882 minutes in the day over 2,500 runs, part of the 15%; median 14 s in a pool tree, 20 s in a light one | open as 502 T35, which has its figures from here |
| fewer or shorter model turns | 8% at most | not worth a task by this share |

## Method

- `split.py` reads each builder's transcript (first message `BUILDER-BRIEF`) and the event log's `Phase` lines of its tree. A second inside
  a tool call goes to a wait, a compile or a test where such a phase ran in that tree, in that order, else to the call's kind. A second in
  no call is a model turn; a gap over 10 minutes would be a stall, and there was none to speak of (0%).
- `split.tsv` holds a row a builder. `places-ph.py` writes the phases that `places-steps.py`, `places-who.py`, `places-idle.py` and
  `places-b.py` read. `cpu_by_program.py 80` is the look at the cores.

## Limits

- A build's phase can hold its own wait (1,908 of the last day's 3,243 wait minutes); it is booked once, as the wait. A compile that runs
  on fewer places than it could use is all booked as compiling: that wait is not logged apart.
- A hand-in is counted from its reply in the transcript, so builders whose reply went to a file are left out (127 launched and 71 counted
  on 12-16).
- The days differ in more than the compile change: the builder count, the load and the tasks. The change's own effect is not shown apart,
  only that builders were not faster after it. The dependents' check (`check`, 1,191 phases, 150 minutes) also ran in the second window alone.
