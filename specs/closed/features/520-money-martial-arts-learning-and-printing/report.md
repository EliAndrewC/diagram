# Feature report - 520-money-martial-arts-learning-and-printing

Written by `make feature-report F=520` from 13964 events (2026-12-23T20:44 to 2026-12-25T02:00 UTC), 85 commits, the run log and the spec.

## Where the time went

| category | time | share |
|---|---|---|
| other tool | 11 h 12 min | 48% |
| waiting: research-pass | 3 h 31 min | 15% |
| thinking | 2 h 19 min | 10% |
| waiting: source-reader | 1 h 46 min | 8% |
| waiting: source-applicability | 1 h 03 min | 5% |
| review | 51 min | 4% |
| waiting: round-arbiter | 43 min | 3% |
| docs | 38 min | 3% |
| waiting: record-format | 33 min | 2% |
| waiting: quote-check | 25 min | 2% |
| waiting: translation-check | 20 min | 1% |
| feature step | 2 min | 0% |
| waiting: intro-check | 1 min | 0% |
| writing the spec | 1 min | 0% |
| edit | 0 min | 0% |
| dispatching: record check | 0 min | 0% |
| waiting: a background run | 0 min | 0% |

The session's own time above; its 4793 subagent tool call(s) (of 6791) are counted apart (0 by the subagent transcripts, 4793 by the hook's `by`, 0 by the agents' windows - an estimate; plan D30). The subagents' own work: 199 run(s), 9 h 46 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

| task | total | model | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | feature step | tools | background run | plan review | claims check | record/modal checks | glyph check | arbiter | other subagent | waiting on work | the GM | the GM away | idle | another feature |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 2982 | 350 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 18 | 20 | 1 | 354 | 0 | 0 | 0 | 354 | 0 | 49 | 0 | 1 | 0 | 0 | 0 | 1836 |
| S3 | 38 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 14 | 16 | 0 | 2 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| S1 | 101 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 0 | 81 | 0 | 0 | 0 | 9 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| S5 | 53 | 9 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 9 | 9 | 0 | 18 | 0 | 0 | 0 | 8 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| S6 | 100 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 0 | 65 | 0 | 0 | 0 | 25 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| S4 | 100 | 9 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 10 | 5 | 0 | 58 | 0 | 0 | 0 | 18 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| S2 | 119 | 8 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 4 | 0 | 70 | 0 | 0 | 0 | 38 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T08 | 8 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 7 |
| all | 3501 | 392 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 51 | 63 | 2 | 647 | 0 | 0 | 0 | 454 | 0 | 49 | 0 | 1 | 0 | 0 | 0 | 1843 |

| task | agents | agent minutes (overlap) | k tokens in | k tokens out | k advisor in | k advisor out | refused landings | plan re-rounds | by kind (count) |
|---|---|---|---|---|---|---|---|---|---|
| - | 202 | 590 | 136684.4 | 2164.6 | 0.0 | 0.0 | 0 | 0 | source-reader 55, quote-check 33, record-format 30, translation-check 30, source-applicability 23, research-pass 15, round-arbiter 10, intro-check 3, spec-fidelity 2, general-purpose 1 |
| all | 202 | 590 | 136684.4 | 2164.6 | 0.0 | 0.0 | 0 | 0 | |

the critical path: 3501 min of wall clock; beside it, the agents' own minutes summed: 590 min over 202 agents, 136684.4k tokens in and 2164.6k out (0 with no count), the advisor's own 0.0k in and 0.0k out beside them (0 with no count); rework: 0 refused landings, 0 plan re-rounds (feature 451 T10, D7)

booked by: the mark 2982 min, carried 513 min, named 5 min (feature 385 T89: the task a call names, else the last named, else the mark)

the waits between turns on work, by what held them: a background shell 0 min, an agent 0 min, a monitor alone 0 min, none 1 min (feature 451 T09)

| task | runs | minutes | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | feature step | other | in the background |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 2127 | 2357.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 132.8 | 127.2 | 0.0 | 2097.0 | 1329.0 |
| T08 | 1 | 1.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.0 | 0.0 | 0.0 |
| T02 | 1 | 0.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.7 | 0.0 | 0.0 |
| all | 2129 | 2358.8 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 132.8 | 127.2 | 1.7 | 2097.0 | 1329.0 |

runs: 2129 Bash calls of every session and agent (149 in the background, 0 open at the window's end), booked by their `make` target through the guard's table (feature 451 T08); machine minutes, which overlap, never the wall clock; 51 refused before running; phases tied to no run: 1 (0.5 min)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| Bash | 11 h 50 min |
| make apply-edits | 27 min |
| make archive-find | 12 min |
| make reserve | 9 min |
| Read | 6 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| source-reader | 72 | findings 55 |
| quote-check | 33 | clean 1, findings 32 |
| translation-check | 31 | FAITHFUL 29, findings 1 |
| record-format | 30 | findings 30 |
| source-applicability | 23 | findings 23 |
| research-pass | 15 | findings 10 |
| round-arbiter | 10 | findings 9 |
| intro-check | 3 | clean 2, findings 1 |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| source-applicability | 520b-appA | 3 |
| source-reader | 520a-0565 | 3 |
| source-reader | 520b-0548-all | 3 |
| source-reader | 520b-0549-all | 3 |
| quote-check | 520a-0553 | 2 |
| quote-check | 520a-0564 | 2 |
| quote-check | 520a-0565 | 2 |
| source-applicability | 520b-appB | 2 |
| source-reader | 520a-0564 | 2 |
| source-reader | 520c-0555 | 2 |

## Process signals

- gates: none recorded
- spec rounds: none recorded
- plan reviews BLOCKED: 0 recorded in commits, 0 returned
- reversals (A -> B -> A): 0
- check dispatches 192 over 110297 changed lines: cascade ratio 0.00
- tasks ticked: 10 of 11
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 10 (0.000) tagged of 10 tasks ticked; untagged `[bugfix]` lines naming a commit: 0; unclassified: 0 (all three counted: 0 of 10 (0.000))

## Tripwires (FR-010) - what fired, or would have

- 09:01 round:source-reader|520a-0565@3
- 11:41 round:source-applicability|520b-appA@3

## What each check cost, per changed line (110297 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| quote-check | 33 | 50 min | 15283k | 308.9k | 0.000 | 0.1k |
| source-applicability | 23 | 55 min | 13933k | 298.3k | 0.000 | 0.1k |
| source-reader | 55 | 1 h 25 min | 12690k | 492.0k | 0.000 | 0.1k |
| record-format | 30 | 30 min | 10261k | 175.2k | 0.000 | 0.1k |
| translation-check | 30 | 16 min | 3272k | 85.2k | 0.000 | 0.0k |
| intro-check | 3 | 1 min | 126k | 1.7k | 0.000 | 0.0k |

This report took 66.9 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
