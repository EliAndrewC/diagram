# Feature report - 500-task-procedures-by-kind-4

Written by `make feature-report F=500` from 2102 events (2026-12-21T02:18 to 2026-12-21T03:39 UTC), 9 commits, the run log and the spec.

## Where the time went

| category | time | share |
|---|---|---|
| other tool | 3 h 00 min | 46% |
| thinking | 1 h 49 min | 28% |
| waiting: spec-cycle | 1 h 07 min | 17% |
| tests | 31 min | 8% |
| edit | 3 min | 1% |
| waiting: a background run | 2 min | 0% |
| review | 2 min | 0% |
| waiting: message-check | 0 min | 0% |
| dispatching: spec review | 0 min | 0% |

The session's own time above; its 153 subagent tool call(s) (of 975) are counted apart (0 by the subagent transcripts, 146 by the hook's `by`, 7 by the agents' windows - an estimate; plan D30). The subagents' own work: 36 run(s), 34 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

| task | total | model | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | feature step | tools | background run | plan review | claims check | record/modal checks | glyph check | arbiter | other subagent | waiting on work | the GM | the GM away | idle | another feature |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 134 | 21 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 57 | 0 | 14 | 0 | 0 | 0 | 0 | 23 | 0 | 0 | 0 | 0 | 0 |
| T01 | 14 | 2 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 11 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T02 | 20 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 17 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T38 | 7 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T59 | 43 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 30 | 0 | 3 | 0 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 |
| T62 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T47 | 16 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 10 | 0 | 0 | 0 | 0 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 |
| T03 | 11 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 8 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 |
| T37 | 12 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 9 | 0 | 0 | 0 | 0 | 0 |
| T70 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T26 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T68 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 |
| T67 | 16 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 7 | 0 | 4 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 |
| T69 | 7 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T72 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T74 | 10 | 6 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T17 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T16 | 48 | 16 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 26 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T18 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T25 | 26 | 11 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 12 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T56 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T44 | 14 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 8 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T71 | 6 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T19 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T20 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| all | 393 | 93 | 31 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 198 | 0 | 24 | 0 | 0 | 0 | 0 | 43 | 3 | 0 | 0 | 0 | 0 |

| task | agents | agent minutes | k tokens in | k tokens out | k advisor in | k advisor out | refused landings | plan re-rounds | by kind (count) |
|---|---|---|---|---|---|---|---|---|---|
| - | 33 | 33 | 3146.1 | 99.0 | 87.6 | 17.0 | 0 | 0 | close-out-runner 18, verdict-apply 4, process-format 3, spec-fidelity 2, spec-cycle 1, spec-amend 1, spec-fidelity-verify 1, fix-reader 1, process-drift 1, message-check 1 |
| T01 | 1 | 1 | 74.1 | 3.9 | 0.0 | 0.0 | 0 | 0 | spec-fidelity 1 |
| T02 | 1 | 0 | 74.6 | 2.8 | 0.0 | 0.0 | 0 | 0 | spec-fidelity 1 |
| all | 35 | 34 | 3294.8 | 105.6 | 87.6 | 17.0 | 0 | 0 | |

the critical path: 393 min of wall clock; beside it, the agents' own minutes summed: 34 min over 35 agents, 3294.8k tokens in and 105.6k out (0 with no count), the advisor's own 87.6k in and 17.0k out beside them (0 with no count); rework: 0 refused landings, 0 plan re-rounds (feature 451 T10, D7)

booked by: carried 248 min, the mark 134 min, named 11 min (feature 385 T89: the task a call names, else the last named, else the mark)

the waits between turns on work, by what held them: a background shell 0 min, an agent 0 min, a monitor alone 0 min, none 3 min (feature 451 T09)

| task | runs | minutes | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | feature step | other | in the background |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 751 | 294.1 | 47.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.5 | 0.0 | 0.9 | 244.7 | 44.0 |
| T01 | 5 | 2.2 | 0.0 | 0.0 | 2.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| T02 | 5 | 1.5 | 0.0 | 0.0 | 1.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.0 | 0.0 | 0.0 | 0.0 |
| all | 761 | 297.8 | 47.1 | 0.0 | 3.5 | 0.0 | 0.0 | 0.0 | 0.0 | 1.7 | 0.0 | 0.9 | 244.7 | 44.0 |

runs: 761 Bash calls of every session and agent (15 in the background, 0 open at the window's end), booked by their `make` target through the guard's table (feature 451 T08); machine minutes, which overlap, never the wall clock; 24 refused before running; phases tied to no run: 69 (11.2 min)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| make builder-checks | 1 h 50 min |
| Bash | 36 min |
| make wait-reply | 33 min |
| make lint-fix | 11 min |
| make builder-done | 5 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| spec-fidelity | 5 | CLEAR 3, findings 1 |
| message-check | 1 | PASS 1 |
| spec-amend | 1 | FAITHFUL 1, findings 1 |
| spec-cycle | 1 | FAITHFUL 2 |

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
- check dispatches 0 over 134 changed lines: cascade ratio 0.00
- tasks ticked: 1 of 2
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 1 (0.000) tagged of 1 tasks ticked; untagged `[bugfix]` lines naming a commit: 0; unclassified: 0 (all three counted: 0 of 1 (0.000))

## Tripwires (FR-010) - what fired, or would have

- none

## What each check cost, per changed line (134 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| spec-fidelity | 4 | 4 min | 548k | 18.0k | 0.030 | 4.1k |
| spec-fidelity-verify | 1 | 1 min | 474k | 7.7k | 0.007 | 3.5k |
| process-drift | 1 | 2 min | 173k | 11.2k | 0.007 | 1.3k |
| process-format | 3 | 2 min | 110k | 13.4k | 0.022 | 0.8k |
| message-check | 1 | 0 min | 14k | 0.3k | 0.007 | 0.1k |

This report took 69.6 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
