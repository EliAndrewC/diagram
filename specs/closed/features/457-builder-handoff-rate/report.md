# Feature report - 457-builder-handoff-rate

Written by `make feature-report F=457` from 37 events (2026-11-26T15:53 to 2026-11-26T16:15 UTC), 0 commits, the run log and the spec.

## Where the time went

| category | time | share |
|---|---|---|
| waiting: the GM | 12 min | 55% |
| waiting: a background run | 5 min | 23% |
| thinking | 3 min | 15% |
| other tool | 2 min | 8% |
| tests | 0 min | 0% |

The session's own time above; its 0 subagent tool call(s) (of 10) are counted apart (0 by the subagent transcripts, 0 by the hook's `by`, 0 by the agents' windows - an estimate; plan D30). The subagents' own work: 0 run(s), 0 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

| task | total | model | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | feature step | tools | background run | plan review | claims check | record/modal checks | glyph check | arbiter | other subagent | waiting on work | the GM | the GM away | idle | another feature |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 21 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 12 | 0 | 0 | 0 |
| all | 21 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 12 | 0 | 0 | 0 |

| task | agents | agent minutes (overlap) | k tokens in | k tokens out | k advisor in | k advisor out | refused landings | plan re-rounds | by kind (count) |
|---|---|---|---|---|---|---|---|---|---|
| all | 0 | 0 | - | - | - | - | 0 | 0 | |

the critical path: 21 min of wall clock; beside it, the agents' own minutes summed: 0 min over 0 agents, 0.0k tokens in and 0.0k out (0 with no count), the advisor's own 0.0k in and 0.0k out beside them (0 with no count); rework: 0 refused landings, 0 plan re-rounds (feature 451 T10, D7)

booked by: the mark 21 min (feature 385 T89: the task a call names, else the last named, else the mark)

the waits between turns on work, by what held them: a background shell 0 min, an agent 0 min, a monitor alone 0 min, none 5 min (feature 451 T09)

| task | runs | minutes | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | feature step | other | in the background |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 10 | 1.7 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.6 | 0.0 |
| all | 10 | 1.7 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.6 | 0.0 |

runs: 10 Bash calls of every session and agent (0 in the background, 0 open at the window's end), booked by their `make` target through the guard's table (feature 451 T08); machine minutes, which overlap, never the wall clock; 0 refused before running; phases tied to no run: 0 (0.0 min)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| Bash | 2 min |
| make carry | 0 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|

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
- check dispatches 0 over 0 changed lines: cascade ratio 0.00
- tasks ticked: 0 of 0
- regressions (471 T18, `make task-add REGRESSES=`): 0 (no task landed) tagged of 0 tasks ticked; untagged `[bugfix]` lines naming a commit: 0; unclassified: 0 (all three counted: 0 (no task landed))

## Tripwires (FR-010) - what fired, or would have

- none

This report took 45.6 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
