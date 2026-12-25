# Feature report - 460-test-writes-off-the-host-disk

Written by `make feature-report F=460` from 66 events (2026-11-26T19:25 to 2026-11-26T19:50 UTC), 3 commits, the run log and the spec.

## Where the time went

| category | time | share |
|---|---|---|
| waiting: a background run | 11 min | 44% |
| waiting: the GM | 6 min | 24% |
| thinking | 5 min | 19% |
| waiting: spec-fidelity | 2 min | 8% |
| waiting: spec-fidelity-verify | 1 min | 2% |
| tests | 0 min | 1% |
| review | 0 min | 1% |
| other tool | 0 min | 0% |
| dispatching: spec review | 0 min | 0% |

The session's own time above; its 9 subagent tool call(s) (of 20) are counted apart (0 by the subagent transcripts, 9 by the hook's `by`, 0 by the agents' windows - an estimate; plan D30). The subagents' own work: 2 run(s), 5 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

| task | total | model | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | feature step | tools | background run | plan review | claims check | record/modal checks | glyph check | arbiter | other subagent | waiting on work | the GM | the GM away | idle | another feature |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 24 | 5 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 9 | 6 | 0 | 0 | 0 |
| all | 24 | 5 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 9 | 6 | 0 | 0 | 0 |

| task | agents | agent minutes (overlap) | k tokens in | k tokens out | k advisor in | k advisor out | refused landings | plan re-rounds | by kind (count) |
|---|---|---|---|---|---|---|---|---|---|
| - | 2 | 5 | 317.2 | 16.3 | 31.1 | 10.1 | 0 | 0 | spec-fidelity 1, spec-fidelity-verify 1 |
| all | 2 | 5 | 317.2 | 16.3 | 31.1 | 10.1 | 0 | 0 | |

the critical path: 24 min of wall clock; beside it, the agents' own minutes summed: 5 min over 2 agents, 317.2k tokens in and 16.3k out (0 with no count), the advisor's own 31.1k in and 10.1k out beside them (0 with no count); rework: 0 refused landings, 0 plan re-rounds (feature 451 T10, D7)

booked by: the mark 24 min (feature 385 T89: the task a call names, else the last named, else the mark)

the waits between turns on work, by what held them: a background shell 0 min, an agent 4 min, a monitor alone 0 min, none 9 min (feature 451 T09)

| task | runs | minutes | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | feature step | other | in the background |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 19 | 0.7 | 0.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.0 |
| all | 19 | 0.7 | 0.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.0 |

runs: 19 Bash calls of every session and agent (0 in the background, 0 open at the window's end), booked by their `make` target through the guard's table (feature 451 T08); machine minutes, which overlap, never the wall clock; 0 refused before running; phases tied to no run: 0 (0.0 min)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| make carry | 0 min |
| make builder-trees | 0 min |
| Bash | 0 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| spec-fidelity-verify | 1 | FAITHFUL 1 |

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
- check dispatches 0 over 162 changed lines: cascade ratio 0.00
- tasks ticked: 0 of 0
- regressions (471 T18, `make task-add REGRESSES=`): 0 (no task landed) tagged of 0 tasks ticked; untagged `[bugfix]` lines naming a commit: 0; unclassified: 0 (all three counted: 0 (no task landed))

## Tripwires (FR-010) - what fired, or would have

- none

## What each check cost, per changed line (162 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| spec-fidelity | 1 | 4 min | 250k | 12.2k | 0.006 | 1.5k |
| spec-fidelity-verify | 1 | 1 min | 68k | 4.1k | 0.006 | 0.4k |

This report took 16.6 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
