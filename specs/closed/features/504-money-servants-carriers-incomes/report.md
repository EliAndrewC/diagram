# Feature report - 504-money-servants-carriers-incomes

Written by `make feature-report F=504` from 11572 events (2026-12-22T15:19 to 2026-12-24T21:21 UTC), 91 commits, the run log and the spec.

## Where the time went

| category | time | share |
|---|---|---|
| other tool | 16 h 57 min | 49% |
| idle (over an hour) | 14 h 26 min | - |
| thinking | 8 h 07 min | 23% |
| review | 3 h 21 min | 10% |
| tests | 1 h 25 min | 4% |
| waiting: round-arbiter | 1 h 01 min | 3% |
| docs | 45 min | 2% |
| waiting: quote-check | 40 min | 2% |
| waiting: source-reader | 40 min | 2% |
| waiting: record-format | 38 min | 2% |
| waiting: translation-check | 24 min | 1% |
| waiting: source-applicability | 20 min | 1% |
| waiting: the GM | 14 min | 1% |
| waiting: a background run | 8 min | 0% |
| waiting: intro-check | 4 min | 0% |
| dispatching: record check | 2 min | 0% |
| feature step | 1 min | 0% |
| writing the spec | 1 min | 0% |
| edit | 0 min | 0% |
| waiting: subagent | 0 min | 0% |
| dispatching: other subagent | 0 min | 0% |
| dispatching: spec review | 0 min | 0% |

The session's own time above; its 3666 subagent tool call(s) (of 5583) are counted apart (0 by the subagent transcripts, 3666 by the hook's `by`, 0 by the agents' windows - an estimate; plan D30). The subagents' own work: 191 run(s), 7 h 17 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

| task | total | model | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | feature step | tools | background run | plan review | claims check | record/modal checks | glyph check | arbiter | other subagent | waiting on work | the GM | the GM away | idle | another feature |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 1640 | 227 | 40 | 0 | 0 | 0 | 0 | 0 | 0 | 198 | 31 | 0 | 732 | 0 | 0 | 0 | 148 | 0 | 61 | 0 | 0 | 3 | 0 | 0 | 199 |
| T01 | 2762 | 54 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 10 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 2697 |
| T21 | 628 | 14 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 19 | 0 | 0 | 0 | 6 | 0 | 0 | 9 | 0 | 17 | 0 | 0 | 560 |
| T99 | 42 | 19 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 16 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T97 | 254 | 39 | 15 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 0 | 85 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 112 |
| T71 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T35 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T44 | 51 | 16 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 35 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T91 | 135 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 16 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 115 |
| T94 | 516 | 13 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 63 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 10 | 0 | 0 | 430 | 0 |
| T93 | 58 | 23 | 13 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 21 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T90 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T84 | 205 | 8 | 12 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 51 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 133 |
| T82 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T22 | 82 | 24 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 10 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 48 |
| T03 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T04 | 102 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 94 |
| S1 | 41 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 14 | 3 | 0 | 13 | 0 | 0 | 0 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| S2 | 45 | 16 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 4 | 5 | 0 | 14 | 0 | 0 | 0 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T05 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| all | 6570 | 469 | 87 | 0 | 0 | 0 | 0 | 0 | 0 | 219 | 42 | 4 | 1094 | 0 | 0 | 0 | 168 | 0 | 61 | 9 | 10 | 21 | 0 | 430 | 3957 |

| task | agents | agent minutes (overlap) | k tokens in | k tokens out | k advisor in | k advisor out | refused landings | plan re-rounds | by kind (count) |
|---|---|---|---|---|---|---|---|---|---|
| - | 178 | 753 | 153604.6 | 1912.4 | 0.0 | 0.0 | 0 | 0 | source-reader 40, quote-check 36, translation-check 32, record-format 27, source-applicability 15, round-arbiter 7, intro-check 6, general-purpose 4, spec-fidelity 4, research-pass 2, message-check 2, spec-fidelity-verify 1, spec-cycle 1, spec-amend 1 |
| T84 | 2 | 2 | 152.5 | 10.3 | 0.0 | 0.0 | 0 | 0 | spec-fidelity 2 |
| T03 | 7 | 18 | 3844.7 | 45.3 | 0.0 | 0.0 | 0 | 0 | quote-check 2, record-format 2, source-applicability 1, source-reader 1, round-arbiter 1 |
| T05 | 6 | 4 | 752.2 | 22.0 | 0.0 | 0.0 | 0 | 0 | source-applicability 2, record-format 1, round-arbiter 1, quote-check 1, translation-check 1 |
| all | 193 | 777 | 158354.0 | 1990.0 | 0.0 | 0.0 | 0 | 0 | |

the critical path: 6570 min of wall clock; beside it, the agents' own minutes summed: 777 min over 193 agents, 158354.0k tokens in and 1990.0k out (0 with no count), the advisor's own 0.0k in and 0.0k out beside them (0 with no count); rework: 0 refused landings, 0 plan re-rounds (feature 451 T10, D7)

booked by: carried 4908 min, the mark 1640 min, named 22 min (feature 385 T89: the task a call names, else the last named, else the mark)

the waits between turns on work, by what held them: a background shell 1 min, an agent 11 min, a monitor alone 0 min, none 10 min (feature 451 T09)

| task | runs | minutes | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | feature step | other | in the background |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 1980 | 2819.6 | 94.5 | 3.0 | 2.2 | 0.0 | 0.0 | 0.0 | 0.0 | 406.7 | 67.1 | 0.0 | 2246.2 | 1431.9 |
| T01 | 1 | 7.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 7.0 | 0.0 | 7.0 |
| T84 | 6 | 0.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 0.0 | 0.0 | 0.1 | 0.0 |
| T03 | 38 | 16.6 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 7.4 | 0.0 | 1.3 | 7.9 | 10.6 |
| T05 | 6 | 0.6 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.5 | 0.0 | 0.0 | 0.1 | 0.0 |
| all | 2031 | 2844.2 | 94.5 | 3.0 | 2.2 | 0.0 | 0.0 | 0.0 | 0.0 | 414.9 | 67.1 | 8.2 | 2254.3 | 1449.5 |

runs: 2031 Bash calls of every session and agent (147 in the background, 0 open at the window's end), booked by their `make` target through the guard's table (feature 451 T08); machine minutes, which overlap, never the wall clock; 76 refused before running; phases tied to no run: 0 (0.0 min)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| Bash | 10 h 27 min |
| make builder-checks | 3 h 46 min |
| make apply-edits | 1 h 01 min |
| make crate-checks | 40 min |
| make process-refs | 19 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| source-reader | 56 | findings 42 |
| quote-check | 43 | clean 4, findings 35 |
| translation-check | 35 | FAITHFUL 33 |
| record-format | 31 | clean 1, findings 30 |
| source-applicability | 18 | findings 19 |
| round-arbiter | 9 | findings 8 |
| intro-check | 6 | clean 3, findings 3 |
| spec-fidelity | 6 | BLOCKED 1, CHANGES REQUIRED 1, CLEAR 1, findings 1 |
| message-check | 2 | FAIL 1, PASS 1 |
| research-pass | 2 | - |
| general-purpose | 1 | FAITHFUL 2, findings 1 |
| spec-amend | 1 | - |
| spec-cycle | 1 | - |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| message-check | builder-confine-hooks | 2 |
| quote-check | q-0425 | 2 |
| round-arbiter | arbiter-batch | 2 |
| source-applicability | key-chiu-pengsheng-chongqing-boats | 2 |
| source-reader | 504a-saito | 2 |
| source-reader | 504b-0383-quote-check-r2 | 2 |
| source-reader | 504b-0384-quote-check-r2 | 2 |
| source-reader | 504b-0386-quote-check-r2 | 2 |
| source-reader | 504c-0424-r3 | 2 |
| source-reader | key-chiu-pengsheng-chongqing-boats-whole | 2 |
| translation-check | q-0425 | 2 |

## Process signals

- gates: none recorded
- spec rounds: none recorded
- plan reviews BLOCKED: 2 recorded in commits, 1 returned
- reversals (A -> B -> A): 0
- check dispatches 189 over 36810 changed lines: cascade ratio 0.01
- tasks ticked: 9 of 10
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 9 (0.000) tagged of 9 tasks ticked; untagged `[bugfix]` lines naming a commit: 0; unclassified: 0 (all three counted: 0 of 9 (0.000))

## Tripwires (FR-010) - what fired, or would have

- none

## What each check cost, per changed line (36810 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| quote-check | 40 | 53 min | 19901k | 340.1k | 0.001 | 0.5k |
| source-reader | 42 | 1 h 10 min | 14087k | 455.0k | 0.001 | 0.4k |
| source-applicability | 20 | 46 min | 9144k | 221.7k | 0.001 | 0.2k |
| record-format | 29 | 27 min | 4246k | 144.9k | 0.001 | 0.1k |
| translation-check | 30 | 12 min | 1864k | 70.0k | 0.001 | 0.1k |
| spec-fidelity | 4 | 21 min | 1699k | 47.2k | 0.000 | 0.0k |
| spec-fidelity-verify | 1 | 5 min | 301k | 5.1k | 0.000 | 0.0k |
| intro-check | 5 | 1 min | 231k | 4.5k | 0.000 | 0.0k |
| message-check | 2 | 0 min | 26k | 2.6k | 0.000 | 0.0k |

This report took 118.2 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
