# Feature report - 478-rust-port-remainder

Written by `make feature-report F=478` from 1833 events (2026-12-06T14:19 to 2026-12-25T22:28 UTC), 14 commits, the run log and the spec.

## Where the time went

| category | time | share |
|---|---|---|
| waiting: a background run | 5 h 24 min | 49% |
| thinking | 2 h 55 min | 27% |
| waiting: the GM | 1 h 17 min | 12% |
| other tool | 45 min | 7% |
| feature step | 29 min | 4% |
| waiting: spec-amend | 6 min | 1% |
| waiting: subagent | 1 min | 0% |
| waiting: escalation-check | 1 min | 0% |
| waiting: spec-cycle | 0 min | 0% |
| review | 0 min | 0% |
| dispatching: other subagent | 0 min | 0% |

The session's own time above; its 433 subagent tool call(s) (of 751) are counted apart (0 by the subagent transcripts, 397 by the hook's `by`, 36 by the agents' windows - an estimate; plan D30). The subagents' own work: 26 run(s), 2 h 17 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

| task | total | model | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | feature step | tools | background run | plan review | claims check | record/modal checks | glyph check | arbiter | other subagent | waiting on work | the GM | the GM away | idle | another feature |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 16024 | 114 | 0 | 3 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 43 | 292 | 0 | 0 | 0 | 0 | 0 | 79 | 5 | 93 | 0 | 0 | 15391 |
| T14 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T15 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T05 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T11 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T19 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T16 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T04 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| all | 16024 | 114 | 0 | 3 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 43 | 292 | 0 | 0 | 0 | 0 | 0 | 79 | 5 | 93 | 0 | 0 | 15391 |

| task | agents | agent minutes (overlap) | k tokens in | k tokens out | k advisor in | k advisor out | refused landings | plan re-rounds | by kind (count) |
|---|---|---|---|---|---|---|---|---|---|
| - | 21 | 128 | 17748.5 | 214.4 | 997.2 | 127.5 | 0 | 0 | spec-amend 11, spec-fidelity 4, spec-cycle 3, spec-fidelity-verify 1, tier-cycle 1, escalation-check 1 |
| T14 | 3 | 16 | 4611.5 | 29.9 | 0.0 | 0.0 | 0 | 0 | message-check 2, builder 1 |
| T15 | 4 | 16 | 4776.1 | 28.7 | 0.0 | 0.0 | 0 | 0 | message-check 3, builder 1 |
| T05 | 2 | 3 | 776.6 | 7.4 | 0.0 | 0.0 | 0 | 0 | message-check 1, builder 1 |
| T11 | 5 | 42 | 10952.8 | 45.0 | 0.0 | 0.0 | 0 | 0 | message-check 4, builder 1 |
| T19 | 2 | 16 | 4583.6 | 28.4 | 0.0 | 0.0 | 0 | 0 | builder 1, message-check 1 |
| T16 | 2 | 18 | 11801.0 | 43.8 | 0.0 | 0.0 | 0 | 0 | builder 1, message-check 1 |
| T04 | 1 | 7 | 4387.2 | 24.7 | 0.0 | 0.0 | 0 | 0 | builder 1 |
| all | 40 | 246 | 59637.3 | 422.3 | 997.2 | 127.5 | 0 | 0 | |

the critical path: 16024 min of wall clock; beside it, the agents' own minutes summed: 246 min over 40 agents, 59637.3k tokens in and 422.3k out (0 with no count), the advisor's own 997.2k in and 127.5k out beside them (0 with no count); rework: 0 refused landings, 0 plan re-rounds (feature 451 T10, D7)

booked by: the mark 16024 min (feature 385 T89: the task a call names, else the last named, else the mark)

the waits between turns on work, by what held them: a background shell 293 min, an agent 79 min, a monitor alone 0 min, none 5 min (feature 451 T09)

| task | runs | minutes | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | feature step | other | in the background |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 581 | 715.2 | 0.2 | 5.6 | 2.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.3 | 0.0 | 1.7 | 705.2 | 608.5 |
| T05 | 11 | 1.3 | 0.1 | 0.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.5 | 0.0 |
| T04 | 43 | 1.9 | 0.1 | 0.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.7 | 0.0 | 0.0 | 1.0 | 0.0 |
| all | 635 | 718.4 | 0.4 | 6.4 | 2.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.9 | 0.0 | 1.7 | 706.7 | 608.5 |

runs: 635 Bash calls of every session and agent (13 in the background, 0 open at the window's end), booked by their `make` target through the guard's table (feature 451 T08); machine minutes, which overlap, never the wall clock; 16 refused before running; phases tied to no run: 33 (4.4 min)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| make builder-next | 17 min |
| make file-staged | 9 min |
| make pool-resume | 4 min |
| Bash | 4 min |
| make owe | 3 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| message-check | 11 | - |
| spec-amend | 11 | CLEAR 1, FAITHFUL 3, findings 7 |
| spec-fidelity | 6 | CHANGES REQUIRED 1, FAITHFUL 2, findings 1 |
| spec-cycle | 3 | FAITHFUL 4, findings 2 |
| builder | 2 | findings 2 |
| escalation-check | 1 | findings 1 |
| tier-cycle | 1 | findings 1 |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| message-check | guard-messages | 10 |

## Process signals

- gates: none recorded
- spec rounds: none recorded
- plan reviews BLOCKED: 0 recorded in commits, 0 returned
- reversals (A -> B -> A): 0
- check dispatches 0 over 13 changed lines: cascade ratio 0.00
- tasks ticked: 2 of 2
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 2 (0.000) tagged of 2 tasks ticked; untagged `[bugfix]` lines naming a commit: 0; unclassified: 0 (all three counted: 0 of 2 (0.000))

## Tripwires (FR-010) - what fired, or would have

- none

## What each check cost, per changed line (13 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| spec-fidelity | 4 | 14 min | 1903k | 46.0k | 0.308 | 146.4k |
| message-check | 12 | 2 min | 206k | 10.6k | 0.923 | 15.8k |
| escalation-check | 1 | 1 min | 92k | 3.5k | 0.077 | 7.1k |
| spec-fidelity-verify | 1 | 1 min | 73k | 3.9k | 0.077 | 5.6k |

This report took 22.5 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
