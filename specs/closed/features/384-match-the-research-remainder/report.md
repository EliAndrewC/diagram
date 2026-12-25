# Feature report - 384-match-the-research-remainder

Written by `make feature-report F=384` from 102 events (2026-10-13T13:18 to 2026-10-17T14:53 UTC), 2 commits, the run log and the spec.

## Where the time went

| category | time | share |
|---|---|---|
| idle (over an hour) | 94 h 50 min | - |
| thinking | 7 min | 42% |
| other tool | 3 min | 22% |
| waiting: subagent | 3 min | 22% |
| edit | 1 min | 8% |
| writing the spec | 1 min | 5% |
| feature step | 0 min | 0% |
| dispatching: spec review | 0 min | 0% |

The session's own time above; its 3 subagent tool call(s) (of 48) are counted apart (0 by the subagent transcripts, 0 by the hook's `by`, 3 by the agents' windows - an estimate; plan D30). The subagents' own work: 1 run(s), 1 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

| task | total | model | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | feature step | tools | background run | plan review | claims check | record/modal checks | glyph check | arbiter | other subagent | waiting on work | the GM | the GM away | idle | another feature |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 5724 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 5682 | 0 | 26 |
| all | 5724 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 5682 | 0 | 26 |

| task | agents | agent minutes (overlap) | k tokens in | k tokens out | k advisor in | k advisor out | refused landings | plan re-rounds | by kind (count) |
|---|---|---|---|---|---|---|---|---|---|
| - | 1 | 1 | - | - | - | - | 0 | 0 | spec-fidelity 1 |
| all | 1 | 1 | - | - | - | - | 0 | 0 | |

the critical path: 5724 min of wall clock; beside it, the agents' own minutes summed: 1 min over 1 agent, 0.0k tokens in and 0.0k out (1 with no count), the advisor's own 0.0k in and 0.0k out beside them (1 with no count); rework: 0 refused landings, 0 plan re-rounds (feature 451 T10, D7)

booked by: the mark 5724 min (feature 385 T89: the task a call names, else the last named, else the mark)

the waits between turns on work, by what held them: a background shell 0 min, an agent 0 min, a monitor alone 0 min, none 0 min (feature 451 T09)

| task | runs | minutes | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | feature step | other | in the background |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 34 | 3.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.0 | 2.8 | 0.0 |
| all | 34 | 3.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.0 | 2.8 | 0.0 |

runs: 34 Bash calls of every session and agent (0 in the background, 0 open at the window's end), booked by their `make` target through the guard's table (feature 451 T08); machine minutes, which overlap, never the wall clock; 5 refused before running; phases tied to no run: 0 (0.0 min)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| Bash | 2 min |
| make append | 1 min |
| make feature-report | 0 min |
| make plan-delta | 0 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| spec-fidelity | 1 | CLEAR 1 |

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

## What each check cost, per changed line (0 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| spec-fidelity | 1 | 1 min | 159k | 3.3k | 1.000 | 159.0k |

This report took 7.8 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
