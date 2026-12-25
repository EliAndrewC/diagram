# Feature report - 454-distance-and-traded-goods-prices

Written by `make feature-report F=454` from 5166 events (2026-12-07T02:23 to 2026-12-25T20:26 UTC), 152 commits, the run log and the spec.

## Where the time went

| category | time | share |
|---|---|---|
| idle (over an hour) | 9 h 46 min | - |
| thinking | 8 h 22 min | 63% |
| other tool | 2 h 20 min | 18% |
| review | 1 h 09 min | 9% |
| waiting: round-arbiter | 18 min | 2% |
| waiting: source-reader | 18 min | 2% |
| waiting: quote-check | 13 min | 2% |
| waiting: the GM | 9 min | 1% |
| waiting: source-applicability | 6 min | 1% |
| waiting: record-format | 4 min | 1% |
| docs | 4 min | 0% |
| waiting: translation-check | 3 min | 0% |
| feature step | 3 min | 0% |
| edit | 1 min | 0% |
| waiting: intro-check | 1 min | 0% |
| waiting: a background run | 1 min | 0% |
| dispatching: other subagent | 0 min | 0% |
| tests | 0 min | 0% |
| dispatching: record check | 0 min | 0% |

The session's own time above; its 1468 subagent tool call(s) (of 2488) are counted apart (0 by the subagent transcripts, 1397 by the hook's `by`, 71 by the agents' windows - an estimate; plan D30). The subagents' own work: 134 run(s), 5 h 14 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

| task | total | model | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | feature step | tools | background run | plan review | claims check | record/modal checks | glyph check | arbiter | other subagent | waiting on work | the GM | the GM away | idle | another feature |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 15766 | 221 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 76 | 7 | 3 | 144 | 0 | 0 | 0 | 45 | 0 | 18 | 25 | 23 | 9 | 0 | 0 | 15193 |
| T14 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T07 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T08 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T09 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T10 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T11 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T17 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T15 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T19 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T20 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T06 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| all | 15770 | 225 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 76 | 7 | 3 | 144 | 0 | 0 | 0 | 45 | 0 | 18 | 25 | 23 | 9 | 0 | 0 | 15193 |

| task | agents | agent minutes (overlap) | k tokens in | k tokens out | k advisor in | k advisor out | refused landings | plan re-rounds | by kind (count) |
|---|---|---|---|---|---|---|---|---|---|
| - | 124 | 211 | 43605.1 | 774.8 | 1213.7 | 217.0 | 0 | 0 | source-reader 38, translation-check 20, quote-check 18, record-format 18, source-applicability 18, round-arbiter 7, intro-check 3, research-pass 2 |
| T07 | 1 | 1 | 389.8 | 3.3 | 0.0 | 0.0 | 0 | 0 | builder 1 |
| T08 | 1 | 7 | 5156.4 | 33.4 | 0.0 | 0.0 | 0 | 0 | builder 1 |
| T09 | 1 | 3 | 754.4 | 4.7 | 0.0 | 0.0 | 0 | 0 | builder 1 |
| T10 | 1 | 5 | 2613.3 | 23.1 | 0.0 | 0.0 | 0 | 0 | builder 1 |
| T11 | 1 | 6 | 2127.0 | 16.2 | 0.0 | 0.0 | 0 | 0 | builder 1 |
| T17 | 1 | 29 | 6007.1 | 30.4 | 0.0 | 0.0 | 0 | 0 | builder 1 |
| T15 | 1 | 23 | 10127.6 | 65.4 | 0.0 | 0.0 | 0 | 0 | builder 1 |
| T19 | 1 | 6 | 869.0 | 5.8 | 0.0 | 0.0 | 0 | 0 | builder 1 |
| T20 | 1 | 11 | 5086.1 | 33.2 | 0.0 | 0.0 | 0 | 0 | builder 1 |
| T06 | 1 | 12 | 4879.6 | 32.2 | 0.0 | 0.0 | 0 | 0 | builder 1 |
| all | 134 | 314 | 81615.4 | 1022.4 | 1213.7 | 217.0 | 0 | 0 | |

the critical path: 15770 min of wall clock; beside it, the agents' own minutes summed: 314 min over 134 agents, 81615.4k tokens in and 1022.4k out (0 with no count), the advisor's own 1213.7k in and 217.0k out beside them (0 with no count); rework: 0 refused landings, 0 plan re-rounds (feature 451 T10, D7)

booked by: the mark 15766 min, carried 4 min, named 0 min (feature 385 T89: the task a call names, else the last named, else the mark)

the waits between turns on work, by what held them: a background shell 0 min, an agent 25 min, a monitor alone 0 min, none 23 min (feature 451 T09)

| task | runs | minutes | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | feature step | other | in the background |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 900 | 431.1 | 0.3 | 2.3 | 2.7 | 0.0 | 0.0 | 0.0 | 0.0 | 120.0 | 8.7 | 2.9 | 294.1 | 212.8 |
| T07 | 7 | 0.6 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.6 | 0.0 |
| T08 | 49 | 1.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.1 | 0.0 |
| T09 | 12 | 3.5 | 3.0 | 0.0 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.4 | 3.0 |
| T10 | 28 | 1.3 | 0.3 | 0.0 | 0.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.4 | 0.0 |
| T11 | 28 | 3.1 | 0.3 | 0.8 | 0.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.0 | 0.0 |
| T17 | 54 | 57.8 | 0.5 | 5.2 | 2.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 49.2 | 43.6 |
| T15 | 76 | 11.9 | 1.5 | 7.8 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.8 | 0.0 | 0.1 | 1.7 | 0.0 |
| T19 | 13 | 4.4 | 0.3 | 1.8 | 1.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.8 | 0.0 |
| T20 | 52 | 7.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.6 | 0.0 | 0.0 | 6.3 | 5.1 |
| T06 | 35 | 14.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 9.0 | 3.8 | 0.0 | 1.8 | 12.2 |
| all | 1254 | 537.1 | 6.3 | 18.0 | 8.7 | 0.0 | 0.0 | 0.0 | 0.0 | 131.3 | 12.5 | 3.0 | 357.4 | 276.7 |

runs: 1254 Bash calls of every session and agent (34 in the background, 0 open at the window's end), booked by their `make` target through the guard's table (feature 451 T08); machine minutes, which overlap, never the wall clock; 13 refused before running; phases tied to no run: 544 (64.4 min)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| Bash | 1 h 26 min |
| make apply-edits | 35 min |
| make archive | 5 min |
| make owed-done | 3 min |
| make file-staged | 3 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| source-reader | 56 | clean 5, findings 33 |
| quote-check | 28 | clean 2, findings 16 |
| record-format | 28 | clean 1, findings 17 |
| translation-check | 28 | FAITHFUL 20 |
| source-applicability | 25 | findings 18 |
| builder | 10 | findings 10 |
| round-arbiter | 7 | FAITHFUL 1, findings 6 |
| intro-check | 3 | findings 3 |
| research-pass | 2 | findings 2 |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| source-reader | key-ng-1980-amoy-network-whole | 8 |
| translation-check | q-0358 | 8 |
| quote-check | q-0358 | 6 |
| quote-check | q-0357 | 5 |
| record-format | q-0357 | 5 |
| record-format | q-0358 | 5 |
| translation-check | q-0357 | 5 |
| quote-check | q-0355 | 4 |
| quote-check | q-0356 | 4 |
| record-format | q-0355 | 4 |
| record-format | q-0356 | 4 |
| quote-check | q-0353 | 3 |
| record-format | q-0352 | 3 |
| record-format | q-0353 | 3 |
| source-applicability | key-jawiki-bezaisen | 3 |
| source-applicability | key-matsuura-2010-qing-junk-shipping | 3 |
| source-applicability | key-ng-1980-amoy-network | 3 |
| source-reader | key-canpan-bezaisen-booklet-whole | 3 |
| source-reader | key-kibe-1999-hagi-kaimai-unchin-whole | 3 |
| source-reader | key-liu-jin-shanghai-shachuan-whole | 3 |
| source-reader | key-matsuura-2010-qing-junk-shipping-whole | 3 |
| source-reader | key-nakano-iwami-kaisen-whole | 3 |
| translation-check | q-0353 | 3 |
| translation-check | q-0355 | 3 |
| intro-check | intro-0358 | 2 |
| quote-check | q-0352 | 2 |
| quote-check | q-0354 | 2 |
| record-format | q-0354 | 2 |
| round-arbiter | arbiter-batch | 2 |
| source-applicability | key-hakushika-shinshu-bansen | 2 |
| source-applicability | key-kitamae-bune-about | 2 |
| source-applicability | key-matsuura-1988-ningbo-minchuan | 2 |
| source-applicability | key-ni-2006-qi-yanhuai-haiyun | 2 |
| source-reader | key-ball-1848-tea-cultivation-whole | 2 |
| source-reader | key-chinese-repository-vol1-1832-whole | 2 |
| source-reader | key-matsuura-1988-ningbo-minchuan-whole | 2 |
| source-reader | key-nishikawa-1994-mitsui-kaminotana-whole | 2 |
| source-reader | key-qian-yong-lvyuan-conghua-whole | 2 |
| source-reader | key-qingshigao-122-caoyun-whole | 2 |
| source-reader | key-uemura-2020-kinsei-kaiun-whole | 2 |
| translation-check | q-0356 | 2 |

## Process signals

- gates: none recorded
- spec rounds: none recorded
- plan reviews BLOCKED: 1 recorded in commits, 0 returned
- reversals (A -> B -> A): 0
- check dispatches 168 over 6030 changed lines: cascade ratio 0.03
- tasks ticked: 17 of 17
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 17 (0.000) tagged of 17 tasks ticked; untagged `[bugfix]` lines naming a commit: 0; unclassified: 0 (all three counted: 0 of 17 (0.000))

## Tripwires (FR-010) - what fired, or would have

- 21:16 round:source-reader|key-ng-1980-amoy-network-whole@3
- 21:17 round:source-reader|key-matsuura-2010-qing-junk-shipping-whole@3
- 21:39 round:quote-check|q-0355@3
- 21:39 round:quote-check|q-0357@3
- 21:39 round:record-format|q-0355@3
- 21:39 round:record-format|q-0357@3
- 21:39 round:record-format|q-0358@3
- 21:39 round:translation-check|q-0357@3
- 21:42 round:quote-check|q-0358@3
- 21:45 round:translation-check|q-0358@3
- 23:09 round:translation-check|q-0357@4
- 23:10 round:translation-check|q-0358@4

## What each check cost, per changed line (6030 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| quote-check | 18 | 44 min | 11705k | 185.6k | 0.003 | 1.9k |
| source-reader | 38 | 44 min | 6270k | 218.2k | 0.006 | 1.0k |
| record-format | 18 | 16 min | 3014k | 95.9k | 0.003 | 0.5k |
| source-applicability | 18 | 24 min | 1944k | 79.0k | 0.003 | 0.3k |
| translation-check | 20 | 14 min | 1239k | 69.1k | 0.003 | 0.2k |
| intro-check | 3 | 1 min | 102k | 4.6k | 0.000 | 0.0k |

This report took 104.6 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
