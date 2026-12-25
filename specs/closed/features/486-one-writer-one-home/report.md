# Feature report - 486-one-writer-one-home

Written by `make feature-report F=486` from 5969 events (2026-12-13T20:35 to 2026-12-25T21:21 UTC), 92 commits, the run log and the spec.

## Where the time went

| category | time | share |
|---|---|---|
| idle (over an hour) | 24 h 33 min | - |
| thinking | 12 h 53 min | 60% |
| other tool | 4 h 33 min | 21% |
| tests | 1 h 09 min | 5% |
| waiting: the GM | 56 min | 4% |
| waiting: a background run | 48 min | 4% |
| review | 20 min | 2% |
| waiting: spec-amend | 17 min | 1% |
| waiting: measure-reader | 10 min | 1% |
| waiting: spec-fidelity | 3 min | 0% |
| waiting: round-arbiter | 2 min | 0% |
| docs | 2 min | 0% |
| edit | 2 min | 0% |
| feature step | 2 min | 0% |
| dispatching: spec review | 0 min | 0% |
| dispatching: other subagent | 0 min | 0% |
| waiting: escalation-check | 0 min | 0% |
| writing the spec | 0 min | 0% |
| dispatching: round arbiter | 0 min | 0% |
| dispatching: claims check | 0 min | 0% |

The session's own time above; its 1109 subagent tool call(s) (of 2835) are counted apart (0 by the subagent transcripts, 1098 by the hook's `by`, 11 by the agents' windows - an estimate; plan D30). The subagents' own work: 90 run(s), 6 h 16 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

| task | total | model | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | feature step | tools | background run | plan review | claims check | record/modal checks | glyph check | arbiter | other subagent | waiting on work | the GM | the GM away | idle | another feature |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 1233 | 717 | 104 | 12 | 0 | 0 | 0 | 0 | 0 | 5 | 2 | 1 | 271 | 3 | 8 | 0 | 0 | 0 | 0 | 39 | 0 | 22 | 0 | 0 | 49 |
| T01 | 25 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 15 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 3 |
| T18 | 44 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 2 | 0 | 0 | 0 | 0 | 1 | 3 | 0 | 30 | 0 | 0 | 0 |
| T02 | 42 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 7 | 10 | 0 | 0 | 0 | 0 | 2 | 7 | 0 | 10 | 0 | 0 | 0 |
| T04 | 21 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 8 | 0 | 0 | 0 | 0 | 0 | 8 | 0 | 0 | 0 | 0 | 0 |
| T12 | 757 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 1 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 18 | 33 | 0 | 0 | 689 |
| T08 | 83 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 77 |
| T06 | 130 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 11 | 10 | 0 | 0 | 0 | 109 |
| T09 | 84 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 30 | 0 | 0 | 0 | 0 | 53 |
| T16 | 99 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 7 | 17 | 0 | 0 | 0 | 69 |
| T17 | 4160 | 8 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 24 | 0 | 4126 |
| T25 | 40 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 37 |
| T22 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T24 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T21 | 14 | 12 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T23 | 3 | 2 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T20 | 8 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T10 | 6 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T27 | 60 | 11 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 49 |
| T472 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T03 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T500 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T05 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T19 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T07 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T11 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T15 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T13 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T14 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T26 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| all | 6812 | 809 | 104 | 15 | 0 | 0 | 0 | 0 | 0 | 6 | 2 | 5 | 287 | 44 | 8 | 0 | 0 | 0 | 3 | 105 | 46 | 94 | 24 | 0 | 5260 |

| task | agents | agent minutes (overlap) | k tokens in | k tokens out | k advisor in | k advisor out | refused landings | plan re-rounds | by kind (count) |
|---|---|---|---|---|---|---|---|---|---|
| - | 43 | 186 | 29757.6 | 468.2 | 1105.9 | 174.4 | 4 | 0 | spec-cycle 10, spec-amend 10, spec-fidelity 7, measure-reader 6, spec-fidelity-verify 4, round-arbiter 4, escalation-check 1, decision-quiz-writer 1 |
| T01 | 1 | 1 | 82.3 | 6.2 | 0.0 | 0.0 | 0 | 0 | spec-fidelity 1 |
| T18 | 1 | 1 | 76.0 | 2.9 | 0.0 | 0.0 | 0 | 0 | spec-fidelity 1 |
| T02 | 3 | 14 | 919.8 | 30.2 | 59.0 | 13.5 | 0 | 0 | spec-fidelity 2, spec-cycle 1 |
| T04 | 1 | 1 | 80.2 | 5.3 | 0.0 | 0.0 | 0 | 0 | spec-fidelity 1 |
| T12 | 5 | 60 | 16188.5 | 98.2 | 64.8 | 14.5 | 0 | 0 | spec-fidelity 3, builder 2 |
| T08 | 1 | 1 | 76.1 | 3.6 | 0.0 | 0.0 | 0 | 0 | spec-fidelity 1 |
| T06 | 2 | 12 | 2596.9 | 22.9 | 0.0 | 0.0 | 0 | 0 | builder 1, spec-fidelity 1 |
| T09 | 5 | 43 | 20280.7 | 140.7 | 149.0 | 30.1 | 0 | 0 | spec-fidelity 4, builder 1 |
| T16 | 2 | 27 | 5039.1 | 29.1 | 28.2 | 7.1 | 0 | 0 | builder 1, spec-fidelity 1 |
| T17 | 3 | 15355 | 287.9 | 5.4 | 0.0 | 0.0 | 0 | 0 | spec-fidelity 2, builder 1 |
| T25 | 1 | 1 | 82.9 | 4.8 | 0.0 | 0.0 | 0 | 0 | spec-fidelity 1 |
| T22 | 1 | 3 | 103.8 | 4.2 | 0.0 | 0.0 | 0 | 0 | spec-fidelity 1 |
| T24 | 1 | 0 | 76.7 | 2.4 | 0.0 | 0.0 | 0 | 0 | spec-fidelity 1 |
| T21 | 1 | 1 | 82.0 | 4.0 | 0.0 | 0.0 | 0 | 0 | spec-fidelity 1 |
| T23 | 1 | 1 | 84.1 | 5.2 | 0.0 | 0.0 | 0 | 0 | spec-fidelity 1 |
| T20 | 2 | 3 | 210.3 | 8.0 | 49.8 | 11.0 | 0 | 0 | spec-fidelity 2 |
| T10 | 1 | 1 | 86.6 | 5.5 | 0.0 | 0.0 | 0 | 0 | spec-fidelity 1 |
| T472 | 1 | 1 | 136.3 | 4.5 | 0.0 | 0.0 | 0 | 0 | spec-fidelity 1 |
| T03 | 2 | 4 | 229.8 | 13.5 | 25.6 | 7.8 | 0 | 0 | spec-fidelity 2 |
| T500 | 1 | 1 | 99.3 | 2.6 | 0.0 | 0.0 | 0 | 0 | measure-reader 1 |
| T05 | 2 | 5 | 313.4 | 16.9 | 64.1 | 10.9 | 0 | 0 | spec-fidelity 2 |
| T19 | 1 | 0 | 71.6 | 2.5 | 0.0 | 0.0 | 0 | 0 | spec-fidelity 1 |
| T07 | 1 | 1 | 83.8 | 4.9 | 0.0 | 0.0 | 0 | 0 | spec-fidelity 1 |
| T11 | 3 | 8 | 377.3 | 31.8 | 50.4 | 15.6 | 0 | 0 | spec-fidelity 3 |
| T15 | 1 | 3 | 112.0 | 7.6 | 25.2 | 7.5 | 0 | 0 | spec-fidelity 1 |
| T13 | 1 | 2 | 137.2 | 6.4 | 25.9 | 4.5 | 0 | 0 | spec-fidelity 1 |
| T14 | 1 | 1 | 102.3 | 3.9 | 0.0 | 0.0 | 0 | 0 | spec-fidelity 1 |
| T26 | 1 | 1 | 76.1 | 3.0 | 0.0 | 0.0 | 0 | 0 | spec-fidelity 1 |
| all | 90 | 15734 | 77850.5 | 944.3 | 1647.9 | 297.1 | 4 | 0 | |

the critical path: 6812 min of wall clock; beside it, the agents' own minutes summed: 15734 min over 90 agents, 77850.5k tokens in and 944.3k out (1 with no count), the advisor's own 1647.9k in and 297.1k out beside them (1 with no count); rework: 4 refused landings, 0 plan re-rounds (feature 451 T10, D7)

booked by: carried 5568 min, the mark 1233 min, named 11 min (feature 385 T89: the task a call names, else the last named, else the mark)

the waits between turns on work, by what held them: a background shell 44 min, an agent 115 min, a monitor alone 0 min, none 46 min (feature 451 T09)

| task | runs | minutes | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | feature step | other | in the background |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 1821 | 810.0 | 71.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 3.5 | 2.9 | 3.0 | 728.8 | 454.4 |
| T01 | 5 | 0.7 | 0.0 | 0.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| T18 | 6 | 1.7 | 0.0 | 0.1 | 1.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.0 | 0.0 | 0.0 | 0.0 |
| T02 | 23 | 8.8 | 0.0 | 1.0 | 1.4 | 0.0 | 0.0 | 0.0 | 0.0 | 1.1 | 0.0 | 0.0 | 5.4 | 0.0 |
| T04 | 4 | 4.1 | 0.0 | 1.5 | 2.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 |
| T12 | 127 | 75.5 | 29.8 | 10.5 | 6.1 | 0.0 | 0.0 | 0.0 | 0.0 | 1.0 | 0.0 | 0.1 | 28.1 | 44.2 |
| T08 | 6 | 0.2 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| T06 | 34 | 10.8 | 1.2 | 5.9 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 3.5 | 5.5 |
| T09 | 93 | 17.8 | 2.7 | 4.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.0 | 0.0 | 11.0 | 0.0 |
| T16 | 49 | 35.5 | 16.4 | 3.4 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.1 | 15.6 | 23.4 |
| T17 | 9 | 7.5 | 0.0 | 1.8 | 4.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.3 | 0.0 | 0.0 | 0.8 | 0.0 |
| T25 | 6 | 1.4 | 0.0 | 0.2 | 1.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| T22 | 8 | 9.4 | 0.0 | 2.4 | 6.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.4 | 0.0 | 0.0 | 0.3 | 2.5 |
| T24 | 5 | 6.5 | 0.0 | 0.0 | 6.4 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| T21 | 5 | 6.0 | 0.0 | 3.7 | 2.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 3.7 |
| T23 | 6 | 5.9 | 0.0 | 0.9 | 4.8 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 |
| T20 | 11 | 0.6 | 0.0 | 0.0 | 0.4 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.0 | 0.0 | 0.0 | 0.0 |
| T10 | 4 | 1.0 | 0.0 | 0.2 | 0.8 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| T472 | 4 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| T03 | 10 | 2.4 | 0.0 | 2.0 | 0.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.0 | 0.0 | 0.0 | 0.0 |
| T500 | 9 | 0.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.5 | 0.0 |
| T05 | 10 | 0.7 | 0.0 | 0.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 |
| T19 | 5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| T07 | 6 | 1.0 | 0.0 | 0.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 |
| T11 | 12 | 0.6 | 0.0 | 0.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 |
| T15 | 5 | 0.3 | 0.0 | 0.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| T13 | 5 | 0.6 | 0.0 | 0.0 | 0.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 |
| T14 | 6 | 0.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 |
| T26 | 5 | 0.6 | 0.0 | 0.4 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 |
| T526 | 1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| all | 2300 | 1010.3 | 121.9 | 40.7 | 39.1 | 0.0 | 0.0 | 0.0 | 0.0 | 8.1 | 2.9 | 3.2 | 794.3 | 533.6 |

runs: 2300 Bash calls of every session and agent (61 in the background, 0 open at the window's end), booked by their `make` target through the guard's table (feature 451 T08); machine minutes, which overlap, never the wall clock; 109 refused before running; phases tied to no run: 1664 (595.0 min)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| make builder-checks | 2 h 28 min |
| Bash | 1 h 12 min |
| make builder-done | 14 min |
| make wait-reply | 11 min |
| make file-staged | 7 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| spec-fidelity | 48 | BLOCKED 9, CLEAR 33, FAITHFUL 1 |
| spec-cycle | 11 | FAITHFUL 5, findings 6 |
| spec-amend | 10 | CHANGES REQUIRED 1, FAITHFUL 4, findings 10 |
| measure-reader | 7 | findings 4 |
| builder | 6 | CLEAR 3, findings 3 |
| round-arbiter | 4 | findings 4 |
| escalation-check | 1 | findings 1 |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| - | - | - |

## Process signals

- gates: green 2
- spec rounds: none recorded
- plan reviews BLOCKED: 9 recorded in commits, 9 returned
- reversals (A -> B -> A): 2 - Makefile 22:53; rows_filed.rs 13:24
- check dispatches 0 over 19252 changed lines: cascade ratio 0.00
- tasks ticked: 26 of 26
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 26 (0.000) tagged of 26 tasks ticked; untagged `[bugfix]` lines naming a commit: 0; unclassified: 0 (all three counted: 0 of 26 (0.000))

## Tripwires (FR-010) - what fired, or would have

- 22:53 reversal:/diagram/.worktrees/b4/Makefile
- 13:24 reversal:/diagram/.worktrees/b1/rust/gate/crates/land/src/land/rows_filed.rs

## What each check cost, per changed line (19252 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| spec-fidelity | 43 | 1 h 17 min | 5393k | 313.7k | 0.002 | 0.3k |
| spec-fidelity-verify | 4 | 15 min | 2215k | 52.2k | 0.000 | 0.1k |
| escalation-check | 1 | 0 min | 13k | 1.6k | 0.000 | 0.0k |

This report took 44.1 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
