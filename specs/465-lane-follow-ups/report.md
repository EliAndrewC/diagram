# Feature report - 465-lane-follow-ups

Written by `make feature-report F=465` from 3689 events (2026-12-01T04:31 to 2026-12-01T08:48 UTC), 52 commits, the run log and the spec.

## Where the time went

| category | time | share |
|---|---|---|
| waiting: a background run | 1 h 20 min | 31% |
| thinking | 1 h 13 min | 28% |
| waiting: general-purpose | 40 min | 15% |
| waiting: spec-fidelity | 22 min | 9% |
| waiting: the GM | 16 min | 6% |
| waiting: subagent | 10 min | 4% |
| other tool | 9 min | 3% |
| spec-kit step | 5 min | 2% |
| docs | 2 min | 1% |
| review | 1 min | 0% |
| waiting: tier-cycle | 0 min | 0% |
| dispatching: other subagent | 0 min | 0% |

The session's own time above; its 1419 subagent tool call(s) (of 1672) are counted apart (0 by the subagent transcripts, 1419 by the hook's `by`, 0 by the agents' windows - an estimate; plan D30). The subagents' own work: 86 run(s), 4 h 58 min in all, much of it while the session waited or worked on.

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
| T16 | 30 | 3 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 8 | 5 | 0 | 0 | 0 | 0 | 12 | 0 | 0 | 0 | 0 | 0 |
| T17 | 18 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 4 | 5 | 0 | 0 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 0 |
| T18 | 41 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 8 | 14 | 0 | 0 | 0 | 0 | 15 | 0 | 0 | 0 | 0 | 0 |
| T19 | 6 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 0 |
| T20 | 4 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 |
| T22 | 16 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 4 | 0 | 0 | 0 | 0 | 9 | 0 | 0 | 0 | 0 | 0 |
| T169 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T15 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 461:T236 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 461:T248 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| all | 258 | 30 | 2 | 5 | 1 | 0 | 0 | 0 | 0 | 0 | 3 | 1 | 7 | 32 | 51 | 0 | 0 | 0 | 0 | 109 | 0 | 16 | 0 | 0 | 0 |

| task | agents | agent minutes | k tokens in | k tokens out | k advisor in | k advisor out | refused landings | plan re-rounds | by kind (count) |
|---|---|---|---|---|---|---|---|---|---|
| - | 40 | 99 | 28688.6 | 266.0 | 654.8 | 134.9 | 0 | 0 | spec-fidelity 16, tier-cycle 15, spec-amend 3, general-purpose 3, spec-cycle 2, spec-fidelity-verify 1 |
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
| T16 | 3 | 16 | 8570.0 | 59.5 | 0.0 | 0.0 | 5 | 0 | general-purpose 3 |
| T17 | 1 | 5 | 2582.4 | 17.1 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T18 | 3 | 16 | 6991.7 | 53.6 | 0.0 | 0.0 | 3 | 0 | general-purpose 3 |
| T19 | 2 | 11 | 6119.4 | 34.7 | 0.0 | 0.0 | 1 | 0 | general-purpose 2 |
| T20 | 1 | 10 | 8773.0 | 39.2 | 0.0 | 0.0 | 1 | 0 | general-purpose 1 |
| T22 | 2 | 15 | 9638.9 | 56.7 | 0.0 | 0.0 | 1 | 0 | general-purpose 2 |
| T169 | 2 | 24 | 4801.8 | 22.0 | 0.0 | 0.0 | 0 | 0 | general-purpose 2 |
| T15 | 1 | 5 | 1856.3 | 10.0 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| 461:T236 | 0 | 0 | - | - | - | - | 2 | 0 |  |
| 461:T248 | 0 | 0 | - | - | - | - | 2 | 0 |  |
| all | 67 | 322 | 127801.6 | 846.6 | 654.8 | 134.9 | 12 | 0 | |

the critical path: 258 min of wall clock; beside it, the agents' own minutes summed: 322 min over 67 agents, 127801.6k tokens in and 846.6k out (0 with no count), the advisor's own 654.8k in and 134.9k out beside them (0 with no count); rework: 12 refused landings, 0 plan re-rounds (feature 451 T10, D7)

booked by: carried 232 min, the mark 19 min, named 6 min (feature 385 T89: the task a call names, else the last named, else the mark)

the waits between turns on work, by what held them: a background shell 34 min, an agent 160 min, a monitor alone 0 min, none 0 min (feature 451 T09)

| task | runs | minutes | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | spec-kit step | other | in the background |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 578 | 298.1 | 7.4 | 5.9 | 2.4 | 0.0 | 0.0 | 0.0 | 0.0 | 0.4 | 3.3 | 3.5 | 275.1 | 260.0 |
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
| T16 | 91 | 6.3 | 2.7 | 2.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 1.0 | 0.0 |
| T17 | 25 | 4.6 | 1.3 | 1.4 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 1.8 | 2.1 |
| T18 | 80 | 7.3 | 2.4 | 3.8 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.1 | 0.0 |
| T19 | 64 | 4.7 | 2.0 | 1.8 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.9 | 0.0 |
| T20 | 53 | 3.3 | 0.5 | 2.4 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.4 | 0.0 |
| T22 | 83 | 4.9 | 1.9 | 1.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.7 | 0.9 |
| T169 | 19 | 19.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 2.1 | 17.1 | 8.5 |
| T15 | 19 | 3.5 | 0.0 | 1.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 2.3 | 0.0 |
| T09 | 1 | 0.2 | 0.0 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 |
| all | 1413 | 424.6 | 32.4 | 60.4 | 5.6 | 0.0 | 0.0 | 0.0 | 0.0 | 0.4 | 3.3 | 6.1 | 316.4 | 284.4 |

runs: 1413 Bash calls of every session and agent (71 in the background, 0 open at the window's end), booked by their `make` target through the guard's table (feature 451 T08); machine minutes, which overlap, never the wall clock; 41 refused before running; phases tied to no run: 979 (139.0 min)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| make builder-brief | 4 min |
| make file-staged | 2 min |
| make owe | 1 min |
| Bash | 1 min |
| make builder-next | 0 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| general-purpose | 29 | findings 27 |
| spec-fidelity | 17 | CHANGES REQUIRED 1, CLEAR 1, clean 2, findings 12 |
| tier-cycle | 15 | findings 22 |
| spec-amend | 3 | FAITHFUL 1, findings 2 |
| spec-cycle | 2 | FAITHFUL 2, findings 3 |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| - | - | - |

## Process signals

- gates: green 4, red 3
- spec rounds: none recorded
- plan reviews BLOCKED: 0 recorded in commits, 0 returned
- reversals (A -> B -> A): 0
- check dispatches 0 over 4854 changed lines: cascade ratio 0.00
- tasks ticked: 21 of 22

## Tripwires (FR-010) - what fired, or would have

- 05:43 red-gate
- 06:11 red-gate

## What each check cost, per changed line (4854 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| spec-fidelity | 16 | 59 min | 11621k | 162.5k | 0.003 | 2.4k |
| spec-fidelity-verify | 1 | 0 min | 54k | 2.9k | 0.000 | 0.0k |

This report took 19.4 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
