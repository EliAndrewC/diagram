# Feature report - 512-money-materials-and-reach

Written by `make feature-report F=512` from 9840 events (2026-12-23T07:25 to 2026-12-25T01:26 UTC), 87 commits, the run log and the spec.

## Where the time went

| category | time | share |
|---|---|---|
| other tool | 8 h 26 min | 50% |
| review | 1 h 56 min | 11% |
| thinking | 1 h 53 min | 11% |
| waiting: round-arbiter | 1 h 29 min | 9% |
| waiting: source-reader | 1 h 01 min | 6% |
| docs | 51 min | 5% |
| waiting: source-applicability | 28 min | 3% |
| waiting: quote-check | 27 min | 3% |
| waiting: translation-check | 7 min | 1% |
| waiting: record-format | 6 min | 1% |
| waiting: the GM | 6 min | 1% |
| waiting: intro-check | 4 min | 0% |
| tests | 2 min | 0% |
| writing the spec | 2 min | 0% |
| feature step | 1 min | 0% |
| edit | 1 min | 0% |
| dispatching: record check | 0 min | 0% |
| waiting: a background run | 0 min | 0% |

The session's own time above; its 3418 subagent tool call(s) (of 4729) are counted apart (0 by the subagent transcripts, 3418 by the hook's `by`, 0 by the agents' windows - an estimate; plan D30). The subagents' own work: 233 run(s), 6 h 01 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

| task | total | model | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | feature step | tools | background run | plan review | claims check | record/modal checks | glyph check | arbiter | other subagent | waiting on work | the GM | the GM away | idle | another feature |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 3430 | 165 | 9 | 0 | 0 | 0 | 0 | 0 | 0 | 97 | 22 | 1 | 429 | 0 | 0 | 0 | 95 | 0 | 90 | 0 | 1 | 6 | 0 | 0 | 2515 |
| S1 | 18 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 4 | 5 | 0 | 2 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| S3 | 21 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 0 | 0 | 3 | 0 | 0 | 0 | 11 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| S2 | 105 | 8 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 25 | 17 | 0 | 38 | 0 | 0 | 0 | 9 | 0 | 8 | 0 | 0 | 0 | 0 | 0 | 0 |
| S4 | 28 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 4 | 5 | 0 | 12 | 0 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T04 | 9 | 9 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T01 | 10 | 9 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T06 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| all | 3621 | 202 | 9 | 0 | 0 | 0 | 0 | 0 | 0 | 133 | 50 | 2 | 484 | 0 | 0 | 0 | 122 | 0 | 99 | 0 | 1 | 6 | 0 | 0 | 2515 |

| task | agents | agent minutes (overlap) | k tokens in | k tokens out | k advisor in | k advisor out | refused landings | plan re-rounds | by kind (count) |
|---|---|---|---|---|---|---|---|---|---|
| - | 233 | 361 | 68824.0 | 1629.9 | 0.0 | 0.0 | 0 | 0 | source-reader 70, source-applicability 51, quote-check 33, record-format 30, translation-check 29, round-arbiter 14, intro-check 6 |
| all | 233 | 361 | 68824.0 | 1629.9 | 0.0 | 0.0 | 0 | 0 | |

the critical path: 3621 min of wall clock; beside it, the agents' own minutes summed: 361 min over 233 agents, 68824.0k tokens in and 1629.9k out (0 with no count), the advisor's own 0.0k in and 0.0k out beside them (0 with no count); rework: 0 refused landings, 0 plan re-rounds (feature 451 T10, D7)

booked by: the mark 3430 min, carried 189 min, named 3 min (feature 385 T89: the task a call names, else the last named, else the mark)

the waits between turns on work, by what held them: a background shell 1 min, an agent 0 min, a monitor alone 0 min, none 1 min (feature 451 T09)

| task | runs | minutes | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | feature step | other | in the background |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 981 | 1244.3 | 8.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 238.7 | 58.5 | 1.7 | 936.5 | 548.5 |
| T04 | 1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| T01 | 1 | 0.4 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.4 | 0.0 | 0.0 |
| T06 | 1 | 0.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.5 | 0.0 | 0.0 |
| all | 984 | 1245.2 | 8.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 238.7 | 58.5 | 2.7 | 936.5 | 548.5 |

runs: 984 Bash calls of every session and agent (67 in the background, 0 open at the window's end), booked by their `make` target through the guard's table (feature 451 T08); machine minutes, which overlap, never the wall clock; 27 refused before running; phases tied to no run: 12 (19.2 min)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| Bash | 7 h 12 min |
| make apply-edits | 56 min |
| make archive-find | 11 min |
| make reserve | 5 min |
| WebSearch | 4 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| source-reader | 82 | clean 4, findings 66 |
| source-applicability | 51 | clean 1, findings 50 |
| quote-check | 40 | clean 1, findings 32 |
| record-format | 32 | clean 2, findings 28 |
| translation-check | 29 | FAITHFUL 25, clean 2, findings 2 |
| round-arbiter | 14 | findings 12 |
| intro-check | 6 | clean 3, findings 3 |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| quote-check | 512m-r2-0470 | 2 |
| quote-check | 512m-r2-0471 | 2 |
| quote-check | 512m-r2-0472 | 2 |
| source-reader | 512c-katata-2021-tokyo-vegetables | 2 |
| source-reader | 512c-shiba-2012-sashimi | 2 |
| source-reader | 512c-uetsuki-uojiri-line | 2 |

## Process signals

- gates: none recorded
- spec rounds: none recorded
- plan reviews BLOCKED: 0 recorded in commits, 0 returned
- reversals (A -> B -> A): 0
- check dispatches 240 over 127198 changed lines: cascade ratio 0.00
- tasks ticked: 7 of 8
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 7 (0.000) tagged of 7 tasks ticked; untagged `[bugfix]` lines naming a commit: 0; unclassified: 0 (all three counted: 0 of 7 (0.000))

## Tripwires (FR-010) - what fired, or would have

- none

## What each check cost, per changed line (127198 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| source-reader | 70 | 1 h 17 min | 18673k | 487.8k | 0.001 | 0.1k |
| quote-check | 33 | 52 min | 15074k | 341.3k | 0.000 | 0.1k |
| source-applicability | 51 | 1 h 17 min | 13106k | 364.0k | 0.000 | 0.1k |
| record-format | 30 | 23 min | 5835k | 143.9k | 0.000 | 0.0k |
| translation-check | 29 | 13 min | 2369k | 76.7k | 0.000 | 0.0k |
| intro-check | 6 | 1 min | 274k | 5.2k | 0.000 | 0.0k |

This report took 81.4 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
