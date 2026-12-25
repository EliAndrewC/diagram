# Feature report - 473-disk-scratch-hygiene

Written by `make feature-report F=473` from 1918 events (2026-12-02T01:18 to 2026-12-04T11:00 UTC), 14 commits, the run log and the spec.

## Where the time went

| category | time | share |
|---|---|---|
| idle (over an hour) | 54 h 36 min | - |
| thinking | 3 h 04 min | 99% |
| other tool | 1 min | 1% |
| dispatching: other subagent | 0 min | 0% |

The session's own time above; its 943 subagent tool call(s) (of 962) are counted apart (0 by the subagent transcripts, 943 by the hook's `by`, 0 by the agents' windows - an estimate; plan D30). The subagents' own work: 11 run(s), 1 h 47 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

| task | total | model | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | spec-kit step | tools | background run | plan review | claims check | record/modal checks | glyph check | arbiter | other subagent | waiting on work | the GM | the GM away | idle | another feature |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| T01 | 13 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 6 | 0 | 0 | 0 | 0 | 5 |
| T03 | 6 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 3 |
| T02 | 10 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 6 |
| T04 | 52 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 13 | 0 | 0 | 0 | 0 | 37 |
| T06 | 14 | 2 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 6 | 0 | 0 | 0 | 0 | 5 |
| T08 | 2071 | 3 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 2064 |
| T09 | 1284 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 1280 |
| T10 | 12 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 12 |
| T05 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T07 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| all | 3462 | 17 | 3 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 29 | 0 | 0 | 0 | 0 | 3411 |

| task | agents | agent minutes | k tokens in | k tokens out | k advisor in | k advisor out | refused landings | plan re-rounds | by kind (count) |
|---|---|---|---|---|---|---|---|---|---|
| T01 | 1 | 12 | 2744.7 | 12.5 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T03 | 4 | 126 | 81812.1 | 242.1 | 0.0 | 0.0 | 0 | 0 | general-purpose 4 |
| T02 | 1 | 1 | 243.1 | 1.3 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T04 | 1 | 11 | 4130.9 | 24.2 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T08 | 1 | 24 | 7093.7 | 45.7 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T09 | 1 | 19 | 6978.5 | 36.8 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T10 | 1 | 12 | 3701.5 | 23.4 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T05 | 1 | 8 | 3651.0 | 24.9 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T07 | 2 | 49 | 17095.7 | 67.2 | 0.0 | 0.0 | 0 | 0 | general-purpose 2 |
| all | 13 | 261 | 127451.3 | 477.9 | 0.0 | 0.0 | 0 | 0 | |

the critical path: 3462 min of wall clock; beside it, the agents' own minutes summed: 261 min over 13 agents, 127451.3k tokens in and 477.9k out (0 with no count), the advisor's own 0.0k in and 0.0k out beside them (0 with no count); rework: 0 refused landings, 0 plan re-rounds (feature 451 T10, D7)

booked by: carried 3461 min, named 1 min (feature 385 T89: the task a call names, else the last named, else the mark)

the waits between turns on work, by what held them: a background shell 4 min, an agent 29 min, a monitor alone 0 min, none 0 min (feature 451 T09)

| task | runs | minutes | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | spec-kit step | other | in the background |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| T01 | 22 | 14.5 | 0.3 | 5.0 | 2.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 7.2 | 7.4 |
| T03 | 429 | 173.0 | 47.6 | 31.2 | 3.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 90.5 | 103.2 |
| T02 | 3 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 |
| T04 | 31 | 6.5 | 0.2 | 5.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.0 | 0.0 |
| T08 | 52 | 22.8 | 4.7 | 1.1 | 0.0 | 1.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 15.5 | 9.1 |
| T09 | 42 | 12.0 | 0.7 | 4.4 | 2.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 4.1 | 2.5 |
| T10 | 33 | 8.1 | 0.5 | 3.6 | 1.6 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 2.4 | 3.9 |
| T05 | 41 | 3.5 | 0.5 | 1.7 | 0.8 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.5 | 0.0 |
| T07 | 120 | 48.4 | 15.6 | 16.7 | 2.7 | 1.6 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 11.8 | 19.0 |
| - | 10 | 1.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.5 | 0.7 | 0.0 |
| all | 783 | 290.1 | 70.0 | 69.1 | 13.6 | 3.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.6 | 133.8 | 145.1 |

runs: 783 Bash calls of every session and agent (50 in the background, 0 open at the window's end), booked by their `make` target through the guard's table (feature 451 T08); machine minutes, which overlap, never the wall clock; 30 refused before running; phases tied to no run: 186 (79.8 min)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| make builder-brief | 1 min |
| make builder-tree-release | 0 min |
| make repair-moot | 0 min |
| make task-withdraw | 0 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| general-purpose | 9 | findings 14 |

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
- check dispatches 0 over 1400 changed lines: cascade ratio 0.00
- tasks ticked: 9 of 10
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 9 (0.000) tagged of 9 tasks ticked; untagged `[bugfix]` lines naming a commit: 0; unclassified: 0 (all three counted: 0 of 9 (0.000))

## Tripwires (FR-010) - what fired, or would have

- none

This report took 22.7 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
