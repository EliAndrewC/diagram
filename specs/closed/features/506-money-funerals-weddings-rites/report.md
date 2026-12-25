# Feature report - 506-money-funerals-weddings-rites

Written by `make feature-report F=506` from 8993 events (2026-12-22T17:31 to 2026-12-24T22:02 UTC), 74 commits, the run log and the spec.

## Where the time went

| category | time | share |
|---|---|---|
| other tool | 13 h 22 min | 55% |
| thinking | 3 h 31 min | 14% |
| review | 2 h 26 min | 10% |
| waiting: source-reader | 1 h 50 min | 7% |
| tests | 1 h 02 min | 4% |
| docs | 43 min | 3% |
| waiting: round-arbiter | 33 min | 2% |
| waiting: source-applicability | 16 min | 1% |
| waiting: quote-check | 12 min | 1% |
| waiting: record-format | 11 min | 1% |
| waiting: translation-check | 9 min | 1% |
| waiting: spec-fidelity | 4 min | 0% |
| waiting: a background run | 2 min | 0% |
| waiting: research-pass | 2 min | 0% |
| waiting: the GM | 1 min | 0% |
| edit | 1 min | 0% |
| dispatching: other subagent | 1 min | 0% |
| dispatching: spec review | 0 min | 0% |
| dispatching: record check | 0 min | 0% |
| waiting: intro-check | 0 min | 0% |
| feature step | 0 min | 0% |
| waiting: spec-amend | 0 min | 0% |

The session's own time above; its 2848 subagent tool call(s) (of 4330) are counted apart (0 by the subagent transcripts, 2848 by the hook's `by`, 0 by the agents' windows - an estimate; plan D30). The subagents' own work: 161 run(s), 6 h 31 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

| task | total | model | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | feature step | tools | background run | plan review | claims check | record/modal checks | glyph check | arbiter | other subagent | waiting on work | the GM | the GM away | idle | another feature |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 1832 | 138 | 28 | 0 | 0 | 0 | 0 | 0 | 0 | 145 | 35 | 0 | 721 | 0 | 5 | 0 | 152 | 0 | 29 | 4 | 11 | 0 | 0 | 337 | 227 |
| T25 | 3113 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 0 | 2 | 0 | 2 | 0 | 0 | 1 | 0 | 10 | 0 | 0 | 3088 |
| T26 | 9 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 1 | 0 | 0 | 0 | 0 | 3 | 0 | 1 | 0 | 0 | 0 |
| T05 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T84 | 46 | 44 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T35 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T20 | 37 | 25 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 12 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T21 | 632 | 24 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 19 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 589 |
| T96 | 452 | 8 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 42 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 380 |
| T97 | 26 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 26 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T98 | 85 | 29 | 8 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 24 | 0 | 0 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 21 |
| T15 | 38 | 4 | 17 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 9 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 8 |
| T03 | 6 | 1 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T27 | 116 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 108 |
| S1 | 21 | 9 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 3 | 0 | 1 | 0 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| all | 6413 | 295 | 77 | 0 | 0 | 0 | 0 | 0 | 0 | 152 | 38 | 0 | 862 | 0 | 8 | 0 | 160 | 0 | 32 | 9 | 11 | 11 | 0 | 337 | 4421 |

| task | agents | agent minutes (overlap) | k tokens in | k tokens out | k advisor in | k advisor out | refused landings | plan re-rounds | by kind (count) |
|---|---|---|---|---|---|---|---|---|---|
| - | 171 | 730 | 156216.8 | 2000.0 | 0.0 | 0.0 | 0 | 0 | source-reader 56, record-format 22, translation-check 22, source-applicability 18, quote-check 17, spec-fidelity 9, spec-cycle 5, general-purpose 5, research-pass 5, spec-amend 4, round-arbiter 4, intro-check 2, measure-reader 1, spec-fidelity-verify 1 |
| all | 171 | 730 | 156216.8 | 2000.0 | 0.0 | 0.0 | 0 | 0 | |

the critical path: 6413 min of wall clock; beside it, the agents' own minutes summed: 730 min over 171 agents, 156216.8k tokens in and 2000.0k out (0 with no count), the advisor's own 0.0k in and 0.0k out beside them (0 with no count); rework: 0 refused landings, 0 plan re-rounds (feature 451 T10, D7)

booked by: carried 4561 min, the mark 1832 min, named 20 min (feature 385 T89: the task a call names, else the last named, else the mark)

the waits between turns on work, by what held them: a background shell 0 min, an agent 19 min, a monitor alone 0 min, none 11 min (feature 451 T09)

| task | runs | minutes | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | feature step | other | in the background |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 1887 | 2111.6 | 94.6 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 228.8 | 41.7 | 0.4 | 1746.2 | 847.6 |
| all | 1887 | 2111.6 | 94.6 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 228.8 | 41.7 | 0.4 | 1746.2 | 847.6 |

runs: 1887 Bash calls of every session and agent (113 in the background, 0 open at the window's end), booked by their `make` target through the guard's table (feature 451 T08); machine minutes, which overlap, never the wall clock; 73 refused before running; phases tied to no run: 4 (47.0 min)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| Bash | 10 h 24 min |
| make builder-checks | 2 h 59 min |
| make apply-edits | 25 min |
| make crate-checks | 10 min |
| make reserve | 4 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| source-reader | 73 | clean 5, findings 51 |
| translation-check | 25 | FAITHFUL 22 |
| record-format | 22 | findings 22 |
| source-applicability | 18 | findings 18 |
| quote-check | 17 | findings 17 |
| spec-fidelity | 10 | CHANGES REQUIRED 1, CLEAR 1, FAITHFUL 1, findings 2 |
| research-pass | 4 | findings 3 |
| round-arbiter | 4 | CLEAR 1, findings 3 |
| spec-amend | 3 | FAITHFUL 3, findings 4 |
| spec-cycle | 3 | FAITHFUL 3 |
| general-purpose | 2 | FAITHFUL 1, findings 2 |
| intro-check | 2 | clean 1, findings 1 |
| measure-reader | 1 | findings 1 |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| source-reader | 506b-e-aichi-1937-wakamono-bunken | 3 |
| source-reader | 506b-e-nishizawa-2017-hatamoto-konin | 3 |
| round-arbiter | arbiter-batch | 2 |
| source-reader | 506b-e-doolittle-1865-social-life-1 | 2 |
| source-reader | 506b-e-doolittle-1865-social-life-2 | 2 |
| source-reader | 506b-e-tokitsugu-kyoki | 2 |
| source-reader | 506b-e-zenkoku-minji-kanrei-ruishu | 2 |
| translation-check | 506b-r2-0417 | 2 |
| translation-check | 506b-r2-0428 | 2 |
| translation-check | 506b-r2b-0394 | 2 |

## Process signals

- gates: none recorded
- spec rounds: none recorded
- plan reviews BLOCKED: 0 recorded in commits, 0 returned
- reversals (A -> B -> A): 0
- check dispatches 157 over 84061 changed lines: cascade ratio 0.00
- tasks ticked: 6 of 7
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 6 (0.000) tagged of 6 tasks ticked; untagged `[bugfix]` lines naming a commit: 0; unclassified: 0 (all three counted: 0 of 6 (0.000))

## Tripwires (FR-010) - what fired, or would have

- none

## What each check cost, per changed line (84061 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| source-applicability | 18 | 50 min | 8911k | 199.2k | 0.000 | 0.1k |
| quote-check | 12 | 30 min | 7493k | 156.7k | 0.000 | 0.1k |
| spec-fidelity | 8 | 31 min | 6045k | 128.6k | 0.000 | 0.1k |
| source-reader | 43 | 44 min | 5413k | 245.7k | 0.001 | 0.1k |
| record-format | 8 | 8 min | 1324k | 37.7k | 0.000 | 0.0k |
| translation-check | 11 | 6 min | 724k | 30.9k | 0.000 | 0.0k |
| intro-check | 1 | 0 min | 37k | 1.2k | 0.000 | 0.0k |

This report took 117.9 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
