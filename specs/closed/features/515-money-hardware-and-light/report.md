# Feature report - 515-money-hardware-and-light

Written by `make feature-report F=515` from 9159 events (2026-12-23T13:21 to 2026-12-25T00:44 UTC), 89 commits, the run log and the spec.

## Where the time went

| category | time | share |
|---|---|---|
| other tool | 5 h 27 min | 43% |
| thinking | 2 h 47 min | 22% |
| review | 1 h 53 min | 15% |
| waiting: source-reader | 45 min | 6% |
| docs | 35 min | 5% |
| waiting: source-applicability | 18 min | 2% |
| waiting: round-arbiter | 13 min | 2% |
| waiting: record-format | 10 min | 1% |
| waiting: quote-check | 10 min | 1% |
| waiting: translation-check | 8 min | 1% |
| edit | 6 min | 1% |
| feature step | 4 min | 0% |
| writing the spec | 2 min | 0% |
| waiting: intro-check | 1 min | 0% |
| dispatching: record check | 0 min | 0% |
| waiting: a background run | 0 min | 0% |

The session's own time above; its 2866 subagent tool call(s) (of 4524) are counted apart (0 by the subagent transcripts, 2866 by the hook's `by`, 0 by the agents' windows - an estimate; plan D30). The subagents' own work: 131 run(s), 3 h 35 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

| task | total | model | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | feature step | tools | background run | plan review | claims check | record/modal checks | glyph check | arbiter | other subagent | waiting on work | the GM | the GM away | idle | another feature |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 568 | 144 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 36 | 23 | 0 | 204 | 0 | 0 | 0 | 50 | 0 | 13 | 0 | 0 | 0 | 0 | 0 | 98 |
| S1 | 76 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 27 | 2 | 0 | 22 | 0 | 0 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| S3 | 70 | 10 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 27 | 11 | 0 | 16 | 0 | 0 | 0 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| S2 | 55 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 4 | 6 | 0 | 35 | 0 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| S4 | 86 | 8 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 22 | 6 | 0 | 39 | 0 | 0 | 0 | 11 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T05 | 14 | 8 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T03 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T07 | 4 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| all | 875 | 183 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 117 | 48 | 7 | 316 | 0 | 0 | 0 | 92 | 0 | 13 | 0 | 0 | 0 | 0 | 0 | 99 |

| task | agents | agent minutes (overlap) | k tokens in | k tokens out | k advisor in | k advisor out | refused landings | plan re-rounds | by kind (count) |
|---|---|---|---|---|---|---|---|---|---|
| - | 131 | 215 | 50813.2 | 1190.6 | 0.0 | 0.0 | 0 | 0 | translation-check 34, quote-check 33, record-format 26, source-reader 19, source-applicability 14, round-arbiter 3, intro-check 2 |
| all | 131 | 215 | 50813.2 | 1190.6 | 0.0 | 0.0 | 0 | 0 | |

the critical path: 875 min of wall clock; beside it, the agents' own minutes summed: 215 min over 131 agents, 50813.2k tokens in and 1190.6k out (0 with no count), the advisor's own 0.0k in and 0.0k out beside them (0 with no count); rework: 0 refused landings, 0 plan re-rounds (feature 451 T10, D7)

booked by: the mark 568 min, carried 304 min, named 3 min (feature 385 T89: the task a call names, else the last named, else the mark)

the waits between turns on work, by what held them: a background shell 3 min, an agent 0 min, a monitor alone 0 min, none 0 min (feature 451 T09)

| task | runs | minutes | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | feature step | other | in the background |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 826 | 797.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 155.0 | 75.9 | 5.5 | 561.3 | 364.2 |
| T05 | 1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| T03 | 1 | 0.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.5 | 0.0 | 0.0 |
| T07 | 2 | 0.6 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.6 | 0.0 | 0.0 |
| all | 830 | 798.8 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 155.0 | 75.9 | 6.7 | 561.3 | 364.2 |

runs: 830 Bash calls of every session and agent (54 in the background, 0 open at the window's end), booked by their `make` target through the guard's table (feature 451 T08); machine minutes, which overlap, never the wall clock; 27 refused before running; phases tied to no run: 0 (0.0 min)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| Bash | 4 h 37 min |
| make apply-edits | 24 min |
| make reserve | 10 min |
| Read | 6 min |
| make archive | 6 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| translation-check | 40 | FAITHFUL 34 |
| quote-check | 38 | findings 33 |
| record-format | 32 | findings 26 |
| source-reader | 29 | findings 19 |
| source-applicability | 14 | clean 1, findings 13 |
| round-arbiter | 3 | findings 4 |
| intro-check | 2 | clean 1, findings 1 |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| source-applicability | 515a-sa-r2-1 | 2 |
| source-applicability | 515a-sa-r2-2 | 2 |
| source-applicability | 515a-saB1 | 2 |
| source-applicability | 515a-saB2 | 2 |
| source-reader | 515a-0499 | 2 |
| source-reader | 515a-0514-sr | 2 |

## Process signals

- gates: none recorded
- spec rounds: none recorded
- plan reviews BLOCKED: 0 recorded in commits, 0 returned
- reversals (A -> B -> A): 0
- check dispatches 155 over 211347 changed lines: cascade ratio 0.00
- tasks ticked: 7 of 8
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 7 (0.000) tagged of 7 tasks ticked; untagged `[bugfix]` lines naming a commit: 0; unclassified: 0 (all three counted: 0 of 7 (0.000))

## Tripwires (FR-010) - what fired, or would have

- none

## What each check cost, per changed line (211347 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| quote-check | 33 | 54 min | 15332k | 339.8k | 0.000 | 0.1k |
| source-reader | 19 | 41 min | 10928k | 264.0k | 0.000 | 0.1k |
| source-applicability | 14 | 38 min | 8072k | 201.1k | 0.000 | 0.0k |
| record-format | 26 | 22 min | 5610k | 136.4k | 0.000 | 0.0k |
| translation-check | 34 | 16 min | 1945k | 80.3k | 0.000 | 0.0k |
| intro-check | 2 | 1 min | 87k | 3.0k | 0.000 | 0.0k |

This report took 54.4 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
