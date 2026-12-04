# Feature report - 471-measurement-reporting-tools

Written by `make feature-report F=471` from 2659 events (2026-12-01T20:07 to 2026-12-04T07:12 UTC), 28 commits, the run log and the spec.

## Where the time went

| category | time | share |
|---|---|---|
| idle (over an hour) | 52 h 18 min | - |
| thinking | 6 h 42 min | 91% |
| other tool | 25 min | 6% |
| waiting: a background run | 15 min | 3% |
| review | 0 min | 0% |
| spec-kit step | 0 min | 0% |
| dispatching: other subagent | 0 min | 0% |
| dispatching: spec review | 0 min | 0% |

The session's own time above; its 1230 subagent tool call(s) (of 1305) are counted apart (0 by the subagent transcripts, 1230 by the hook's `by`, 0 by the agents' windows - an estimate; plan D30). The subagents' own work: 27 run(s), 6 h 43 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

| task | total | model | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | spec-kit step | tools | background run | plan review | claims check | record/modal checks | glyph check | arbiter | other subagent | waiting on work | the GM | the GM away | idle | another feature |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 44 | 11 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 17 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 15 | 0 | 0 | 0 | 0 |
| T14 | 296 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 8 | 0 | 0 | 0 | 0 | 282 |
| T01 | 355 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 10 | 0 | 0 | 0 | 0 | 344 |
| T05 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T12 | 2 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 |
| T13 | 24 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 8 | 0 | 0 | 0 | 0 | 13 |
| T06 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T15 | 20 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 17 |
| T07 | 15 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 9 | 0 | 0 | 0 | 0 | 3 |
| T18 | 17 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 12 |
| T10 | 10 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 |
| T20 | 7 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 0 |
| T22 | 175 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 173 |
| T11 | 250 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 247 |
| T16 | 523 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 8 | 0 | 0 | 0 | 0 | 512 |
| T24 | 200 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 0 | 194 |
| T17 | 46 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 0 | 42 |
| T19 | 24 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 17 |
| T23 | 515 | 8 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 504 |
| T25 | 954 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 952 |
| T26 | 112 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 109 |
| T02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 470:T76 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| all | 3589 | 53 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 23 | 0 | 0 | 0 | 0 | 0 | 0 | 66 | 15 | 0 | 8 | 0 | 3422 |

| task | agents | agent minutes | k tokens in | k tokens out | k advisor in | k advisor out | refused landings | plan re-rounds | by kind (count) |
|---|---|---|---|---|---|---|---|---|---|
| - | 4 | 17 | 4659.4 | 47.4 | 197.0 | 43.7 | 0 | 0 | spec-fidelity 4 |
| T14 | 1 | 19 | 14051.0 | 56.6 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T01 | 1 | 26 | 6742.5 | 29.9 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T05 | 1 | 13 | 3872.9 | 12.4 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T12 | 1 | 5 | 1459.4 | 8.8 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T13 | 1 | 11 | 2636.6 | 17.7 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T06 | 1 | 14 | 1999.4 | 10.2 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T15 | 1 | 24 | 17607.3 | 62.2 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T07 | 2 | 37 | 11800.2 | 64.4 | 0.0 | 0.0 | 0 | 0 | general-purpose 2 |
| T18 | 1 | 22 | 8227.0 | 50.0 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T10 | 1 | 10 | 3827.4 | 15.2 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T20 | 1 | 26 | 4193.2 | 20.6 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T22 | 1 | 26 | 7186.0 | 28.7 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T11 | 1 | 12 | 2476.8 | 17.9 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T16 | 1 | 13 | 4267.5 | 23.1 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T24 | 3 | 30 | 6704.8 | 29.8 | 0.0 | 0.0 | 3 | 0 | general-purpose 3 |
| T17 | 1 | 16 | 8083.3 | 31.9 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T19 | 1 | 7 | 1585.8 | 9.3 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T23 | 1 | 30 | 8769.0 | 43.9 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T25 | 1 | 15 | 7310.2 | 34.0 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T26 | 1 | 19 | 7773.5 | 36.3 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T02 | 1 | 20 | 10234.2 | 43.2 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| 470:T76 | 0 | 0 | - | - | - | - | 2 | 0 |  |
| all | 28 | 412 | 145467.3 | 693.7 | 197.0 | 43.7 | 3 | 0 | |

the critical path: 3589 min of wall clock; beside it, the agents' own minutes summed: 412 min over 28 agents, 145467.3k tokens in and 693.7k out (0 with no count), the advisor's own 197.0k in and 43.7k out beside them (0 with no count); rework: 3 refused landings, 0 plan re-rounds (feature 451 T10, D7)

booked by: carried 3540 min, the mark 44 min, named 5 min (feature 385 T89: the task a call names, else the last named, else the mark)

the waits between turns on work, by what held them: a background shell 0 min, an agent 66 min, a monitor alone 0 min, none 15 min (feature 451 T09)

| task | runs | minutes | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | spec-kit step | other | in the background |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 95 | 25.7 | 0.3 | 0.1 | 0.4 | 0.0 | 0.0 | 0.0 | 0.0 | 0.4 | 0.0 | 0.2 | 24.2 | 0.0 |
| T14 | 80 | 14.8 | 0.2 | 4.8 | 7.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.0 | 0.0 | 1.2 | 9.0 |
| T01 | 46 | 22.6 | 0.7 | 6.8 | 5.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 9.3 | 2.6 |
| T05 | 33 | 12.2 | 3.2 | 3.9 | 2.8 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 2.4 | 7.3 |
| T12 | 20 | 3.4 | 0.2 | 2.3 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.7 | 0.0 |
| T13 | 23 | 7.4 | 0.2 | 4.3 | 1.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.1 | 2.5 |
| T06 | 23 | 18.5 | 0.6 | 5.6 | 7.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 5.0 | 8.5 |
| T15 | 88 | 12.2 | 0.5 | 6.8 | 2.6 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 2.1 | 2.5 |
| T07 | 98 | 26.0 | 3.5 | 11.2 | 4.8 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 6.4 | 8.7 |
| T18 | 50 | 21.4 | 0.4 | 5.3 | 6.8 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 8.8 | 12.5 |
| T10 | 35 | 7.8 | 0.3 | 5.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 2.6 | 3.9 |
| T20 | 43 | 27.4 | 2.8 | 9.3 | 7.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 7.9 | 9.0 |
| T22 | 63 | 33.3 | 2.9 | 8.7 | 4.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 16.9 | 20.5 |
| T11 | 29 | 10.1 | 0.5 | 3.0 | 3.4 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 3.2 | 4.5 |
| T16 | 37 | 8.2 | 0.3 | 5.3 | 0.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.8 | 0.0 |
| T24 | 75 | 32.9 | 1.0 | 7.0 | 8.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 16.9 | 17.5 |
| T17 | 64 | 14.3 | 0.5 | 5.1 | 3.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 5.5 | 7.4 |
| T19 | 16 | 5.3 | 0.2 | 4.3 | 0.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.5 | 0.0 |
| T23 | 56 | 21.4 | 0.8 | 10.5 | 5.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 5.0 | 0.0 |
| T25 | 55 | 8.9 | 0.6 | 6.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 2.2 | 0.0 |
| T26 | 53 | 10.5 | 0.3 | 4.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 6.0 | 2.2 |
| T02 | 64 | 11.8 | 0.3 | 6.8 | 1.6 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 2.9 | 4.0 |
| all | 1146 | 356.1 | 20.3 | 126.4 | 74.4 | 0.0 | 0.0 | 0.0 | 0.0 | 0.4 | 1.0 | 1.0 | 132.6 | 122.7 |

runs: 1146 Bash calls of every session and agent (48 in the background, 0 open at the window's end), booked by their `make` target through the guard's table (feature 451 T08); machine minutes, which overlap, never the wall clock; 21 refused before running; phases tied to no run: 273 (102.0 min)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| make builder-brief | 7 min |
| make tier-review | 6 min |
| make builder-done | 0 min |
| make builder-tree-release | 0 min |
| Bash | 0 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| general-purpose | 23 | findings 25 |
| spec-fidelity | 4 | clean 1, findings 2 |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| - | - | - |

## Process signals

- gates: red 1
- spec rounds: none recorded
- plan reviews BLOCKED: 0 recorded in commits, 0 returned
- reversals (A -> B -> A): 0
- check dispatches 0 over 8584 changed lines: cascade ratio 0.00
- tasks ticked: 25 of 26
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 25 (0.000) tagged of 25 tasks ticked; untagged `[bugfix]` lines naming a commit: 0; unclassified: 0 (all three counted: 0 of 25 (0.000))

## Tripwires (FR-010) - what fired, or would have

- none

## What each check cost, per changed line (8584 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| spec-fidelity | 4 | 17 min | 4659k | 47.4k | 0.000 | 0.5k |

This report took 25.1 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
