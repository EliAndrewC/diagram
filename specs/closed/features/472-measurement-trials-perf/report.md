# Feature report - 472-measurement-trials-perf

Written by `make feature-report F=472` from 4095 events (2026-12-01T14:45 to 2026-12-04T11:03 UTC), 51 commits, the run log and the spec.

## Where the time went

| category | time | share |
|---|---|---|
| idle (over an hour) | 56 h 03 min | - |
| thinking | 12 h 02 min | 98% |
| other tool | 12 min | 2% |
| spec-kit step | 1 min | 0% |
| dispatching: other subagent | 0 min | 0% |

The session's own time above; its 1950 subagent tool call(s) (of 2033) are counted apart (0 by the subagent transcripts, 1950 by the hook's `by`, 0 by the agents' windows - an estimate; plan D30). The subagents' own work: 38 run(s), 8 h 58 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

| task | total | model | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | spec-kit step | tools | background run | plan review | claims check | record/modal checks | glyph check | arbiter | other subagent | waiting on work | the GM | the GM away | idle | another feature |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| T08 | 342 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 340 |
| T09 | 17 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 17 |
| T12 | 2 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 |
| T10 | 258 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 12 | 0 | 0 | 0 | 0 | 240 |
| T02 | 26 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 20 |
| T01 | 4 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 2 |
| T14 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T03 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T04 | 27 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 20 |
| T20 | 2 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T05 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 |
| T21 | 124 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 7 | 0 | 0 | 0 | 0 | 114 |
| T06 | 5 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 2 |
| T07 | 15 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 13 |
| T22 | 26 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 21 |
| T23 | 178 | 9 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 9 | 5 | 0 | 0 | 0 | 152 |
| T29 | 41 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 33 |
| T13 | 97 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 2 | 0 | 0 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 88 |
| T33 | 45 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 42 |
| T32 | 812 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 809 |
| T17 | 39 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 33 |
| T30 | 9 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 4 |
| T11 | 185 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 184 |
| T18 | 12 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 6 | 0 | 0 | 0 | 0 | 3 |
| T31 | 41 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 0 | 0 | 38 |
| T19 | 74 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 9 | 0 | 1 | 0 | 0 | 59 |
| T34 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T36 | 422 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 421 |
| T28 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T16 | 115 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 12 | 0 | 0 | 0 | 0 | 101 |
| T25 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 |
| T35 | 815 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 813 |
| T37 | 343 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 341 |
| T38 | 4 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 |
| T39 | 15 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 15 |
| - | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T24 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T26 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T15 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 468:T51 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 468:T53 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| all | 4102 | 62 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 7 | 3 | 0 | 0 | 0 | 0 | 0 | 88 | 8 | 3 | 0 | 0 | 3927 |

| task | agents | agent minutes | k tokens in | k tokens out | k advisor in | k advisor out | refused landings | plan re-rounds | by kind (count) |
|---|---|---|---|---|---|---|---|---|---|
| T08 | 1 | 24 | 9061.2 | 41.2 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T09 | 1 | 16 | 7513.7 | 32.1 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T12 | 1 | 21 | 7914.0 | 38.7 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T10 | 1 | 12 | 1866.5 | 11.3 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T02 | 1 | 26 | 3047.2 | 15.6 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T01 | 2 | 29 | 13103.7 | 77.0 | 0.0 | 0.0 | 0 | 0 | general-purpose 2 |
| T14 | 1 | 4 | 2050.6 | 11.2 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T03 | 1 | 14 | 4080.5 | 22.3 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T04 | 2 | 11 | 6139.0 | 37.4 | 0.0 | 0.0 | 0 | 0 | general-purpose 2 |
| T20 | 1 | 3 | 1330.4 | 7.8 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T05 | 1 | 7 | 2198.6 | 25.6 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T21 | 2 | 52 | 11047.1 | 47.1 | 0.0 | 0.0 | 0 | 0 | general-purpose 2 |
| T06 | 1 | 4 | 1848.1 | 14.8 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T07 | 1 | 8 | 4382.2 | 28.7 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T22 | 1 | 9 | 3914.8 | 36.2 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T23 | 2 | 46 | 16307.8 | 91.7 | 0.0 | 0.0 | 0 | 0 | general-purpose 2 |
| T29 | 1 | 39 | 6492.3 | 25.8 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T13 | 1 | 20 | 6823.5 | 38.0 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T33 | 1 | 7 | 1685.6 | 8.5 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T17 | 1 | 5 | 2163.9 | 13.5 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T30 | 1 | 9 | 3650.5 | 15.1 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T11 | 1 | 7 | 4299.5 | 23.3 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T18 | 1 | 7 | 2020.4 | 9.3 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T31 | 1 | 19 | 4908.3 | 23.7 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T19 | 1 | 7 | 2031.6 | 12.5 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T34 | 1 | 7 | 3891.4 | 22.4 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T36 | 1 | 5 | 849.6 | 3.6 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T28 | 1 | 11 | 3214.6 | 19.5 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T16 | 1 | 21 | 6568.3 | 39.5 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T25 | 1 | 7 | 3906.2 | 32.0 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T35 | 1 | 12 | 4643.4 | 23.8 | 0.0 | 0.0 | 1 | 0 | general-purpose 1 |
| T37 | 1 | 9 | 2599.1 | 13.6 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T38 | 1 | 2 | 653.5 | 5.3 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T39 | 1 | 15 | 4688.2 | 17.8 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T24 | 2 | 29 | 8938.7 | 54.8 | 0.0 | 0.0 | 0 | 0 | general-purpose 2 |
| T26 | 3 | 108 | 24533.2 | 106.6 | 0.0 | 0.0 | 1 | 0 | general-purpose 3 |
| T15 | 1 | 11 | 3392.5 | 25.0 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| 468:T51 | 0 | 0 | - | - | - | - | 1 | 0 |  |
| 468:T53 | 0 | 0 | - | - | - | - | 1 | 0 |  |
| all | 44 | 643 | 197759.7 | 1072.4 | 0.0 | 0.0 | 2 | 0 | |

the critical path: 4102 min of wall clock; beside it, the agents' own minutes summed: 643 min over 44 agents, 197759.7k tokens in and 1072.4k out (0 with no count), the advisor's own 0.0k in and 0.0k out beside them (0 with no count); rework: 2 refused landings, 0 plan re-rounds (feature 451 T10, D7)

booked by: carried 4090 min, named 8 min, the mark 4 min (feature 385 T89: the task a call names, else the last named, else the mark)

the waits between turns on work, by what held them: a background shell 4 min, an agent 87 min, a monitor alone 0 min, none 8 min (feature 451 T09)

| task | runs | minutes | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | spec-kit step | other | in the background |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| T08 | 74 | 15.8 | 2.4 | 8.4 | 3.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 1.9 | 3.2 |
| T09 | 56 | 13.0 | 0.0 | 4.1 | 4.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 4.6 | 3.4 |
| T12 | 58 | 22.5 | 0.2 | 3.4 | 9.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 9.7 | 11.4 |
| T10 | 23 | 13.0 | 0.0 | 2.1 | 1.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 4.1 | 0.0 | 5.2 | 6.2 |
| T02 | 31 | 41.2 | 0.7 | 5.0 | 4.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 31.4 | 18.7 |
| T01 | 98 | 17.8 | 0.0 | 1.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.6 | 0.1 | 15.0 | 7.6 |
| T14 | 20 | 2.0 | 0.2 | 0.6 | 0.4 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.8 | 0.0 |
| T03 | 36 | 20.8 | 0.1 | 0.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 6.0 | 0.1 | 14.3 | 11.2 |
| T04 | 55 | 5.3 | 0.0 | 0.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.1 | 0.0 | 3.9 | 1.1 |
| T20 | 21 | 1.1 | 0.0 | 0.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.3 | 0.0 |
| T05 | 26 | 2.5 | 0.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 1.8 | 0.0 |
| T21 | 96 | 85.1 | 0.7 | 8.0 | 0.4 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 76.0 | 46.0 |
| T06 | 21 | 0.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.9 | 0.0 |
| T07 | 45 | 2.2 | 0.0 | 1.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.9 | 0.0 |
| T22 | 35 | 2.8 | 0.6 | 1.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.2 | 0.0 |
| T23 | 119 | 28.8 | 2.4 | 11.2 | 4.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 10.7 | 4.8 |
| T29 | 51 | 60.8 | 0.2 | 8.2 | 2.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 50.5 | 27.7 |
| T13 | 52 | 13.3 | 0.6 | 8.8 | 2.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 1.5 | 0.0 |
| T33 | 21 | 4.6 | 0.3 | 1.8 | 1.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.6 | 0.0 |
| T17 | 25 | 2.4 | 0.0 | 0.4 | 0.4 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.7 | 0.0 |
| T30 | 27 | 5.1 | 0.1 | 1.8 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 2.8 | 0.0 | 0.3 | 0.0 |
| T11 | 33 | 2.4 | 0.5 | 1.2 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.7 | 0.0 |
| T18 | 23 | 5.3 | 0.1 | 0.7 | 2.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.9 | 0.7 |
| T31 | 34 | 15.2 | 0.4 | 8.4 | 2.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 3.5 | 3.9 |
| T19 | 19 | 4.3 | 0.0 | 0.9 | 1.6 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.7 | 2.6 |
| T34 | 36 | 3.3 | 0.0 | 1.0 | 0.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.6 | 0.7 | 0.0 |
| T36 | 9 | 4.2 | 0.1 | 0.4 | 0.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 3.5 | 3.1 |
| T28 | 35 | 6.7 | 0.0 | 1.8 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 4.8 | 0.0 |
| T16 | 43 | 14.2 | 0.3 | 9.9 | 1.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 2.3 | 2.3 |
| T25 | 35 | 1.2 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.0 | 0.0 |
| T35 | 42 | 10.6 | 0.2 | 5.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 2.1 | 0.0 | 3.3 | 3.2 |
| T37 | 22 | 6.2 | 1.3 | 2.3 | 2.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.5 | 0.0 |
| T38 | 8 | 0.8 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.6 | 0.0 |
| T39 | 38 | 16.5 | 6.8 | 3.3 | 0.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 6.1 | 8.2 |
| - | 43 | 104.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 3.4 | 100.9 | 91.7 |
| T24 | 78 | 28.6 | 2.0 | 8.5 | 4.6 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 13.5 | 10.6 |
| T26 | 186 | 156.4 | 11.5 | 35.8 | 13.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.5 | 95.4 | 85.7 |
| T15 | 32 | 6.3 | 0.5 | 1.2 | 0.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.9 | 0.1 | 1.8 | 0.0 |
| all | 1706 | 747.5 | 33.0 | 149.0 | 64.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 19.6 | 5.8 | 475.3 | 353.2 |

runs: 1706 Bash calls of every session and agent (55 in the background, 0 open at the window's end), booked by their `make` target through the guard's table (feature 451 T08); machine minutes, which overlap, never the wall clock; 45 refused before running; phases tied to no run: 605 (209.0 min)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| make builder-brief | 7 min |
| make guard-messages | 2 min |
| make owed-done | 1 min |
| make task-tag | 1 min |
| make builder-tree-release | 0 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| general-purpose | 40 | findings 44 |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| - | - | - |

## Process signals

- gates: green 1, red 3
- spec rounds: none recorded
- plan reviews BLOCKED: 0 recorded in commits, 0 returned
- reversals (A -> B -> A): 1 - facts.rs 14:59
- check dispatches 0 over 14347 changed lines: cascade ratio 0.00
- tasks ticked: 37 of 38
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 37 (0.000) tagged of 37 tasks ticked; untagged `[bugfix]` lines naming a commit: 0; unclassified: 1 (all three counted: 1 of 37 (0.027, about 1 in 37.0))

## Tripwires (FR-010) - what fired, or would have

- 14:59 reversal:/diagram/.clones/diagram-backlog-t269/rust/guard/shared/src/builder_queue/facts.rs
- 14:31 red-gate
- 16:08 red-gate

This report took 13.5 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
