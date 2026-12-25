# Feature report - 518-money-pilgrimage-medicine-and-pleasure-quarters

Written by `make feature-report F=518` from 17316 events (2026-12-23T18:42 to 2026-12-25T03:30 UTC), 119 commits, the run log and the spec.

## Where the time went

| category | time | share |
|---|---|---|
| other tool | 21 h 05 min | 55% |
| idle (over an hour) | 19 h 35 min | - |
| thinking | 3 h 27 min | 9% |
| waiting: source-reader | 3 h 06 min | 8% |
| waiting: research-pass | 2 h 12 min | 6% |
| review | 1 h 40 min | 4% |
| docs | 1 h 12 min | 3% |
| waiting: quote-check | 1 h 01 min | 3% |
| waiting: source-applicability | 59 min | 3% |
| waiting: general-purpose | 55 min | 2% |
| waiting: record-format | 48 min | 2% |
| waiting: round-arbiter | 44 min | 2% |
| waiting: translation-check | 42 min | 2% |
| waiting: intro-check | 11 min | 0% |
| waiting: the GM | 6 min | 0% |
| writing the spec | 4 min | 0% |
| edit | 3 min | 0% |
| dispatching: record check | 2 min | 0% |
| feature step | 1 min | 0% |
| waiting: a background run | 0 min | 0% |
| tests | 0 min | 0% |
| dispatching: other subagent | 0 min | 0% |
| dispatching: spec review | 0 min | 0% |

The session's own time above; its 5460 subagent tool call(s) (of 8399) are counted apart (0 by the subagent transcripts, 5460 by the hook's `by`, 0 by the agents' windows - an estimate; plan D30). The subagents' own work: 283 run(s), 9 h 31 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

| task | total | model | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | feature step | tools | background run | plan review | claims check | record/modal checks | glyph check | arbiter | other subagent | waiting on work | the GM | the GM away | idle | another feature |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 3305 | 261 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 60 | 29 | 0 | 811 | 0 | 0 | 0 | 427 | 0 | 18 | 37 | 5 | 1 | 0 | 347 | 1310 |
| T06 | 760 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 759 |
| T26 | 16 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | 5 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 1 |
| T19 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T30 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 |
| T60 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T44 | 17 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 4 | 0 | 0 | 0 | 4 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 |
| T46 | 11 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 3 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 |
| T27 | 9 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 3 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 |
| T36 | 13 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 6 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 4 |
| T39 | 13 | 11 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 |
| S1 | 37 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 7 | 4 | 0 | 5 | 0 | 0 | 0 | 8 | 0 | 0 | 0 | 0 | 6 | 0 | 0 | 0 |
| S5 | 43 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 10 | 0 | 16 | 0 | 0 | 0 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| S3 | 40 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 3 | 0 | 19 | 0 | 0 | 0 | 10 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| S2 | 54 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 9 | 20 | 0 | 16 | 0 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| S4 | 52 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 4 | 12 | 0 | 21 | 0 | 0 | 0 | 11 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| S6 | 550 | 23 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 24 | 30 | 0 | 370 | 0 | 0 | 0 | 77 | 0 | 26 | 0 | 0 | 0 | 0 | 0 | 0 |
| T07 | 6 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 |
| T05 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T10 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T23 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| all | 4939 | 346 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 111 | 108 | 1 | 1273 | 0 | 0 | 0 | 563 | 0 | 45 | 54 | 6 | 6 | 0 | 347 | 2077 |

| task | agents | agent minutes (overlap) | k tokens in | k tokens out | k advisor in | k advisor out | refused landings | plan re-rounds | by kind (count) |
|---|---|---|---|---|---|---|---|---|---|
| - | 290 | 745 | 178861.9 | 2825.7 | 0.0 | 0.0 | 0 | 0 | source-reader 86, quote-check 40, translation-check 40, record-format 40, source-applicability 40, research-pass 14, round-arbiter 11, general-purpose 10, intro-check 4, spec-fidelity 2, spec-cycle 2, Explore 1 |
| T06 | 10 | 7 | 1234.0 | 34.5 | 0.0 | 0.0 | 0 | 0 | source-applicability 5, quote-check 4, record-format 1 |
| T44 | 1 | 1 | 86.2 | 3.5 | 0.0 | 0.0 | 0 | 0 | spec-fidelity 1 |
| T36 | 1 | 4 | 1531.1 | 25.6 | 0.0 | 0.0 | 0 | 0 | general-purpose 1 |
| T23 | 1 | 18 | 1737.2 | 13.7 | 0.0 | 0.0 | 0 | 0 | spec-cycle 1 |
| all | 303 | 775 | 183450.4 | 2903.0 | 0.0 | 0.0 | 0 | 0 | |

the critical path: 4939 min of wall clock; beside it, the agents' own minutes summed: 775 min over 303 agents, 183450.4k tokens in and 2903.0k out (0 with no count), the advisor's own 0.0k in and 0.0k out beside them (0 with no count); rework: 0 refused landings, 0 plan re-rounds (feature 451 T10, D7)

booked by: the mark 3305 min, carried 1615 min, named 19 min (feature 385 T89: the task a call names, else the last named, else the mark)

the waits between turns on work, by what held them: a background shell 1 min, an agent 10 min, a monitor alone 0 min, none 6 min (feature 451 T09)

| task | runs | minutes | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | feature step | other | in the background |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 2747 | 5223.2 | 25.3 | 7.6 | 2.6 | 0.0 | 0.0 | 0.0 | 0.0 | 465.8 | 186.2 | 0.3 | 4535.3 | 3499.0 |
| T06 | 1 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 |
| T44 | 2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| T36 | 26 | 0.6 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.6 | 0.0 |
| T07 | 1 | 0.4 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.4 | 0.0 | 0.0 |
| T05 | 1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| T23 | 16 | 16.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 16.5 | 5.4 |
| all | 2794 | 5240.8 | 25.3 | 7.6 | 2.6 | 0.0 | 0.0 | 0.0 | 0.0 | 465.8 | 186.2 | 0.9 | 4552.4 | 3504.4 |

runs: 2794 Bash calls of every session and agent (184 in the background, 0 open at the window's end), booked by their `make` target through the guard's table (feature 451 T08); machine minutes, which overlap, never the wall clock; 83 refused before running; phases tied to no run: 8 (40.6 min)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| Bash | 22 h 25 min |
| make builder-checks | 36 min |
| make apply-edits | 31 min |
| make reserve | 14 min |
| make append | 9 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| source-reader | 123 | clean 2, findings 84 |
| record-format | 59 | clean 1, findings 40 |
| quote-check | 55 | PASS 3, clean 2, findings 39 |
| translation-check | 50 | FAITHFUL 40 |
| source-applicability | 45 | findings 45 |
| research-pass | 14 | findings 5 |
| round-arbiter | 11 | findings 8 |
| general-purpose | 5 | findings 5 |
| intro-check | 4 | clean 1, findings 3 |
| spec-fidelity | 2 | CLEAR 1 |
| Explore | 1 | - |
| spec-cycle | 1 | - |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| source-reader |  | 4 |
| source-reader | 518f1-nightless-city-1899-sr | 3 |
| quote-check | 518f1-0531-qc | 2 |
| quote-check | 518f1-0532-qc | 2 |
| quote-check | 518f1-0546-qc | 2 |
| quote-check | 518f1-0561-qc | 2 |
| quote-check | 518f1-0562-qc | 2 |
| record-format | 518f1-0529-rf | 2 |
| record-format | 518f1-0530-rf | 2 |
| record-format | 518f1-0531-rf | 2 |
| record-format | 518f1-0532-rf | 2 |
| record-format | 518f1-0533-rf | 2 |
| record-format | 518f1-0540-rf | 2 |
| record-format | 518f1-0561-rf | 2 |
| record-format | 518f1-0562-rf | 2 |
| source-reader | 518b-hakkenden-1-ndl-2551588 | 2 |
| source-reader | 518b-qiu-zhonglin-2008-drugs | 2 |
| source-reader | 518c-0530 | 2 |
| source-reader | 518c-0530-source-reader-c3 | 2 |
| source-reader | 518c-0547 | 2 |
| source-reader | 518c-r2-0546 | 2 |
| source-reader | 518f1-fudasashi-jawiki-sr | 2 |
| source-reader | 518f1-hakkenden-1-ndl-2551588-sr | 2 |
| source-reader | 518f1-kawato-2010-kanemi-kahei-sr | 2 |
| source-reader | 518f1-morisada-manko-21-ndl-sr | 2 |
| source-reader | 518f1-nenzi-2006-nukemairi-sr | 2 |
| source-reader | 518f1-oakura-1840-travel-diary-sr | 2 |
| source-reader | 518f1-tanigama-2009-waraji-sr | 2 |
| translation-check | 518f1-0529-tr | 2 |
| translation-check | 518f1-0530-tr | 2 |
| translation-check | 518f1-0531-tr | 2 |
| translation-check | 518f1-0532-tr | 2 |
| translation-check | 518f1-0533-tr | 2 |
| translation-check | 518f1-0540-tr | 2 |
| translation-check | 518f1-0561-tr | 2 |
| translation-check | 518f1-0562-tr | 2 |

## Process signals

- gates: none recorded
- spec rounds: none recorded
- plan reviews BLOCKED: 0 recorded in commits, 0 returned
- reversals (A -> B -> A): 0
- check dispatches 336 over 199462 changed lines: cascade ratio 0.00
- tasks ticked: 11 of 12
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 11 (0.000) tagged of 11 tasks ticked; untagged `[bugfix]` lines naming a commit: 0; unclassified: 0 (all three counted: 0 of 11 (0.000))

## Tripwires (FR-010) - what fired, or would have

- none

## What each check cost, per changed line (199462 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| source-reader | 86 | 1 h 46 min | 19897k | 660.4k | 0.000 | 0.1k |
| quote-check | 44 | 1 h 05 min | 18904k | 424.7k | 0.000 | 0.1k |
| source-applicability | 45 | 1 h 24 min | 14361k | 403.3k | 0.000 | 0.1k |
| record-format | 41 | 28 min | 7348k | 181.6k | 0.000 | 0.0k |
| translation-check | 40 | 19 min | 3076k | 112.2k | 0.000 | 0.0k |
| spec-fidelity | 2 | 7 min | 500k | 17.8k | 0.000 | 0.0k |
| intro-check | 4 | 1 min | 117k | 2.9k | 0.000 | 0.0k |

This report took 91.3 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
