# Feature report - 465-lane-follow-ups

Written by `make feature-report F=465` from 2268 events (2026-12-01T04:31 to 2026-12-01T07:03 UTC), 33 commits, the run log and the spec.

## Where the time went

| category | time | share |
|---|---|---|
| thinking | 43 min | 28% |
| waiting: a background run | 37 min | 24% |
| waiting: general-purpose | 29 min | 19% |
| waiting: the GM | 16 min | 10% |
| waiting: spec-fidelity | 10 min | 6% |
| other tool | 8 min | 5% |
| spec-kit step | 5 min | 3% |
| waiting: subagent | 4 min | 3% |
| docs | 1 min | 1% |
| review | 1 min | 0% |
| dispatching: other subagent | 0 min | 0% |
| waiting: tier-cycle | 0 min | 0% |

The session's own time above; its 870 subagent tool call(s) (of 1037) are counted apart (0 by the subagent transcripts, 870 by the hook's `by`, 0 by the agents' windows - an estimate; plan D30). The subagents' own work: 47 run(s), 3 h 08 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

| task | total | model | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | spec-kit step | tools | background run | plan review | claims check | record/modal checks | glyph check | arbiter | other subagent | waiting on work | the GM | the GM away | idle | another feature |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 19 | 5 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 2 | 4 | 0 | 0 | 0 | 0 | 2 | 0 | 3 | 0 | 0 | 0 |
| T01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T03 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T04 | 12 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 8 | 0 | 0 | 0 | 0 | 0 |
| T05 | 17 | 2 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 10 | 0 | 2 | 0 | 0 | 0 |
| T06 | 8 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 |
| T07 | 26 | 3 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 1 | 0 | 0 | 0 | 0 | 7 | 0 | 11 | 0 | 0 | 0 |
| T10 | 16 | 2 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 11 | 0 | 0 | 0 | 0 | 0 |
| T236 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T11 | 5 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 |
| T13 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 0 |
| T12 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T14 | 8 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 0 |
| T08 | 23 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 7 | 10 | 0 | 0 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 |
| T16 | 3 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T17 | 7 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 |
| T169 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T15 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 461:T236 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 461:T248 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| all | 153 | 23 | 2 | 5 | 1 | 0 | 0 | 0 | 0 | 0 | 3 | 1 | 6 | 12 | 23 | 0 | 0 | 0 | 0 | 62 | 0 | 16 | 0 | 0 | 0 |

| task | agents | agent minutes | k tokens in | k tokens out | k advisor in | k advisor out | refused landings | plan re-rounds | by kind (count) |
|---|---|---|---|---|---|---|---|---|---|
| - | 22 | 62 | 21821.8 | 154.6 | 368.1 | 69.3 | 0 | 0 | spec-fidelity 7, tier-cycle 6, spec-amend 3, general-purpose 3, spec-cycle 2, spec-fidelity-verify 1 |
| T01 | 1 | 13 | 5048.7 | 27.3 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T03 | 1 | 17 | 9075.1 | 41.5 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T04 | 2 | 10 | 4117.0 | 23.6 | 0.0 | 0.0 | 0 | 0 | general-purpose 2 |
| T05 | 1 | 11 | 3232.6 | 24.8 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T06 | 1 | 12 | 2503.5 | 25.6 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T07 | 1 | 8 | 1891.5 | 12.3 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T10 | 2 | 19 | 4448.2 | 34.1 | 0.0 | 0.0 | 4 | 0 | general-purpose 2 |
| T11 | 1 | 15 | 13950.4 | 54.6 | 0.0 | 0.0 | 2 | 0 | general-purpose 1 |
| T13 | 1 | 14 | 4837.7 | 39.0 | 0.0 | 0.0 | 2 | 0 | general-purpose 1 |
| T12 | 0 | 0 | - | - | - | - | 2 | 0 |  |
| T14 | 1 | 1 | 674.8 | 5.1 | 0.0 | 0.0 | 2 | 0 | general-purpose 1 |
| T16 | 1 | 4 | 2902.8 | 22.2 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T17 | 1 | 4 | 2122.1 | 15.1 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T169 | 2 | 24 | 4801.8 | 22.0 | 0.0 | 0.0 | 0 | 0 | general-purpose 2 |
| T15 | 1 | 5 | 1856.3 | 10.0 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| 461:T236 | 0 | 0 | - | - | - | - | 2 | 0 |  |
| 461:T248 | 0 | 0 | - | - | - | - | 2 | 0 |  |
| all | 39 | 219 | 83284.2 | 511.7 | 368.1 | 69.3 | 4 | 0 | |

the critical path: 153 min of wall clock; beside it, the agents' own minutes summed: 219 min over 39 agents, 83284.2k tokens in and 511.7k out (0 with no count), the advisor's own 368.1k in and 69.3k out beside them (0 with no count); rework: 4 refused landings, 0 plan re-rounds (feature 451 T10, D7)

booked by: carried 128 min, the mark 19 min, named 6 min (feature 385 T89: the task a call names, else the last named, else the mark)

the waits between turns on work, by what held them: a background shell 13 min, an agent 85 min, a monitor alone 0 min, none 0 min (feature 451 T09)

| task | runs | minutes | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | spec-kit step | other | in the background |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 374 | 185.8 | 2.5 | 5.8 | 2.4 | 0.0 | 0.0 | 0.0 | 0.0 | 0.3 | 2.9 | 3.4 | 168.5 | 151.4 |
| T01 | 35 | 6.2 | 2.7 | 2.2 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.2 | 0.0 |
| T03 | 63 | 11.7 | 1.4 | 7.7 | 0.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 2.4 | 2.3 |
| T04 | 43 | 5.2 | 0.4 | 3.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.3 | 0.0 |
| T05 | 30 | 6.5 | 0.4 | 4.8 | 0.8 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.5 | 0.0 |
| T06 | 22 | 7.0 | 0.7 | 5.3 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.8 | 0.0 |
| T07 | 25 | 7.0 | 3.2 | 1.1 | 1.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.4 | 4.4 |
| T10 | 59 | 14.5 | 4.0 | 6.2 | 0.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 3.6 | 4.5 |
| T11 | 73 | 7.1 | 0.9 | 3.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 2.5 | 1.6 |
| T13 | 39 | 7.0 | 0.3 | 5.6 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.0 | 0.0 |
| T14 | 10 | 0.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.0 |
| T08 | 1 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 |
| T16 | 31 | 0.4 | 0.2 | 0.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 |
| T17 | 21 | 3.3 | 0.6 | 0.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.8 | 2.1 |
| T169 | 19 | 19.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 2.1 | 17.1 | 8.5 |
| T15 | 19 | 3.5 | 0.0 | 1.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 2.3 | 0.0 |
| T09 | 1 | 0.2 | 0.0 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 |
| all | 865 | 285.1 | 17.5 | 48.3 | 5.6 | 0.0 | 0.0 | 0.0 | 0.0 | 0.3 | 2.9 | 5.7 | 204.7 | 174.9 |

runs: 865 Bash calls of every session and agent (44 in the background, 0 open at the window's end), booked by their `make` target through the guard's table (feature 451 T08); machine minutes, which overlap, never the wall clock; 28 refused before running; phases tied to no run: 297 (58.0 min)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| make builder-brief | 3 min |
| make file-staged | 2 min |
| make owe | 1 min |
| Bash | 1 min |
| make lane-start | 0 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| general-purpose | 19 | findings 15 |
| spec-fidelity | 8 | CHANGES REQUIRED 1, clean 2, findings 4 |
| tier-cycle | 6 | findings 7 |
| spec-amend | 3 | FAITHFUL 1, findings 2 |
| spec-cycle | 2 | FAITHFUL 2, findings 3 |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| - | - | - |

## Process signals

- gates: red 3
- spec rounds: none recorded
- plan reviews BLOCKED: 0 recorded in commits, 0 returned
- reversals (A -> B -> A): 0
- check dispatches 0 over 2646 changed lines: cascade ratio 0.00
- tasks ticked: 15 of 18

## Tripwires (FR-010) - what fired, or would have

- 05:43 red-gate
- 06:11 red-gate

## What each check cost, per changed line (2646 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| spec-fidelity | 7 | 25 min | 5613k | 67.5k | 0.003 | 2.1k |
| spec-fidelity-verify | 1 | 0 min | 54k | 2.9k | 0.000 | 0.0k |

This report took 19.3 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
