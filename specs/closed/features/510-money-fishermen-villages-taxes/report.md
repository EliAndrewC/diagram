# Feature report - 510-money-fishermen-villages-taxes

Written by `make feature-report F=510` from 7868 events (2026-12-23T01:15 to 2026-12-25T01:59 UTC), 120 commits, the run log and the spec.

## Where the time went

| category | time | share |
|---|---|---|
| other tool | 8 h 18 min | 40% |
| thinking | 3 h 10 min | 15% |
| review | 2 h 12 min | 11% |
| idle (over an hour) | 1 h 51 min | - |
| waiting: round-arbiter | 1 h 49 min | 9% |
| docs | 1 h 43 min | 8% |
| waiting: source-reader | 1 h 07 min | 5% |
| waiting: source-applicability | 41 min | 3% |
| waiting: quote-check | 27 min | 2% |
| waiting: record-format | 24 min | 2% |
| edit | 18 min | 1% |
| waiting: translation-check | 15 min | 1% |
| waiting: intro-check | 9 min | 1% |
| dispatching: record check | 2 min | 0% |
| writing the spec | 1 min | 0% |
| feature step | 1 min | 0% |
| waiting: a background run | 0 min | 0% |
| dispatching: round arbiter | 0 min | 0% |

The session's own time above; its 2565 subagent tool call(s) (of 3794) are counted apart (0 by the subagent transcripts, 2565 by the hook's `by`, 0 by the agents' windows - an estimate; plan D30). The subagents' own work: 166 run(s), 4 h 27 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

| task | total | model | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | feature step | tools | background run | plan review | claims check | record/modal checks | glyph check | arbiter | other subagent | waiting on work | the GM | the GM away | idle | another feature |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 4103 | 126 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 136 | 42 | 0 | 439 | 0 | 0 | 0 | 171 | 0 | 87 | 0 | 1 | 0 | 0 | 0 | 3100 |
| S1 | 107 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 37 | 15 | 0 | 29 | 0 | 0 | 0 | 18 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| S3 | 79 | 14 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 6 | 10 | 0 | 33 | 0 | 0 | 0 | 14 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 |
| T08 | 39 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 36 |
| T07 | 21 | 11 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 9 |
| T01 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T05 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T03 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| all | 4348 | 159 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 181 | 67 | 1 | 502 | 0 | 0 | 0 | 203 | 0 | 87 | 0 | 2 | 0 | 0 | 0 | 3145 |

| task | agents | agent minutes (overlap) | k tokens in | k tokens out | k advisor in | k advisor out | refused landings | plan re-rounds | by kind (count) |
|---|---|---|---|---|---|---|---|---|---|
| - | 162 | 396 | 83372.7 | 1391.8 | 0.0 | 0.0 | 0 | 0 | source-reader 33, quote-check 31, record-format 30, translation-check 27, source-applicability 18, round-arbiter 12, intro-check 7, general-purpose 4 |
| T08 | 2 | 2 | 124.6 | 7.4 | 0.0 | 0.0 | 0 | 0 | spec-fidelity 2 |
| T01 | 6 | 22 | 1707.5 | 29.7 | 0.0 | 0.0 | 0 | 0 | record-format 2, round-arbiter 2, source-applicability 1, quote-check 1 |
| T05 | 2 | 2 | 536.6 | 8.5 | 0.0 | 0.0 | 0 | 0 | quote-check 2 |
| T03 | 2 | 2 | 384.4 | 9.7 | 0.0 | 0.0 | 0 | 0 | quote-check 1, record-format 1 |
| all | 174 | 423 | 86125.7 | 1447.1 | 0.0 | 0.0 | 0 | 0 | |

the critical path: 4348 min of wall clock; beside it, the agents' own minutes summed: 423 min over 174 agents, 86125.7k tokens in and 1447.1k out (0 with no count), the advisor's own 0.0k in and 0.0k out beside them (0 with no count); rework: 0 refused landings, 0 plan re-rounds (feature 451 T10, D7)

booked by: the mark 4103 min, carried 244 min, named 1 min (feature 385 T89: the task a call names, else the last named, else the mark)

the waits between turns on work, by what held them: a background shell 0 min, an agent 0 min, a monitor alone 0 min, none 2 min (feature 451 T09)

| task | runs | minutes | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | feature step | other | in the background |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 983 | 1741.1 | 0.8 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 340.7 | 74.1 | 0.0 | 1325.6 | 987.6 |
| T08 | 5 | 0.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.5 | 0.0 | 0.5 | 0.0 | 0.1 |
| T07 | 1 | 0.6 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.6 | 0.0 | 0.0 |
| T01 | 36 | 27.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 17.3 | 0.0 | 0.0 | 9.6 | 11.6 |
| all | 1025 | 1769.7 | 0.8 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 358.5 | 74.1 | 1.1 | 1335.3 | 999.3 |

runs: 1025 Bash calls of every session and agent (87 in the background, 0 open at the window's end), booked by their `make` target through the guard's table (feature 451 T08); machine minutes, which overlap, never the wall clock; 29 refused before running; phases tied to no run: 0 (0.0 min)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| Bash | 8 h 10 min |
| make apply-edits | 21 min |
| make reserve | 14 min |
| make archive | 13 min |
| make append | 7 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| source-reader | 44 | clean 1, findings 32 |
| quote-check | 40 | clean 1, findings 35 |
| record-format | 40 | findings 33 |
| translation-check | 31 | FAITHFUL 27 |
| source-applicability | 19 | findings 19 |
| round-arbiter | 15 | findings 12 |
| intro-check | 9 | clean 4, findings 3 |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| intro-check | 510b-0436 | 2 |
| intro-check | 510b-0446 | 2 |
| quote-check | q-0440 | 2 |
| record-format | 510a-0439 | 2 |
| record-format | 510b-0435 | 2 |
| record-format | 510b-0436 | 2 |
| record-format | q-0440 | 2 |
| round-arbiter | arb-batch | 2 |
| source-reader | 510a-suo-fudoki-ndl-2560847-source-reader-r2 | 2 |
| source-reader | 510b-nine-sources | 2 |
| translation-check | 510b-0436 | 2 |

## Process signals

- gates: none recorded
- spec rounds: none recorded
- plan reviews BLOCKED: 1 recorded in commits, 0 returned
- reversals (A -> B -> A): 0
- check dispatches 183 over 126269 changed lines: cascade ratio 0.00
- tasks ticked: 8 of 9
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 8 (0.000) tagged of 8 tasks ticked; untagged `[bugfix]` lines naming a commit: 0; unclassified: 0 (all three counted: 0 of 8 (0.000))

## Tripwires (FR-010) - what fired, or would have

- none

## What each check cost, per changed line (126269 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| quote-check | 36 | 1 h 02 min | 16649k | 385.3k | 0.000 | 0.1k |
| source-applicability | 19 | 41 min | 8093k | 197.0k | 0.000 | 0.1k |
| source-reader | 32 | 47 min | 6983k | 312.4k | 0.000 | 0.1k |
| record-format | 33 | 25 min | 5889k | 157.4k | 0.000 | 0.0k |
| translation-check | 26 | 18 min | 1702k | 79.7k | 0.000 | 0.0k |
| intro-check | 7 | 2 min | 148k | 7.7k | 0.000 | 0.0k |

This report took 137.9 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
