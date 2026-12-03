# Feature report - 469-flaky-red-tests

Written by `make feature-report F=469` from 1130 events (2026-12-01T14:34 to 2026-12-03T00:12 UTC), 22 commits, the run log and the spec.

## Where the time went

| category | time | share |
|---|---|---|
| idle (over an hour) | 28 h 49 min | - |
| thinking | 4 h 37 min | 96% |
| spec-kit step | 10 min | 3% |
| other tool | 3 min | 1% |
| dispatching: other subagent | 0 min | 0% |

The session's own time above; its 519 subagent tool call(s) (of 554) are counted apart (0 by the subagent transcripts, 519 by the hook's `by`, 0 by the agents' windows - an estimate; plan D30). The subagents' own work: 16 run(s), 2 h 53 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

| task | total | model | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | spec-kit step | tools | background run | plan review | claims check | record/modal checks | glyph check | arbiter | other subagent | waiting on work | the GM | the GM away | idle | another feature |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| T08 | 14 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 12 |
| T01 | 9 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 7 |
| T03 | 9 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 7 |
| T04 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T05 | 220 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 214 |
| T09 | 157 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 146 |
| T10 | 76 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 4 | 5 | 0 | 0 | 0 | 63 |
| T11 | 24 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 21 |
| T12 | 8 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 |
| T13 | 879 | 10 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 866 |
| T14 | 271 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 270 |
| T06 | 33 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 30 |
| T07 | 223 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 3 | 0 | 0 | 0 | 216 |
| T02 | 48 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 40 |
| T15 | 47 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 40 |
| all | 2018 | 34 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 10 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 31 | 8 | 0 | 0 | 0 | 1932 |

| task | agents | agent minutes | k tokens in | k tokens out | k advisor in | k advisor out | refused landings | plan re-rounds | by kind (count) |
|---|---|---|---|---|---|---|---|---|---|
| T08 | 1 | 13 | 2806.5 | 21.0 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T01 | 1 | 9 | 2707.0 | 10.2 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T03 | 1 | 7 | 2491.7 | 17.4 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T04 | 1 | 4 | 1797.8 | 8.1 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T05 | 1 | 6 | 3148.3 | 16.9 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T09 | 1 | 13 | 4985.8 | 29.4 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T10 | 2 | 13 | 4043.6 | 22.3 | 0.0 | 0.0 | 0 | 0 | general-purpose 2 |
| T11 | 1 | 16 | 3751.8 | 22.4 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T12 | 1 | 4 | 1171.7 | 8.4 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T13 | 1 | 8 | 2433.7 | 12.8 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T14 | 1 | 29 | 3313.2 | 17.0 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T06 | 1 | 2 | 830.6 | 6.7 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T07 | 1 | 4 | 942.8 | 5.3 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T02 | 1 | 35 | 6972.5 | 30.3 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T15 | 1 | 11 | 3463.7 | 18.8 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| all | 16 | 173 | 44860.8 | 246.9 | 0.0 | 0.0 | 0 | 0 | |

the critical path: 2018 min of wall clock; beside it, the agents' own minutes summed: 173 min over 16 agents, 44860.8k tokens in and 246.9k out (0 with no count), the advisor's own 0.0k in and 0.0k out beside them (0 with no count); rework: 0 refused landings, 0 plan re-rounds (feature 451 T10, D7)

booked by: carried 2011 min, named 7 min (feature 385 T89: the task a call names, else the last named, else the mark)

the waits between turns on work, by what held them: a background shell 0 min, an agent 31 min, a monitor alone 0 min, none 8 min (feature 451 T09)

| task | runs | minutes | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | spec-kit step | other | in the background |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| T08 | 35 | 9.0 | 2.6 | 4.5 | 1.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.8 | 0.0 |
| T01 | 29 | 6.1 | 0.3 | 0.4 | 0.3 | 3.4 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.7 | 0.0 |
| T03 | 28 | 3.6 | 0.6 | 1.7 | 0.6 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.7 | 0.0 |
| T04 | 24 | 2.0 | 0.1 | 0.9 | 0.6 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.4 | 0.0 |
| T05 | 32 | 2.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 2.0 | 0.0 |
| T09 | 40 | 10.6 | 0.4 | 0.0 | 2.9 | 0.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 6.8 | 3.8 |
| T10 | 45 | 8.0 | 0.0 | 1.2 | 1.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 5.9 | 0.0 |
| T11 | 41 | 17.5 | 0.0 | 1.0 | 6.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 9.4 | 8.1 |
| T12 | 15 | 2.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 2.1 | 0.4 |
| T13 | 22 | 5.4 | 0.2 | 2.3 | 1.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.8 | 2.2 |
| T14 | 35 | 39.4 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 39.4 | 17.8 |
| T06 | 9 | 0.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.3 | 0.0 |
| T07 | 13 | 2.3 | 0.1 | 0.7 | 0.4 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.1 | 0.0 |
| T02 | 57 | 49.8 | 5.0 | 8.2 | 14.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 21.9 | 30.4 |
| T15 | 31 | 7.3 | 0.3 | 4.8 | 1.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.2 | 2.1 |
| - | 18 | 13.6 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 9.9 | 3.7 | 0.0 |
| all | 474 | 179.1 | 9.5 | 25.8 | 30.5 | 3.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 10.0 | 99.3 | 64.9 |

runs: 474 Bash calls of every session and agent (17 in the background, 0 open at the window's end), booked by their `make` target through the guard's table (feature 451 T08); machine minutes, which overlap, never the wall clock; 13 refused before running; phases tied to no run: 13 (18.2 min)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| make builder-tree-release | 1 min |
| make builder-brief | 1 min |
| make queue-add | 1 min |
| make builder-tree | 0 min |
| make task-withdraw | 0 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| general-purpose | 16 | findings 16 |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| - | - | - |

## Process signals

- gates: none recorded
- spec rounds: none recorded
- plan reviews BLOCKED: 0 recorded in commits, 0 returned
- reversals (A -> B -> A): 0
- check dispatches 0 over 805 changed lines: cascade ratio 0.00
- tasks ticked: 14 of 15
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 14 (0.000) tagged of 14 tasks ticked; untagged `[bugfix]` lines naming a commit: 3; unclassified: 0 (all three counted: 3 of 14 (0.214, about 1 in 4.7))

## Tripwires (FR-010) - what fired, or would have

- none

This report took 59.5 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
