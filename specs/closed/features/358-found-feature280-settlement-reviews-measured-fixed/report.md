# Feature report - 358-found-feature280-settlement-reviews-measured-fixed

Written by `make feature-report F=358` from 495 events (2026-12-01T08:54 to 2026-12-01T11:45 UTC), 49 commits, the run log and the spec.

## Where the time went

| category | time | share |
|---|---|---|
| thinking | 1 h 03 min | 99% |
| spec-kit step | 0 min | 1% |
| other tool | 0 min | 1% |
| dispatching: other subagent | 0 min | 0% |

The session's own time above; its 214 subagent tool call(s) (of 233) are counted apart (0 by the subagent transcripts, 214 by the hook's `by`, 0 by the agents' windows - an estimate; plan D30). The subagents' own work: 16 run(s), 25 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

| task | total | model | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | spec-kit step | tools | background run | plan review | claims check | record/modal checks | glyph check | arbiter | other subagent | waiting on work | the GM | the GM away | idle | another feature |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 108 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 106 |
| T01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T05 | 6 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 1 |
| T00 | 6 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 2 |
| T03 | 6 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 4 |
| T07 | 34 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 27 |
| T08 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T02 | 12 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 2 | 0 | 0 | 0 | 6 |
| 462:T628 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 462:T629 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| all | 172 | 8 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 13 | 2 | 0 | 0 | 0 | 147 |

| task | agents | agent minutes | k tokens in | k tokens out | k advisor in | k advisor out | refused landings | plan re-rounds | by kind (count) |
|---|---|---|---|---|---|---|---|---|---|
| - | 16 | 79 | 18515.6 | 268.1 | 1226.5 | 177.1 | 0 | 0 | spec-amend 14, spec-cycle 1, spec-fidelity 1 |
| T01 | 1 | 9 | 6365.1 | 52.5 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T05 | 1 | 3 | 1955.8 | 11.8 | 0.0 | 0.0 | 2 | 0 | general-purpose 1 |
| T03 | 3 | 11 | 5155.8 | 41.5 | 0.0 | 0.0 | 1 | 0 | general-purpose 2, glyph-check 1 |
| T08 | 1 | 2 | 2189.2 | 10.2 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T02 | 1 | 5 | 1163.6 | 16.0 | 0.0 | 0.0 | 0 | 0 | spec-cycle 1 |
| 462:T628 | 0 | 0 | - | - | - | - | 1 | 0 |  |
| 462:T629 | 0 | 0 | - | - | - | - | 1 | 0 |  |
| all | 23 | 109 | 35345.1 | 400.0 | 1226.5 | 177.1 | 3 | 0 | |

the critical path: 172 min of wall clock; beside it, the agents' own minutes summed: 109 min over 23 agents, 35345.1k tokens in and 400.0k out (0 with no count), the advisor's own 1226.5k in and 177.1k out beside them (0 with no count); rework: 3 refused landings, 0 plan re-rounds (feature 451 T10, D7)

booked by: the mark 108 min, carried 63 min, named 0 min (feature 385 T89: the task a call names, else the last named, else the mark)

the waits between turns on work, by what held them: a background shell 0 min, an agent 13 min, a monitor alone 0 min, none 2 min (feature 451 T09)

| task | runs | minutes | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | spec-kit step | other | in the background |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 41 | 2.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.3 | 1.7 | 0.0 |
| T01 | 47 | 1.0 | 0.1 | 0.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.5 | 0.0 |
| T05 | 25 | 1.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.9 | 0.5 |
| T00 | 1 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 |
| T03 | 54 | 3.1 | 1.5 | 0.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.3 | 0.0 |
| T08 | 24 | 0.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.0 |
| T02 | 9 | 2.6 | 0.0 | 0.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 2.4 | 0.0 |
| T14 | 1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| all | 202 | 10.1 | 1.6 | 0.9 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 | 0.1 | 0.0 | 0.4 | 7.0 | 0.5 |

runs: 202 Bash calls of every session and agent (1 in the background, 0 open at the window's end), booked by their `make` target through the guard's table (feature 451 T08); machine minutes, which overlap, never the wall clock; 8 refused before running; phases tied to no run: 250 (31.5 min)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| make task-withdraw | 0 min |
| make builder-brief | 0 min |
| make file-staged | 0 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| general-purpose | 4 | findings 5 |
| spec-cycle | 1 | FAITHFUL 3, findings 6 |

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
- check dispatches 0 over 20 changed lines: cascade ratio 0.00
- tasks ticked: 14 of 16

## Tripwires (FR-010) - what fired, or would have

- none

## What each check cost, per changed line (20 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| glyph-check | 1 | 0 min | 24k | 0.7k | 0.050 | 1.2k |

This report took 16.5 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
