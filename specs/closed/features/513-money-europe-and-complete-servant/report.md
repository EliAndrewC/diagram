# Feature report - 513-money-europe-and-complete-servant

Written by `make feature-report F=513` from 5803 events (2026-12-23T07:20 to 2026-12-23T19:20 UTC), 71 commits, the run log and the spec.

## Where the time went

| category | time | share |
|---|---|---|
| other tool | 5 h 53 min | 51% |
| review | 1 h 28 min | 13% |
| thinking | 1 h 09 min | 10% |
| waiting: round-arbiter | 58 min | 8% |
| docs | 38 min | 6% |
| waiting: source-reader | 29 min | 4% |
| waiting: quote-check | 24 min | 3% |
| waiting: source-applicability | 16 min | 2% |
| waiting: record-format | 9 min | 1% |
| waiting: intro-check | 2 min | 0% |
| writing the spec | 2 min | 0% |
| edit | 1 min | 0% |
| waiting: translation-check | 0 min | 0% |
| dispatching: record check | 0 min | 0% |
| waiting: a background run | 0 min | 0% |

The session's own time above; its 1847 subagent tool call(s) (of 2768) are counted apart (0 by the subagent transcripts, 1847 by the hook's `by`, 0 by the agents' windows - an estimate; plan D30). The subagents' own work: 183 run(s), 4 h 13 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

| task | total | model | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | feature step | tools | background run | plan review | claims check | record/modal checks | glyph check | arbiter | other subagent | waiting on work | the GM | the GM away | idle | another feature |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 1408 | 75 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 106 | 37 | 0 | 338 | 0 | 0 | 0 | 81 | 0 | 58 | 0 | 0 | 0 | 0 | 0 | 714 |
| T03 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| all | 1408 | 75 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 106 | 37 | 0 | 338 | 0 | 0 | 0 | 81 | 0 | 58 | 0 | 0 | 0 | 0 | 0 | 714 |

| task | agents | agent minutes (overlap) | k tokens in | k tokens out | k advisor in | k advisor out | refused landings | plan re-rounds | by kind (count) |
|---|---|---|---|---|---|---|---|---|---|
| - | 184 | 269 | 38426.6 | 1024.7 | 0.0 | 0.0 | 0 | 0 | source-reader 58, source-applicability 45, record-format 28, quote-check 24, intro-check 14, round-arbiter 10, translation-check 4, general-purpose 1 |
| T03 | 1 | 2 | 401.3 | 8.1 | 0.0 | 0.0 | 0 | 0 | source-applicability 1 |
| all | 185 | 271 | 38827.8 | 1032.8 | 0.0 | 0.0 | 0 | 0 | |

the critical path: 1408 min of wall clock; beside it, the agents' own minutes summed: 271 min over 185 agents, 38827.8k tokens in and 1032.8k out (0 with no count), the advisor's own 0.0k in and 0.0k out beside them (0 with no count); rework: 0 refused landings, 0 plan re-rounds (feature 451 T10, D7)

booked by: the mark 1408 min (feature 385 T89: the task a call names, else the last named, else the mark)

the waits between turns on work, by what held them: a background shell 0 min, an agent 0 min, a monitor alone 0 min, none 0 min (feature 451 T09)

| task | runs | minutes | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | feature step | other | in the background |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 737 | 684.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 149.3 | 53.2 | 0.0 | 481.8 | 236.4 |
| all | 737 | 684.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 149.3 | 53.2 | 0.0 | 481.8 | 236.4 |

runs: 737 Bash calls of every session and agent (44 in the background, 0 open at the window's end), booked by their `make` target through the guard's table (feature 451 T08); machine minutes, which overlap, never the wall clock; 21 refused before running; phases tied to no run: 10 (9.3 min)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| Bash | 4 h 26 min |
| make apply-edits | 1 h 08 min |
| make reserve | 5 min |
| make append | 4 min |
| make source-outcome | 3 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| source-reader | 70 | clean 10, findings 48 |
| source-applicability | 46 | PASS 2, findings 44 |
| record-format | 28 | findings 28 |
| quote-check | 27 | clean 1, findings 23 |
| intro-check | 14 | clean 5, findings 9 |
| round-arbiter | 10 | findings 8 |
| translation-check | 4 | FAITHFUL 4 |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| record-format | 513a-0457 | 2 |
| source-reader | 513b-allen-prices-wages-european-cities | 2 |
| source-reader | 513b-allen-prices-wages-european-cities-source-reader-r2 | 2 |

## Process signals

- gates: none recorded
- spec rounds: none recorded
- plan reviews BLOCKED: 2 recorded in commits, 0 returned
- reversals (A -> B -> A): 0
- check dispatches 189 over 62357 changed lines: cascade ratio 0.00
- tasks ticked: 6 of 7
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 6 (0.000) tagged of 6 tasks ticked; untagged `[bugfix]` lines naming a commit: 0; unclassified: 0 (all three counted: 0 of 6 (0.000))

## Tripwires (FR-010) - what fired, or would have

- none

## What each check cost, per changed line (62357 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| quote-check | 17 | 26 min | 8472k | 156.1k | 0.000 | 0.1k |
| source-reader | 53 | 1 h 00 min | 7762k | 330.5k | 0.001 | 0.1k |
| source-applicability | 46 | 1 h 02 min | 6256k | 210.9k | 0.001 | 0.1k |
| record-format | 21 | 19 min | 3037k | 86.7k | 0.000 | 0.0k |
| intro-check | 7 | 2 min | 171k | 3.9k | 0.000 | 0.0k |
| translation-check | 4 | 1 min | 160k | 2.4k | 0.000 | 0.0k |

This report took 78.4 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
