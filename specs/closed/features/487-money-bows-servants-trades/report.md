# Feature report - 487-money-bows-servants-trades

Written by `make feature-report F=487` from 7030 events (2026-12-14T00:14 to 2026-12-24T22:52 UTC), 103 commits, the run log and the spec.

## Where the time went

| category | time | share |
|---|---|---|
| idle (over an hour) | 21 h 23 min | - |
| other tool | 4 h 56 min | 36% |
| thinking | 3 h 38 min | 27% |
| review | 1 h 34 min | 12% |
| waiting: research-pass | 55 min | 7% |
| docs | 44 min | 5% |
| waiting: the GM | 38 min | 5% |
| waiting: round-arbiter | 23 min | 3% |
| waiting: source-reader | 18 min | 2% |
| tests | 8 min | 1% |
| waiting: a background run | 5 min | 1% |
| waiting: source-applicability | 4 min | 1% |
| waiting: quote-check | 4 min | 1% |
| edit | 2 min | 0% |
| waiting: translation-check | 2 min | 0% |
| waiting: record-format | 1 min | 0% |
| feature step | 1 min | 0% |
| dispatching: record check | 1 min | 0% |
| waiting: spec-amend | 0 min | 0% |
| dispatching: round arbiter | 0 min | 0% |
| waiting: intro-check | 0 min | 0% |
| dispatching: other subagent | 0 min | 0% |
| dispatching: spec review | 0 min | 0% |

The session's own time above; its 2002 subagent tool call(s) (of 3309) are counted apart (0 by the subagent transcripts, 1951 by the hook's `by`, 51 by the agents' windows - an estimate; plan D30). The subagents' own work: 188 run(s), 5 h 48 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

| task | total | model | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | feature step | tools | background run | plan review | claims check | record/modal checks | glyph check | arbiter | other subagent | waiting on work | the GM | the GM away | idle | another feature |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 16148 | 214 | 30 | 0 | 0 | 0 | 0 | 0 | 0 | 89 | 17 | 2 | 209 | 0 | 0 | 0 | 78 | 0 | 24 | 4 | 2 | 45 | 0 | 0 | 15433 |
| T01 | 8 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T04 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| S3 | 374 | 21 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 21 | 14 | 0 | 130 | 0 | 0 | 0 | 8 | 0 | 0 | 0 | 0 | 0 | 0 | 180 | 0 |
| T10 | 13 | 13 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T08 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| all | 16543 | 254 | 30 | 0 | 0 | 0 | 0 | 0 | 0 | 111 | 31 | 3 | 341 | 0 | 0 | 0 | 86 | 0 | 24 | 4 | 2 | 45 | 0 | 180 | 15433 |

| task | agents | agent minutes (overlap) | k tokens in | k tokens out | k advisor in | k advisor out | refused landings | plan re-rounds | by kind (count) |
|---|---|---|---|---|---|---|---|---|---|
| - | 195 | 545 | 131076.3 | 1442.4 | 2789.8 | 339.9 | 0 | 0 | source-reader 66, source-applicability 24, round-arbiter 20, quote-check 20, record-format 20, translation-check 19, research-pass 10, spec-cycle 4, spec-amend 4, intro-check 4, spec-fidelity 3, spec-fidelity-verify 1 |
| T10 | 1 | 1 | 280.2 | 3.7 | 0.0 | 0.0 | 0 | 0 | spec-fidelity 1 |
| T08 | 1 | 1 | 77.9 | 3.4 | 0.0 | 0.0 | 0 | 0 | spec-fidelity 1 |
| all | 197 | 547 | 131434.4 | 1449.5 | 2789.8 | 339.9 | 0 | 0 | |

the critical path: 16543 min of wall clock; beside it, the agents' own minutes summed: 547 min over 197 agents, 131434.4k tokens in and 1449.5k out (0 with no count), the advisor's own 2789.8k in and 339.9k out beside them (0 with no count); rework: 0 refused landings, 0 plan re-rounds (feature 451 T10, D7)

booked by: the mark 16148 min, carried 393 min, named 2 min (feature 385 T89: the task a call names, else the last named, else the mark)

the waits between turns on work, by what held them: a background shell 0 min, an agent 5 min, a monitor alone 0 min, none 2 min (feature 451 T09)

| task | runs | minutes | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | feature step | other | in the background |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 1425 | 1224.0 | 7.8 | 2.4 | 0.5 | 0.0 | 0.0 | 0.0 | 0.0 | 194.7 | 40.1 | 0.8 | 977.8 | 470.6 |
| T01 | 1 | 0.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.0 | 0.0 | 0.0 | 0.0 |
| T02 | 1 | 0.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.5 | 0.0 | 0.0 |
| T10 | 8 | 0.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.0 | 0.0 | 0.1 | 0.0 |
| T08 | 6 | 19.9 | 2.1 | 0.7 | 8.3 | 0.0 | 0.0 | 0.0 | 0.0 | 8.9 | 0.0 | 0.0 | 0.0 | 11.0 |
| all | 1441 | 1245.0 | 9.9 | 3.1 | 8.7 | 0.0 | 0.0 | 0.0 | 0.0 | 204.0 | 40.1 | 1.3 | 977.9 | 481.6 |

runs: 1441 Bash calls of every session and agent (52 in the background, 0 open at the window's end), booked by their `make` target through the guard's table (feature 451 T08); machine minutes, which overlap, never the wall clock; 31 refused before running; phases tied to no run: 908 (42.1 min)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| Bash | 3 h 58 min |
| make apply-edits | 35 min |
| make append | 7 min |
| make archive | 7 min |
| make archive-find | 6 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| source-reader | 77 | clean 2, findings 64 |
| source-applicability | 29 | clean 2, findings 22 |
| round-arbiter | 21 | CLEAR 1, FAITHFUL 4, findings 16 |
| quote-check | 20 | clean 1, findings 19 |
| record-format | 20 | clean 1, findings 19 |
| translation-check | 19 | FAITHFUL 19 |
| research-pass | 10 | findings 6 |
| spec-fidelity | 5 | CHANGES REQUIRED 1, CLEAR 2, findings 1 |
| intro-check | 4 | clean 1, findings 3 |
| spec-amend | 2 | findings 3 |
| spec-cycle | 2 | findings 1 |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| source-reader | key-gao-shouxian-jiuqing-wuliao-whole | 4 |
| source-applicability | key-morisada-manko-4-ndl | 3 |
| source-applicability | key-okazaki-2020-iseya-servants | 3 |
| source-applicability | key-suzuki-1969-hatamoto-kaho | 3 |
| source-reader | key-ball-1848-tea-cultivation-whole | 3 |
| source-reader | key-saito-1993-bakumatsu-wages-whole | 3 |
| source-reader | key-tiangong-kaiwu-hushi-whole | 3 |
| intro-check | intro | 2 |
| quote-check | q-0263 | 2 |
| quote-check | q-0360 | 2 |
| quote-check | q-0361 | 2 |
| quote-check | q-0362 | 2 |
| quote-check | q-0363 | 2 |
| quote-check | q-0364 | 2 |
| quote-check | qc-0365 | 2 |
| quote-check | qc-0366 | 2 |
| quote-check | qc-0367 | 2 |
| quote-check | qc-0368 | 2 |
| record-format | q-0263 | 2 |
| record-format | q-0360 | 2 |
| record-format | q-0361 | 2 |
| record-format | q-0362 | 2 |
| record-format | q-0363 | 2 |
| record-format | q-0364 | 2 |
| record-format | rf-0365 | 2 |
| record-format | rf-0366 | 2 |
| record-format | rf-0367 | 2 |
| record-format | rf-0368 | 2 |
| round-arbiter | arbiter-round-source-reader-q-0360-6 | 2 |
| source-applicability | key-mlit-chugen-kanazawa | 2 |
| source-applicability | key-watanabe-2011-matsue-merchant-thrift | 2 |
| source-applicability | sa | 2 |
| source-reader | key-chow-2010-mingqing-book-prices-whole | 2 |
| source-reader | key-doolittle-1865-social-life-1-whole | 2 |
| source-reader | key-fukui-1869-oku-jochu-teate-whole | 2 |
| source-reader | key-hongloumeng-gutenberg-whole | 2 |
| source-reader | key-isoda-2002-tsuyama-chugen-whole | 2 |
| source-reader | key-kawato-2020-sengoku-weapons-whole | 2 |
| source-reader | key-liu-2022-china-wages-1530-1840-whole | 2 |
| source-reader | key-nagashima-2017-farm-women-whole | 2 |
| source-reader | key-okazaki-2020-iseya-servants-whole | 2 |
| source-reader | key-suzuki-1969-hatamoto-kaho-whole | 2 |
| source-reader | key-wubian-qianji-05-whole | 2 |
| source-reader | key-zhifangdian-zhenjiang-arrows-whole | 2 |
| source-reader | sr-komonjokan-shokunin-sho | 2 |
| translation-check | q-0360 | 2 |
| translation-check | q-0361 | 2 |
| translation-check | q-0362 | 2 |
| translation-check | q-0363 | 2 |
| translation-check | q-0364 | 2 |
| translation-check | tr-0365 | 2 |
| translation-check | tr-0366 | 2 |
| translation-check | tr-0367 | 2 |
| translation-check | tr-0368 | 2 |

## Process signals

- gates: red 1
- spec rounds: none recorded
- plan reviews BLOCKED: 0 recorded in commits, 0 returned
- reversals (A -> B -> A): 0
- check dispatches 169 over 3165 changed lines: cascade ratio 0.05
- tasks ticked: 10 of 11
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 10 (0.000) tagged of 10 tasks ticked; untagged `[bugfix]` lines naming a commit: 0; unclassified: 0 (all three counted: 0 of 10 (0.000))

## Tripwires (FR-010) - what fired, or would have

- 08:27 round:source-reader|key-saito-1993-bakumatsu-wages-whole@3

## What each check cost, per changed line (3165 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| source-reader | 66 | 1 h 02 min | 9026k | 340.2k | 0.021 | 2.9k |
| quote-check | 20 | 33 min | 7859k | 165.3k | 0.006 | 2.5k |
| source-applicability | 24 | 31 min | 3940k | 130.0k | 0.008 | 1.2k |
| record-format | 20 | 13 min | 2575k | 84.0k | 0.006 | 0.8k |
| spec-fidelity | 4 | 8 min | 955k | 26.8k | 0.001 | 0.3k |
| translation-check | 19 | 10 min | 804k | 53.7k | 0.006 | 0.3k |
| spec-fidelity-verify | 1 | 2 min | 128k | 5.3k | 0.000 | 0.0k |
| intro-check | 4 | 1 min | 113k | 4.5k | 0.001 | 0.0k |

This report took 106.1 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
