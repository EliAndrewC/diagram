# Feature report - 483-process-ident-format

Written by `make feature-report F=483` from 615 events (2026-12-08T03:36 to 2026-12-08T10:49 UTC), 38 commits, the run log and the spec.

## Where the time went

| category | time | share |
|---|---|---|
| idle (over an hour) | 5 h 04 min | - |
| thinking | 1 h 54 min | 79% |
| waiting: the GM | 15 min | 10% |
| other tool | 14 min | 9% |
| waiting: escalation-check | 2 min | 1% |
| spec-kit step | 0 min | 0% |
| writing the spec | 0 min | 0% |
| review | 0 min | 0% |
| edit | 0 min | 0% |
| dispatching: other subagent | 0 min | 0% |

The session's own time above; its 253 subagent tool call(s) (of 298) are counted apart (0 by the subagent transcripts, 253 by the hook's `by`, 0 by the agents' windows - an estimate; plan D30). The subagents' own work: 7 run(s), 48 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

| task | total | model | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | spec-kit step | tools | background run | plan review | claims check | record/modal checks | glyph check | arbiter | other subagent | waiting on work | the GM | the GM away | idle | another feature |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 240 | 37 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 5 | 19 | 0 | 0 | 173 |
| T02 | 184 | 11 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 13 | 3 | 0 | 0 | 0 | 154 |
| T01 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 |
| T04 | 24 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 6 | 0 | 0 | 0 | 0 | 18 |
| T173 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T03 | 12 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 3 |
| 477:T166 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 484:T11 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 477:T168 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 477:T167 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 477:T169 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 477:T171 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 484:T12 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 477:T172 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| all | 466 | 53 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 10 | 0 | 0 | 0 | 0 | 0 | 0 | 27 | 7 | 19 | 0 | 0 | 348 |

| task | agents | agent minutes | k tokens in | k tokens out | k advisor in | k advisor out | refused landings | plan re-rounds | by kind (count) |
|---|---|---|---|---|---|---|---|---|---|
| - | 6 | 23 | 4344.7 | 71.6 | 307.2 | 36.3 | 0 | 0 | spec-amend 4, escalation-check 2 |
| T02 | 2 | 18 | 5275.8 | 50.8 | 0.0 | 0.0 | 6 | 0 | builder 2 |
| T01 | 1 | 12 | 3619.4 | 28.6 | 0.0 | 0.0 | 6 | 0 | builder 1 |
| T04 | 1 | 5 | 1503.3 | 13.9 | 0.0 | 0.0 | 10 | 0 | builder 1 |
| T03 | 1 | 12 | 6297.1 | 44.2 | 0.0 | 0.0 | 0 | 0 | builder 1 |
| 477:T166 | 0 | 0 | - | - | - | - | 7 | 0 |  |
| 484:T11 | 0 | 0 | - | - | - | - | 6 | 0 |  |
| 477:T168 | 0 | 0 | - | - | - | - | 6 | 0 |  |
| 477:T167 | 0 | 0 | - | - | - | - | 6 | 0 |  |
| 477:T169 | 0 | 0 | - | - | - | - | 6 | 0 |  |
| 477:T171 | 0 | 0 | - | - | - | - | 6 | 0 |  |
| 484:T12 | 0 | 0 | - | - | - | - | 4 | 0 |  |
| 477:T172 | 0 | 0 | - | - | - | - | 1 | 0 |  |
| all | 11 | 70 | 21040.3 | 209.1 | 307.2 | 36.3 | 10 | 0 | |

the critical path: 466 min of wall clock; beside it, the agents' own minutes summed: 70 min over 11 agents, 21040.3k tokens in and 209.1k out (0 with no count), the advisor's own 307.2k in and 36.3k out beside them (0 with no count); rework: 10 refused landings, 0 plan re-rounds (feature 451 T10, D7)

booked by: the mark 240 min, carried 220 min, named 5 min (feature 385 T89: the task a call names, else the last named, else the mark)

the waits between turns on work, by what held them: a background shell 0 min, an agent 27 min, a monitor alone 0 min, none 7 min (feature 451 T09)

| task | runs | minutes | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | spec-kit step | other | in the background |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 65 | 16.6 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.4 | 0.0 | 0.8 | 15.4 | 3.0 |
| T02 | 50 | 9.6 | 0.6 | 6.5 | 1.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.4 | 0.0 |
| T01 | 29 | 7.1 | 0.5 | 2.8 | 2.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.0 | 0.0 | 1.2 | 0.0 |
| T04 | 24 | 1.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.7 | 0.0 |
| T03 | 51 | 4.5 | 0.5 | 0.9 | 1.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 1.6 | 0.0 |
| all | 219 | 39.4 | 1.6 | 10.2 | 4.8 | 0.0 | 0.0 | 0.0 | 0.0 | 0.6 | 0.0 | 1.0 | 21.3 | 3.0 |

runs: 219 Bash calls of every session and agent (1 in the background, 0 open at the window's end), booked by their `make` target through the guard's table (feature 451 T08); machine minutes, which overlap, never the wall clock; 5 refused before running; phases tied to no run: 1162 (315.3 min)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| make builder-brief | 8 min |
| make builder-done | 3 min |
| make owed-done | 1 min |
| make queue-add | 0 min |
| Bash | 0 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| builder | 5 | findings 5 |
| escalation-check | 2 | findings 2 |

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
- check dispatches 0 over 1309 changed lines: cascade ratio 0.00
- tasks ticked: 4 of 5
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 4 (0.000) tagged of 4 tasks ticked; untagged `[bugfix]` lines naming a commit: 0; unclassified: 0 (all three counted: 0 of 4 (0.000))

## Tripwires (FR-010) - what fired, or would have

- none

## What each check cost, per changed line (1309 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| escalation-check | 2 | 2 min | 467k | 10.5k | 0.002 | 0.4k |

This report took 22.6 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
