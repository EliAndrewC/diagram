# Feature report - 507-money-dues-upkeep-services

Written by `make feature-report F=507` from 11366 events (2026-12-22T18:32 to 2026-12-25T01:41 UTC), 133 commits, the run log and the spec.

## Where the time went

| category | time | share |
|---|---|---|
| idle (over an hour) | 17 h 49 min | - |
| other tool | 9 h 04 min | 49% |
| thinking | 2 h 55 min | 16% |
| review | 2 h 02 min | 11% |
| waiting: source-reader | 1 h 26 min | 8% |
| docs | 42 min | 4% |
| waiting: round-arbiter | 41 min | 4% |
| waiting: quote-check | 38 min | 3% |
| waiting: record-format | 21 min | 2% |
| waiting: translation-check | 16 min | 1% |
| waiting: intro-check | 13 min | 1% |
| waiting: source-applicability | 11 min | 1% |
| tests | 3 min | 0% |
| dispatching: record check | 2 min | 0% |
| feature step | 2 min | 0% |
| writing the spec | 0 min | 0% |
| waiting: the GM | 0 min | 0% |
| waiting: spec-fidelity | 0 min | 0% |
| edit | 0 min | 0% |
| waiting: a background run | 0 min | 0% |
| dispatching: other subagent | 0 min | 0% |
| dispatching: round arbiter | 0 min | 0% |

The session's own time above; its 3999 subagent tool call(s) (of 5439) are counted apart (0 by the subagent transcripts, 3999 by the hook's `by`, 0 by the agents' windows - an estimate; plan D30). The subagents' own work: 273 run(s), 6 h 18 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

| task | total | model | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | feature step | tools | background run | plan review | claims check | record/modal checks | glyph check | arbiter | other subagent | waiting on work | the GM | the GM away | idle | another feature |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 5153 | 201 | 62 | 0 | 0 | 0 | 0 | 0 | 0 | 116 | 20 | 0 | 517 | 0 | 0 | 0 | 158 | 0 | 38 | 3 | 0 | 0 | 0 | 0 | 4037 |
| T21 | 604 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 15 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 589 |
| T35 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T34 | 100 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 93 |
| S1 | 28 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 8 | 6 | 0 | 6 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| S2 | 76 | 9 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 4 | 10 | 0 | 32 | 0 | 0 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| S3 | 58 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 11 | 8 | 0 | 26 | 0 | 0 | 0 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T07 | 2 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T09 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| all | 6021 | 228 | 62 | 1 | 0 | 0 | 0 | 0 | 0 | 139 | 44 | 2 | 596 | 0 | 0 | 0 | 186 | 0 | 38 | 3 | 1 | 0 | 0 | 0 | 4720 |

| task | agents | agent minutes (overlap) | k tokens in | k tokens out | k advisor in | k advisor out | refused landings | plan re-rounds | by kind (count) |
|---|---|---|---|---|---|---|---|---|---|
| - | 288 | 626 | 154764.7 | 2428.2 | 0.0 | 0.0 | 0 | 0 | source-reader 60, record-format 56, translation-check 55, quote-check 45, source-applicability 24, round-arbiter 13, general-purpose 10, intro-check 9, research-pass 4, spec-fidelity 4, spec-cycle 3, spec-fidelity-verify 3, spec-amend 2 |
| T01 | 3 | 8 | 1293.6 | 31.2 | 0.0 | 0.0 | 0 | 0 | round-arbiter 1, record-format 1, quote-check 1 |
| all | 291 | 634 | 156058.4 | 2459.4 | 0.0 | 0.0 | 0 | 0 | |

the critical path: 6021 min of wall clock; beside it, the agents' own minutes summed: 634 min over 291 agents, 156058.4k tokens in and 2459.4k out (0 with no count), the advisor's own 0.0k in and 0.0k out beside them (0 with no count); rework: 0 refused landings, 0 plan re-rounds (feature 451 T10, D7)

booked by: the mark 5153 min, carried 861 min, named 7 min (feature 385 T89: the task a call names, else the last named, else the mark)

the waits between turns on work, by what held them: a background shell 2 min, an agent 3 min, a monitor alone 0 min, none 1 min (feature 451 T09)

| task | runs | minutes | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | feature step | other | in the background |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 1137 | 3030.5 | 2.8 | 0.6 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1769.7 | 66.6 | 0.0 | 1190.8 | 812.3 |
| T07 | 1 | 0.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.5 | 0.0 | 0.0 |
| T09 | 2 | 1.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.0 | 0.0 | 0.0 |
| T01 | 16 | 2.8 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 2.4 | 0.0 | 0.0 | 0.5 | 0.0 |
| all | 1156 | 3034.9 | 2.8 | 0.6 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1772.1 | 66.6 | 1.5 | 1191.2 | 812.3 |

runs: 1156 Bash calls of every session and agent (77 in the background, 0 open at the window's end), booked by their `make` target through the guard's table (feature 451 T08); machine minutes, which overlap, never the wall clock; 53 refused before running; phases tied to no run: 56 (68.1 min)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| Bash | 8 h 51 min |
| make builder-checks | 14 min |
| make apply-edits | 9 min |
| make append | 8 min |
| make reserve | 8 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| source-reader | 84 | clean 1, findings 59 |
| record-format | 59 | findings 57 |
| translation-check | 56 | FAITHFUL 55 |
| quote-check | 52 | clean 2, findings 44 |
| source-applicability | 24 | findings 24 |
| round-arbiter | 14 | findings 10 |
| intro-check | 9 | clean 7, findings 2 |
| spec-fidelity | 4 | CHANGES REQUIRED 1, CLEAR 1, FAITHFUL 2 |
| research-pass | 2 | findings 1 |
| general-purpose | 1 | FAITHFUL 3 |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| quote-check | 507p-quote | 4 |
| record-format | 507p-format | 3 |
| quote-check | 507b-0441 | 2 |
| quote-check | 507b-0443 | 2 |
| quote-check | 507b-0444 | 2 |
| quote-check | 507b-0444-r2 | 2 |
| quote-check | 507c-0496 | 2 |
| quote-check | 507c-0498 | 2 |
| quote-check | 507c-0511 | 2 |
| source-reader | 507a-r2-koda-1928-nihon-keizaishi-kenkyu | 2 |

## Process signals

- gates: none recorded
- spec rounds: none recorded
- plan reviews BLOCKED: 0 recorded in commits, 0 returned
- reversals (A -> B -> A): 0
- check dispatches 284 over 242436 changed lines: cascade ratio 0.00
- tasks ticked: 9 of 10
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 9 (0.000) tagged of 9 tasks ticked; untagged `[bugfix]` lines naming a commit: 0; unclassified: 0 (all three counted: 0 of 9 (0.000))

## Tripwires (FR-010) - what fired, or would have

- none

## What each check cost, per changed line (242436 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| source-applicability | 24 | 1 h 11 min | 13055k | 308.8k | 0.000 | 0.1k |
| quote-check | 38 | 52 min | 12609k | 343.2k | 0.000 | 0.1k |
| source-reader | 53 | 1 h 03 min | 8563k | 349.9k | 0.000 | 0.0k |
| record-format | 45 | 41 min | 7004k | 161.2k | 0.000 | 0.0k |
| translation-check | 37 | 23 min | 2394k | 77.1k | 0.000 | 0.0k |
| spec-fidelity | 4 | 9 min | 2288k | 58.1k | 0.000 | 0.0k |
| spec-fidelity-verify | 3 | 7 min | 1418k | 44.0k | 0.000 | 0.0k |
| intro-check | 8 | 1 min | 189k | 4.4k | 0.000 | 0.0k |

This report took 163.0 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
