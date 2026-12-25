# Feature report - 479-process-idents

Written by `make feature-report F=479` from 2754 events (2026-12-07T00:30 to 2026-12-07T14:45 UTC), 119 commits, the run log and the spec.

## Where the time went

| category | time | share |
|---|---|---|
| idle (over an hour) | 10 h 36 min | - |
| thinking | 2 h 41 min | 59% |
| other tool | 59 min | 22% |
| waiting: a background run | 22 min | 8% |
| waiting: the GM | 15 min | 6% |
| waiting: spec-amend | 7 min | 3% |
| tests | 4 min | 2% |
| review | 1 min | 0% |
| dispatching: other subagent | 1 min | 0% |
| spec-kit step | 0 min | 0% |
| waiting: spec-fidelity-verify | 0 min | 0% |
| waiting: round-arbiter | 0 min | 0% |
| edit | 0 min | 0% |
| waiting: spec-cycle | 0 min | 0% |
| dispatching: spec review | 0 min | 0% |
| dispatching: claims check | 0 min | 0% |
| dispatching: round arbiter | 0 min | 0% |

The session's own time above; its 991 subagent tool call(s) (of 1298) are counted apart (0 by the subagent transcripts, 991 by the hook's `by`, 0 by the agents' windows - an estimate; plan D30). The subagents' own work: 38 run(s), 3 h 23 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

| task | total | model | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | spec-kit step | tools | background run | plan review | claims check | record/modal checks | glyph check | arbiter | other subagent | waiting on work | the GM | the GM away | idle | another feature |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 710 | 50 | 5 | 0 | 1 | 0 | 0 | 0 | 0 | 1 | 0 | 1 | 57 | 8 | 0 | 0 | 0 | 0 | 0 | 33 | 170 | 20 | 0 | 0 | 365 |
| T32 | 7 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 2 |
| T37 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T29 | 6 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 |
| T33 | 152 | 9 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 140 |
| T34 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 |
| T35 | 28 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 26 |
| T36 | 2 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 |
| T38 | 5 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 4 |
| T04 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T18 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T20 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T19 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T05 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T21 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T08 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T07 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T06 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T11 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 477:T65 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 477:T67 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 477:T68 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 477:T66 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 477:T85 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 477:T84 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 477:T86 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 477:T89 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 477:T88 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 477:T83 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| all | 912 | 66 | 5 | 0 | 1 | 0 | 0 | 0 | 0 | 1 | 0 | 2 | 58 | 8 | 0 | 0 | 0 | 0 | 0 | 44 | 170 | 20 | 0 | 0 | 537 |

| task | agents | agent minutes | k tokens in | k tokens out | k advisor in | k advisor out | refused landings | plan re-rounds | by kind (count) |
|---|---|---|---|---|---|---|---|---|---|
| - | 34 | 195 | 27361.8 | 376.7 | 1480.4 | 201.7 | 0 | 0 | spec-amend 17, spec-cycle 10, spec-fidelity 2, spec-fidelity-verify 2, escalation-check 1, round-arbiter 1, impl-drift 1 |
| T32 | 4 | 15 | 11705.3 | 84.0 | 0.0 | 0.0 | 0 | 0 | Explore 3, builder 1 |
| T37 | 1 | 8 | 1489.5 | 8.4 | 0.0 | 0.0 | 0 | 0 | builder 1 |
| T29 | 1 | 18 | 7990.6 | 33.1 | 0.0 | 0.0 | 0 | 0 | builder 1 |
| T33 | 4 | 48 | 15605.7 | 95.4 | 0.0 | 0.0 | 2 | 0 | builder 3, message-check 1 |
| T34 | 16 | 59 | 23738.5 | 219.7 | 0.0 | 0.0 | 0 | 0 | measure-reader 15, builder 1 |
| T35 | 1 | 8 | 1370.4 | 9.4 | 0.0 | 0.0 | 0 | 0 | builder 1 |
| T36 | 1 | 6 | 3452.8 | 21.6 | 0.0 | 0.0 | 0 | 0 | builder 1 |
| T38 | 1 | 3 | 925.8 | 4.3 | 0.0 | 0.0 | 0 | 0 | builder 1 |
| T04 | 0 | 0 | - | - | - | - | 1 | 0 |  |
| T18 | 0 | 0 | - | - | - | - | 1 | 0 |  |
| T20 | 0 | 0 | - | - | - | - | 1 | 0 |  |
| T19 | 0 | 0 | - | - | - | - | 1 | 0 |  |
| T05 | 0 | 0 | - | - | - | - | 2 | 0 |  |
| T21 | 0 | 0 | - | - | - | - | 3 | 0 |  |
| T08 | 0 | 0 | - | - | - | - | 1 | 0 |  |
| T07 | 0 | 0 | - | - | - | - | 1 | 0 |  |
| T06 | 0 | 0 | - | - | - | - | 1 | 0 |  |
| T11 | 0 | 0 | - | - | - | - | 1 | 0 |  |
| 477:T65 | 0 | 0 | - | - | - | - | 1 | 0 |  |
| 477:T67 | 0 | 0 | - | - | - | - | 2 | 0 |  |
| 477:T68 | 0 | 0 | - | - | - | - | 2 | 0 |  |
| 477:T66 | 0 | 0 | - | - | - | - | 1 | 0 |  |
| 477:T85 | 0 | 0 | - | - | - | - | 1 | 0 |  |
| 477:T84 | 0 | 0 | - | - | - | - | 1 | 0 |  |
| 477:T86 | 0 | 0 | - | - | - | - | 1 | 0 |  |
| 477:T89 | 0 | 0 | - | - | - | - | 1 | 0 |  |
| 477:T88 | 0 | 0 | - | - | - | - | 1 | 0 |  |
| 477:T83 | 0 | 0 | - | - | - | - | 1 | 0 |  |
| all | 63 | 359 | 93640.4 | 852.7 | 1480.4 | 201.7 | 5 | 0 | |

the critical path: 912 min of wall clock; beside it, the agents' own minutes summed: 359 min over 63 agents, 93640.4k tokens in and 852.7k out (0 with no count), the advisor's own 1480.4k in and 201.7k out beside them (0 with no count); rework: 5 refused landings, 0 plan re-rounds (feature 451 T10, D7)

booked by: the mark 710 min, carried 200 min, named 1 min (feature 385 T89: the task a call names, else the last named, else the mark)

the waits between turns on work, by what held them: a background shell 8 min, an agent 44 min, a monitor alone 0 min, none 170 min (feature 451 T09)

| task | runs | minutes | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | spec-kit step | other | in the background |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 452 | 304.8 | 9.1 | 0.9 | 0.9 | 0.0 | 0.0 | 0.0 | 0.0 | 1.1 | 0.0 | 1.1 | 291.7 | 192.1 |
| T32 | 120 | 2.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 2.0 | 0.0 |
| T37 | 18 | 5.8 | 0.2 | 3.1 | 1.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.8 | 0.0 |
| T29 | 56 | 12.7 | 0.8 | 5.3 | 4.4 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 2.3 | 4.0 |
| T33 | 71 | 16.0 | 1.2 | 6.6 | 2.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 6.1 | 0.0 |
| T34 | 279 | 35.8 | 0.1 | 0.7 | 0.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.3 | 34.3 | 17.7 |
| T35 | 21 | 6.0 | 0.3 | 1.5 | 3.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.3 | 3.2 |
| T36 | 25 | 2.5 | 0.3 | 1.6 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.6 | 0.0 |
| T38 | 9 | 2.5 | 0.1 | 2.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.4 | 0.0 |
| all | 1051 | 388.2 | 12.0 | 21.7 | 12.5 | 0.0 | 0.0 | 0.0 | 0.0 | 1.1 | 0.1 | 1.4 | 339.4 | 217.0 |

runs: 1051 Bash calls of every session and agent (17 in the background, 0 open at the window's end), booked by their `make` target through the guard's table (feature 451 T08); machine minutes, which overlap, never the wall clock; 27 refused before running; phases tied to no run: 2253 (1206.9 min)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| make lint-fix | 18 min |
| make crate-checks | 7 min |
| make file-staged | 6 min |
| Bash | 5 min |
| make tier-review | 4 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| spec-amend | 12 | CHANGES REQUIRED 1, FAITHFUL 3, findings 7 |
| builder | 11 | findings 9 |
| spec-cycle | 10 | FAITHFUL 3, findings 7 |
| Explore | 6 | findings 2 |
| spec-fidelity | 4 | FAITHFUL 1, findings 1 |
| escalation-check | 1 | findings 1 |
| impl-drift | 1 | findings 1 |
| message-check | 1 | - |
| round-arbiter | 1 | findings 1 |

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
- check dispatches 1 over 23214 changed lines: cascade ratio 0.00
- tasks ticked: 36 of 38
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 36 (0.000) tagged of 36 tasks ticked; untagged `[bugfix]` lines naming a commit: 2; unclassified: 0 (all three counted: 2 of 36 (0.056, about 1 in 18.0))

## Tripwires (FR-010) - what fired, or would have

- none

## What each check cost, per changed line (23214 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| spec-fidelity | 2 | 13 min | 2084k | 34.5k | 0.000 | 0.1k |
| spec-fidelity-verify | 2 | 4 min | 282k | 14.2k | 0.000 | 0.0k |
| escalation-check | 1 | 1 min | 111k | 4.8k | 0.000 | 0.0k |
| impl-drift | 1 | 0 min | 51k | 1.0k | 0.000 | 0.0k |
| message-check | 1 | 0 min | 17k | 1.5k | 0.000 | 0.0k |

This report took 65.8 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
