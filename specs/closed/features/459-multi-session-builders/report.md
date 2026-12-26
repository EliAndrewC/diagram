# Feature report - 459-multi-session-builders

Written by `make feature-report F=459` from 120 events (2026-11-26T17:11 to 2026-12-26T02:29 UTC), 7 commits, the run log and the spec.

## Where the time went

| category | time | share |
|---|---|---|
| waiting: a background run | 7 min | 30% |
| thinking | 6 min | 25% |
| waiting: spec-fidelity | 5 min | 23% |
| waiting: the GM | 3 min | 14% |
| other tool | 1 min | 3% |
| tests | 0 min | 2% |
| waiting: spec-fidelity-verify | 0 min | 2% |
| review | 0 min | 1% |
| docs | 0 min | 0% |
| gate | 0 min | 0% |
| dispatching: spec review | 0 min | 0% |

The session's own time above; its 26 subagent tool call(s) (of 46) are counted apart (0 by the subagent transcripts, 26 by the hook's `by`, 0 by the agents' windows - an estimate; plan D30). The subagents' own work: 3 run(s), 6 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

| task | total | model | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | feature step | tools | background run | plan review | claims check | record/modal checks | glyph check | arbiter | other subagent | waiting on work | the GM | the GM away | idle | another feature |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 41989 | 7 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 1 | 0 | 6 | 0 | 0 | 0 | 0 | 0 | 9 | 3 | 0 | 0 | 41963 |
| all | 41989 | 7 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 1 | 0 | 6 | 0 | 0 | 0 | 0 | 0 | 9 | 3 | 0 | 0 | 41963 |

| task | agents | agent minutes (overlap) | k tokens in | k tokens out | k advisor in | k advisor out | refused landings | plan re-rounds | by kind (count) |
|---|---|---|---|---|---|---|---|---|---|
| - | 4 | 8 | 1037.1 | 21.5 | 69.3 | 15.1 | 0 | 0 | spec-fidelity 2, spec-fidelity-verify 1, spec-cycle 1 |
| all | 4 | 8 | 1037.1 | 21.5 | 69.3 | 15.1 | 0 | 0 | |

the critical path: 41989 min of wall clock; beside it, the agents' own minutes summed: 8 min over 4 agents, 1037.1k tokens in and 21.5k out (0 with no count), the advisor's own 69.3k in and 15.1k out beside them (0 with no count); rework: 0 refused landings, 0 plan re-rounds (feature 451 T10, D7)

booked by: the mark 41989 min (feature 385 T89: the task a call names, else the last named, else the mark)

the waits between turns on work, by what held them: a background shell 0 min, an agent 6 min, a monitor alone 0 min, none 9 min (feature 451 T09)

| task | runs | minutes | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | feature step | other | in the background |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 42 | 2.1 | 0.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.7 | 0.0 | 0.2 | 0.1 | 0.0 | 0.7 | 0.7 |
| all | 42 | 2.1 | 0.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.7 | 0.0 | 0.2 | 0.1 | 0.0 | 0.7 | 0.7 |

runs: 42 Bash calls of every session and agent (1 in the background, 0 open at the window's end), booked by their `make` target through the guard's table (feature 451 T08); machine minutes, which overlap, never the wall clock; 1 refused before running; phases tied to no run: 0 (0.0 min)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| Bash | 1 min |
| make carry | 0 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| spec-fidelity | 2 | CHANGES REQUIRED 2 |
| spec-fidelity-verify | 1 | FAITHFUL 1 |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| - | - | - |

## Process signals

- gates: already-verified 1
- spec rounds: none recorded
- plan reviews BLOCKED: 0 recorded in commits, 0 returned
- reversals (A -> B -> A): 0
- check dispatches 0 over 672 changed lines: cascade ratio 0.00
- tasks ticked: 0 of 0
- regressions (471 T18, `make task-add REGRESSES=`): 0 (no task landed) tagged of 0 tasks ticked; untagged `[bugfix]` lines naming a commit: 0; unclassified: 0 (all three counted: 0 (no task landed))

## Tripwires (FR-010) - what fired, or would have

- none

## What each check cost, per changed line (672 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| spec-fidelity | 2 | 6 min | 728k | 15.5k | 0.003 | 1.1k |
| spec-fidelity-verify | 1 | 0 min | 63k | 2.3k | 0.001 | 0.1k |

This report took 97.6 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
