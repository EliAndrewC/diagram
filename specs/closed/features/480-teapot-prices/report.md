# Feature report - 480-teapot-prices

Written by `make feature-report F=480` from 6014 events (2026-12-07T02:23 to 2026-12-24T22:10 UTC), 57 commits, the run log and the spec.

## Where the time went

| category | time | share |
|---|---|---|
| idle (over an hour) | 182 h 46 min | - |
| thinking | 6 h 14 min | 44% |
| other tool | 3 h 09 min | 22% |
| waiting: a background run | 2 h 14 min | 16% |
| review | 27 min | 3% |
| waiting: source-reader | 25 min | 3% |
| waiting: quote-check | 22 min | 3% |
| waiting: source-applicability | 12 min | 1% |
| tests | 10 min | 1% |
| waiting: subagent | 7 min | 1% |
| waiting: the GM | 7 min | 1% |
| waiting: builder | 7 min | 1% |
| docs | 7 min | 1% |
| waiting: spec-amend | 6 min | 1% |
| waiting: spec-fidelity | 5 min | 1% |
| waiting: spec-fidelity-verify | 3 min | 0% |
| feature step | 3 min | 0% |
| waiting: record-format | 2 min | 0% |
| edit | 2 min | 0% |
| waiting: spec-cycle | 1 min | 0% |
| waiting: round-arbiter | 1 min | 0% |
| waiting: translation-check | 1 min | 0% |
| dispatching: spec review | 0 min | 0% |
| waiting: intro-check | 0 min | 0% |
| dispatching: other subagent | 0 min | 0% |
| waiting: escalation-check | 0 min | 0% |
| dispatching: round arbiter | 0 min | 0% |
| dispatching: record check | 0 min | 0% |

The session's own time above; its 1622 subagent tool call(s) (of 2794) are counted apart (0 by the subagent transcripts, 1420 by the hook's `by`, 202 by the agents' windows - an estimate; plan D30). The subagents' own work: 101 run(s), 5 h 56 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

| task | total | model | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | feature step | tools | background run | plan review | claims check | record/modal checks | glyph check | arbiter | other subagent | waiting on work | the GM | the GM away | idle | another feature |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 21100 | 228 | 17 | 32 | 12 | 0 | 0 | 0 | 0 | 27 | 7 | 1 | 208 | 503 | 7 | 0 | 32 | 0 | 4 | 105 | 6 | 22 | 0 | 0 | 19889 |
| T10 | 4685 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 44 | 0 | 0 | 10 | 0 | 4630 |
| T05 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T04 | 5 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T35 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T48 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T53 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T66 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T32 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T34 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T78 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T93 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T91 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T97 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T03 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T08 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T07 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T488 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T522 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T560 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T58 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T513 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T518 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| all | 25793 | 230 | 17 | 32 | 12 | 0 | 0 | 0 | 0 | 28 | 7 | 6 | 209 | 503 | 8 | 0 | 32 | 0 | 4 | 149 | 6 | 22 | 10 | 0 | 24519 |

| task | agents | agent minutes (overlap) | k tokens in | k tokens out | k advisor in | k advisor out | refused landings | plan re-rounds | by kind (count) |
|---|---|---|---|---|---|---|---|---|---|
| - | 93 | 25407 | 77214.1 | 908.7 | 3256.5 | 438.5 | 16 | 0 | source-reader 21, spec-fidelity 14, spec-amend 12, source-applicability 9, spec-cycle 6, record-format 6, spec-fidelity-verify 5, translation-check 5, builder 4, research-pass 3, round-arbiter 3, quote-check 3, intro-check 1, escalation-check 1 |
| T10 | 1 | 1 | 67.1 | 2.5 | 0.0 | 0.0 | 0 | 0 | spec-fidelity 1 |
| T04 | 1 | 0 | 63.2 | 2.4 | 0.0 | 0.0 | 0 | 0 | spec-fidelity 1 |
| T35 | 1 | 36 | 10665.9 | 37.7 | 0.0 | 0.0 | 0 | 0 | builder 1 |
| T48 | 1 | 0 | 16.1 | 0.5 | 0.0 | 0.0 | 0 | 0 | message-check 1 |
| T53 | 2 | 10 | 1778.2 | 10.5 | 0.0 | 0.0 | 0 | 0 | builder 1, message-check 1 |
| T66 | 1 | 17 | 4890.7 | 19.8 | 0.0 | 0.0 | 0 | 0 | builder 1 |
| T32 | 3 | 4 | 1772.3 | 29.2 | 0.0 | 0.0 | 0 | 0 | Explore 3 |
| T34 | 16 | 59 | 23709.0 | 217.5 | 0.0 | 0.0 | 0 | 0 | measure-reader 15, builder 1 |
| T78 | 2 | 4 | 1141.1 | 10.1 | 0.0 | 0.0 | 0 | 0 | builder 2 |
| T93 | 1 | 12 | 3399.6 | 24.4 | 0.0 | 0.0 | 0 | 0 | builder 1 |
| T91 | 1 | 4 | 997.2 | 5.1 | 0.0 | 0.0 | 0 | 0 | builder 1 |
| T97 | 2 | 5 | 1656.1 | 11.0 | 0.0 | 0.0 | 0 | 0 | builder 1, message-check 1 |
| T03 | 1 | 3 | 1583.8 | 16.1 | 0.0 | 0.0 | 0 | 0 | builder 1 |
| T08 | 1 | 1 | 68.6 | 3.4 | 0.0 | 0.0 | 0 | 0 | spec-fidelity 1 |
| T07 | 2 | 45 | 11323.7 | 44.4 | 0.0 | 0.0 | 0 | 0 | spec-fidelity 1, builder 1 |
| T488 | 1 | 1 | 91.0 | 5.7 | 0.0 | 0.0 | 0 | 0 | spec-fidelity 1 |
| T522 | 1 | 1 | 86.3 | 3.7 | 0.0 | 0.0 | 0 | 0 | spec-fidelity 1 |
| T560 | 1 | 1 | 108.2 | 3.7 | 0.0 | 0.0 | 0 | 0 | spec-fidelity 1 |
| T58 | 1 | 1 | 74.5 | 2.7 | 0.0 | 0.0 | 0 | 0 | spec-fidelity 1 |
| T513 | 0 | 0 | - | - | - | - | 12 | 0 |  |
| T518 | 0 | 0 | - | - | - | - | 12 | 0 |  |
| all | 133 | 25609 | 140706.7 | 1358.9 | 3256.5 | 438.5 | 28 | 0 | |

the critical path: 25793 min of wall clock; beside it, the agents' own minutes summed: 25609 min over 133 agents, 140706.7k tokens in and 1358.9k out (1 with no count), the advisor's own 3256.5k in and 438.5k out beside them (1 with no count); rework: 28 refused landings, 0 plan re-rounds (feature 451 T10, D7)

booked by: the mark 21100 min, carried 4690 min, named 3 min (feature 385 T89: the task a call names, else the last named, else the mark)

the waits between turns on work, by what held them: a background shell 508 min, an agent 159 min, a monitor alone 0 min, none 6 min (feature 451 T09)

| task | runs | minutes | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | feature step | other | in the background |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 1706 | 1850.8 | 35.2 | 37.6 | 12.4 | 0.0 | 0.0 | 0.0 | 0.0 | 28.2 | 6.4 | 4.2 | 1726.9 | 1436.5 |
| T10 | 5 | 0.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 |
| T04 | 4 | 0.4 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.2 | 0.0 | 0.0 |
| T91 | 9 | 2.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 2.3 | 0.0 |
| T03 | 20 | 0.4 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.4 | 0.0 |
| T08 | 5 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 |
| T07 | 79 | 63.8 | 17.6 | 8.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.0 | 0.0 | 37.1 | 35.0 |
| T488 | 3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| T522 | 3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| T560 | 3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| T58 | 2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| all | 1839 | 1918.0 | 52.7 | 46.4 | 12.4 | 0.0 | 0.0 | 0.0 | 0.0 | 28.7 | 6.4 | 4.5 | 1766.8 | 1471.5 |

runs: 1839 Bash calls of every session and agent (48 in the background, 0 open at the window's end), booked by their `make` target through the guard's table (feature 451 T08); machine minutes, which overlap, never the wall clock; 55 refused before running; phases tied to no run: 860 (333.9 min)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| make builder-checks | 48 min |
| Bash | 48 min |
| make apply-edits | 16 min |
| make crate-checks | 15 min |
| make guard-messages | 8 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| spec-fidelity | 29 | CHANGES REQUIRED 2, CLEAR 11, findings 7 |
| source-reader | 24 | clean 2, findings 19 |
| measure-reader | 15 | - |
| source-applicability | 11 | clean 2, findings 7 |
| builder | 10 | findings 4 |
| spec-amend | 10 | FAITHFUL 2, clean 1, findings 9 |
| record-format | 6 | findings 5 |
| translation-check | 5 | FAITHFUL 5 |
| quote-check | 4 | findings 3 |
| round-arbiter | 4 | FAITHFUL 1, findings 2 |
| spec-cycle | 4 | FAITHFUL 2, findings 6 |
| research-pass | 3 | findings 2 |
| message-check | 2 | - |
| escalation-check | 1 | findings 1 |
| intro-check | 1 | findings 1 |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| record-format | q-0359 | 6 |
| translation-check | q-0359 | 5 |
| quote-check | q-0359 | 4 |
| source-reader | key-rinseishi-booklet-9-kashimo-whole | 3 |
| source-reader | key-takabe-2012-tokoname-ryutsu-whole | 3 |
| source-applicability | key-takabe-2014-tokoname-kama | 2 |
| source-applicability | key-tokoname-tounomori-kiso-chishiki-kohen | 2 |
| source-applicability | key-zhang-dai-taoan-mengyi-2 | 2 |
| source-applicability | key-zhou-gaoqi-yangxian-minghuxi | 2 |
| source-reader | key-handa-museum-otsukawa-1842-prices-whole | 2 |
| source-reader | key-wang-chongyun-huizhou-yanshang-whole | 2 |

## Process signals

- gates: none recorded
- spec rounds: none recorded
- plan reviews BLOCKED: 0 recorded in commits, 0 returned
- reversals (A -> B -> A): 0
- check dispatches 51 over 531 changed lines: cascade ratio 0.10
- tasks ticked: 9 of 10
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 9 (0.000) tagged of 9 tasks ticked; untagged `[bugfix]` lines naming a commit: 0; unclassified: 0 (all three counted: 0 of 9 (0.000))

## Tripwires (FR-010) - what fired, or would have

- 23:40 round:record-format|q-0359@3
- 23:40 round:translation-check|q-0359@3
- 23:57 round:record-format|q-0359@4
- 23:57 round:translation-check|q-0359@4
- 23:57 round:quote-check|q-0359@3
- 00:05 round:record-format|q-0359@5
- 00:05 round:translation-check|q-0359@5

## What each check cost, per changed line (531 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| spec-fidelity | 21 | 1 h 08 min | 19932k | 206.5k | 0.040 | 37.5k |
| quote-check | 3 | 17 min | 4656k | 46.4k | 0.006 | 8.8k |
| source-reader | 21 | 17 min | 2777k | 101.8k | 0.040 | 5.2k |
| source-applicability | 9 | 17 min | 1499k | 58.4k | 0.017 | 2.8k |
| spec-fidelity-verify | 5 | 16 min | 1317k | 38.5k | 0.009 | 2.5k |
| record-format | 5 | 3 min | 749k | 20.3k | 0.009 | 1.4k |
| translation-check | 5 | 2 min | 289k | 12.0k | 0.009 | 0.5k |
| escalation-check | 1 | 1 min | 149k | 3.8k | 0.002 | 0.3k |
| message-check | 3 | 1 min | 50k | 2.6k | 0.006 | 0.1k |
| intro-check | 1 | 0 min | 23k | 1.8k | 0.002 | 0.0k |

This report took 95.4 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
