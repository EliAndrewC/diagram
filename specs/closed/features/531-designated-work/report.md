# Feature report - 531-designated-work

Written by `make feature-report F=531` from 3472 events (2026-12-27T14:37 to 2026-12-27T16:01 UTC), 17 commits, the run log and the spec.

## Where the time went

| category | time | share |
|---|---|---|
| thinking | 1 h 53 min | 39% |
| other tool | 1 h 18 min | 27% |
| waiting: a background run | 40 min | 14% |
| tests | 26 min | 9% |
| waiting: spec-fidelity | 13 min | 5% |
| waiting: measure-reader | 6 min | 2% |
| waiting: round-arbiter | 4 min | 1% |
| feature step | 3 min | 1% |
| review | 2 min | 1% |
| waiting: message-check | 2 min | 1% |
| docs | 1 min | 0% |
| waiting: the GM | 1 min | 0% |
| waiting: subagent | 0 min | 0% |
| dispatching: spec review | 0 min | 0% |
| edit | 0 min | 0% |
| dispatching: other subagent | 0 min | 0% |
| dispatching: round arbiter | 0 min | 0% |

The session's own time above; its 358 subagent tool call(s) (of 1704) are counted apart (0 by the subagent transcripts, 358 by the hook's `by`, 0 by the agents' windows - an estimate; plan D30). The subagents' own work: 26 run(s), 1 h 00 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

| task | total | model | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | feature step | tools | background run | plan review | claims check | record/modal checks | glyph check | arbiter | other subagent | waiting on work | the GM | the GM away | idle | another feature |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 27 | 7 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 13 | 0 | 0 | 0 |
| S1911 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T01 | 63 | 22 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 1 | 9 | 28 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T02 | 18 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 0 | 0 | 0 |
| T16 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 |
| S2118 | 14 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 8 | 0 | 0 | 0 | 0 | 0 |
| S2126 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T09 | 26 | 12 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 7 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| S1059 | 16 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 8 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 |
| S1772 | 8 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 2 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 |
| S177 | 11 | 3 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| S1774 | 38 | 11 | 8 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 13 | 0 | 5 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 |
| S1776 | 16 | 7 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T12 | 20 | 7 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 8 | 0 | 2 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 |
| S1811 | 3 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| S2134 | 9 | 4 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T19 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T03 | 10 | 3 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| S1901 | 5 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| S2117 | 4 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| all | 290 | 101 | 27 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 0 | 2 | 79 | 32 | 13 | 0 | 0 | 0 | 3 | 13 | 0 | 17 | 0 | 0 | 0 |

| task | agents | agent minutes (overlap) | k tokens in | k tokens out | k advisor in | k advisor out | refused landings | plan re-rounds | by kind (count) |
|---|---|---|---|---|---|---|---|---|---|
| - | 11 | 46 | 13572.2 | 207.2 | 0.0 | 0.0 | 0 | 0 | spec-fidelity 3, spec-fidelity-verify 3, spec-cycle 1, spec-amend 1, round-arbiter 1, measure-reader 1, message-check 1 |
| T01 | 1 | 2 | 920.8 | 12.7 | 0.0 | 0.0 | 0 | 0 | spec-fidelity 1 |
| T02 | 3 | 3 | 915.4 | 19.8 | 0.0 | 0.0 | 0 | 1 | spec-fidelity 2, round-arbiter 1 |
| S1059 | 3 | 5 | 1588.6 | 25.2 | 0.0 | 0.0 | 0 | 0 | spec-fidelity 2, round-arbiter 1 |
| S1772 | 1 | 2 | 437.3 | 9.5 | 0.0 | 0.0 | 0 | 0 | spec-fidelity 1 |
| S2134 | 1 | 1 | 422.1 | 7.3 | 0.0 | 0.0 | 0 | 0 | spec-fidelity 1 |
| T03 | 2 | 2 | 772.1 | 12.5 | 0.0 | 0.0 | 0 | 1 | spec-fidelity 2 |
| all | 22 | 61 | 18628.5 | 294.3 | 0.0 | 0.0 | 0 | 2 | |

the critical path: 290 min of wall clock; beside it, the agents' own minutes summed: 61 min over 22 agents, 18628.5k tokens in and 294.3k out (0 with no count), the advisor's own 0.0k in and 0.0k out beside them (0 with no count); rework: 0 refused landings, 2 plan re-rounds (feature 451 T10, D7)

booked by: carried 253 min, the mark 27 min, named 10 min (feature 385 T89: the task a call names, else the last named, else the mark)

the waits between turns on work, by what held them: a background shell 32 min, an agent 10 min, a monitor alone 0 min, none 0 min (feature 451 T09)

| task | runs | minutes | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | feature step | other | in the background |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 1367 | 219.9 | 31.8 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.5 | 0.2 | 2.4 | 184.9 | 121.8 |
| T01 | 25 | 0.8 | 0.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.4 | 0.0 | 0.0 | 0.1 | 0.0 |
| T02 | 34 | 0.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.8 | 0.0 | 0.0 | 0.1 | 0.0 |
| S1059 | 39 | 1.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.6 | 0.0 |
| S1772 | 13 | 0.6 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.6 | 0.0 |
| S2134 | 17 | 0.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.3 | 0.0 |
| T03 | 26 | 1.4 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.0 | 0.0 | 0.0 | 0.4 | 0.0 |
| all | 1521 | 225.7 | 32.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 2.8 | 0.2 | 2.4 | 188.1 | 121.8 |

runs: 1521 Bash calls of every session and agent (35 in the background, 3 open at the window's end), booked by their `make` target through the guard's table (feature 451 T08); machine minutes, which overlap, never the wall clock; 107 refused before running; phases tied to no run: 81 (6.3 min)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| Bash | 34 min |
| make builder-checks | 19 min |
| make wait-reply | 12 min |
| make guard-messages | 4 min |
| make builder-done | 3 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| spec-fidelity | 17 | BLOCKED 6, CLEAR 4 |
| round-arbiter | 3 | CLEAR 1, findings 2 |
| spec-fidelity-verify | 2 | FAITHFUL 1, findings 1 |
| measure-reader | 1 | findings 1 |
| message-check | 1 | PASS 1 |
| spec-amend | 1 | FAITHFUL 2, findings 4 |
| spec-cycle | 1 | FAITHFUL 1 |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| spec-fidelity | plan-531-designated-work-T02-a00c02e1 | 2 |
| spec-fidelity | plan-531-designated-work-T03-4ab9c28f | 2 |

## Process signals

- gates: none recorded
- spec rounds: none recorded
- plan reviews BLOCKED: 2 recorded in commits, 6 returned
- reversals (A -> B -> A): 0
- check dispatches 0 over 355 changed lines: cascade ratio 0.00
- tasks ticked: 2 of 3
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 2 (0.000) tagged of 2 tasks ticked; untagged `[bugfix]` lines naming a commit: 0; unclassified: 0 (all three counted: 0 of 2 (0.000))

## Tripwires (FR-010) - what fired, or would have

- none

## What each check cost, per changed line (355 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| spec-fidelity | 12 | 26 min | 9526k | 164.7k | 0.034 | 26.8k |
| spec-fidelity-verify | 3 | 2 min | 468k | 14.9k | 0.008 | 1.3k |
| message-check | 1 | 0 min | 14k | 0.7k | 0.003 | 0.0k |

This report took 59.4 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
