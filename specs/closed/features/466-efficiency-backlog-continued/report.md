# Feature report - 466-efficiency-backlog-continued

Written by `make feature-report F=466` from 159 events (2026-12-01T13:27 to 2026-12-01T13:38 UTC), 3 commits, the run log and the spec.

## Where the time went

| category | time | share |
|---|---|---|
| thinking | 5 min | 41% |
| waiting: spec-amend | 3 min | 30% |
| other tool | 1 min | 10% |
| waiting: general-purpose | 1 min | 8% |
| waiting: a background run | 1 min | 5% |
| waiting: the GM | 0 min | 3% |
| dispatching: other subagent | 0 min | 2% |
| writing the spec | 0 min | 1% |
| edit | 0 min | 0% |

The session's own time above; its 55 subagent tool call(s) (of 69) are counted apart (0 by the subagent transcripts, 54 by the hook's `by`, 1 by the agents' windows - an estimate; plan D30). The subagents' own work: 6 run(s), 14 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

| task | total | model | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | feature step | tools | background run | plan review | claims check | record/modal checks | glyph check | arbiter | other subagent | waiting on work | the GM | the GM away | idle | another feature |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 11 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 0 | 2 | 0 | 0 | 0 |
| all | 11 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 0 | 2 | 0 | 0 | 0 |

| task | agents | agent minutes (overlap) | k tokens in | k tokens out | k advisor in | k advisor out | refused landings | plan re-rounds | by kind (count) |
|---|---|---|---|---|---|---|---|---|---|
| - | 6 | 21 | 13223.2 | 168.0 | 498.2 | 48.2 | 0 | 0 | spec-cycle 2, spec-amend 2, general-purpose 1, spec-fidelity 1 |
| all | 6 | 21 | 13223.2 | 168.0 | 498.2 | 48.2 | 0 | 0 | |

the critical path: 11 min of wall clock; beside it, the agents' own minutes summed: 21 min over 6 agents, 13223.2k tokens in and 168.0k out (1 with no count), the advisor's own 498.2k in and 48.2k out beside them (1 with no count); rework: 0 refused landings, 0 plan re-rounds (feature 451 T10, D7)

booked by: the mark 11 min (feature 385 T89: the task a call names, else the last named, else the mark)

the waits between turns on work, by what held them: a background shell 0 min, an agent 5 min, a monitor alone 0 min, none 0 min (feature 451 T09)

| task | runs | minutes | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | feature step | other | in the background |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 55 | 6.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.6 | 0.0 | 0.0 | 5.7 | 0.0 |
| all | 55 | 6.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.6 | 0.0 | 0.0 | 5.7 | 0.0 |

runs: 55 Bash calls of every session and agent (0 in the background, 0 open at the window's end), booked by their `make` target through the guard's table (feature 451 T08); machine minutes, which overlap, never the wall clock; 3 refused before running; phases tied to no run: 0 (0.0 min)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| make file-staged | 0 min |
| Bash | 0 min |
| ToolSearch | 0 min |
| TaskStop | 0 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| spec-amend | 2 | findings 1 |
| spec-cycle | 2 | findings 2 |
| general-purpose | 1 | findings 1 |
| spec-fidelity | 1 | - |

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

This report took 39.2 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
