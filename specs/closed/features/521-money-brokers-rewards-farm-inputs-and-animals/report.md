# Feature report - 521-money-brokers-rewards-farm-inputs-and-animals

Written by `make feature-report F=521` from 15845 events (2026-12-23T20:46 to 2026-12-25T04:38 UTC), 126 commits, the run log and the spec.

## Where the time went

| category | time | share |
|---|---|---|
| other tool | 11 h 40 min | 50% |
| waiting: research-pass | 3 h 15 min | 14% |
| thinking | 2 h 37 min | 11% |
| waiting: source-reader | 1 h 41 min | 7% |
| review | 1 h 26 min | 6% |
| docs | 50 min | 4% |
| waiting: quote-check | 31 min | 2% |
| waiting: source-applicability | 27 min | 2% |
| waiting: round-arbiter | 19 min | 1% |
| waiting: record-format | 11 min | 1% |
| waiting: translation-check | 11 min | 1% |
| waiting: intro-check | 2 min | 0% |
| writing the spec | 2 min | 0% |
| feature step | 2 min | 0% |
| dispatching: record check | 1 min | 0% |
| edit | 1 min | 0% |
| waiting: a background run | 0 min | 0% |

The session's own time above; its 5605 subagent tool call(s) (of 7720) are counted apart (0 by the subagent transcripts, 5605 by the hook's `by`, 0 by the agents' windows - an estimate; plan D30). The subagents' own work: 262 run(s), 10 h 41 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

| task | total | model | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | feature step | tools | background run | plan review | claims check | record/modal checks | glyph check | arbiter | other subagent | waiting on work | the GM | the GM away | idle | another feature |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 2891 | 232 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 48 | 15 | 3 | 285 | 0 | 0 | 0 | 301 | 0 | 6 | 0 | 0 | 0 | 0 | 0 | 2001 |
| S1 | 115 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 10 | 16 | 0 | 78 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| S2 | 110 | 8 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 15 | 0 | 71 | 0 | 0 | 0 | 9 | 0 | 7 | 0 | 0 | 0 | 0 | 0 | 0 |
| S3 | 30 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 6 | 2 | 0 | 2 | 0 | 0 | 0 | 14 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 |
| S4 | 27 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 4 | 5 | 0 | 7 | 0 | 0 | 0 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| S5 | 315 | 22 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 23 | 23 | 0 | 202 | 0 | 0 | 0 | 40 | 0 | 5 | 0 | 0 | 0 | 0 | 0 | 0 |
| T02 | 7 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T07 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| S6 | 37 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 4 | 0 | 17 | 0 | 0 | 0 | 8 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T03 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T14 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T15 | 2 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T13 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| all | 3535 | 294 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 94 | 80 | 4 | 663 | 0 | 0 | 0 | 379 | 0 | 19 | 0 | 1 | 0 | 0 | 0 | 2001 |

| task | agents | agent minutes (overlap) | k tokens in | k tokens out | k advisor in | k advisor out | refused landings | plan re-rounds | by kind (count) |
|---|---|---|---|---|---|---|---|---|---|
| - | 264 | 642 | 126316.0 | 2441.0 | 0.0 | 0.0 | 0 | 0 | source-reader 78, source-applicability 43, translation-check 37, quote-check 36, record-format 35, research-pass 16, round-arbiter 10, intro-check 7, general-purpose 1, spec-fidelity 1 |
| all | 264 | 642 | 126316.0 | 2441.0 | 0.0 | 0.0 | 0 | 0 | |

the critical path: 3535 min of wall clock; beside it, the agents' own minutes summed: 642 min over 264 agents, 126316.0k tokens in and 2441.0k out (0 with no count), the advisor's own 0.0k in and 0.0k out beside them (0 with no count); rework: 0 refused landings, 0 plan re-rounds (feature 451 T10, D7)

booked by: the mark 2891 min, carried 630 min, named 15 min (feature 385 T89: the task a call names, else the last named, else the mark)

the waits between turns on work, by what held them: a background shell 2 min, an agent 0 min, a monitor alone 0 min, none 1 min (feature 451 T09)

| task | runs | minutes | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | feature step | other | in the background |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 1966 | 2362.8 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 405.2 | 126.4 | 0.5 | 1830.7 | 1350.1 |
| T02 | 1 | 0.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.9 | 0.0 | 0.0 |
| T07 | 1 | 0.4 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.4 | 0.0 | 0.0 |
| T03 | 1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| T05 | 1 | 1.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.3 | 0.0 | 1.3 |
| T08 | 1 | 0.8 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.8 | 0.0 | 0.8 |
| all | 1971 | 2366.4 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 405.2 | 126.4 | 4.0 | 1830.7 | 1352.2 |

runs: 1971 Bash calls of every session and agent (115 in the background, 0 open at the window's end), booked by their `make` target through the guard's table (feature 451 T08); machine minutes, which overlap, never the wall clock; 53 refused before running; phases tied to no run: 1 (7.2 min)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| Bash | 11 h 21 min |
| make apply-edits | 24 min |
| make archive-find | 11 min |
| make reserve | 8 min |
| make archive-inbox | 7 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| source-reader | 100 | clean 3, findings 75 |
| source-applicability | 43 | clean 6, findings 37 |
| translation-check | 39 | FAITHFUL 37 |
| quote-check | 36 | findings 36 |
| record-format | 35 | clean 1, findings 34 |
| research-pass | 16 | findings 12 |
| round-arbiter | 10 | FAITHFUL 1, findings 8 |
| intro-check | 7 | clean 3, findings 4 |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| round-arbiter | 521d-arb | 2 |
| source-applicability | 521d-r1-appl-1 | 2 |
| source-applicability | 521d-r1-appl-2 | 2 |
| source-applicability | 521d-r1-appl-3 | 2 |
| source-applicability | 521d-r1-appl-4 | 2 |
| source-applicability | 521d-r1-appl-5 | 2 |
| source-applicability | 521d-r1-appl-6 | 2 |
| source-reader | 521a-texts | 2 |
| source-reader | 521b-osadamegaki-hyakkajo-1905-ndl | 2 |
| source-reader | 521b-shomuki-tasshi-ndl-2548668 | 2 |
| source-reader | 521b-zatsukenroku-tesaki-1867-ndl-2587898 | 2 |
| source-reader | 521d-cocks-diary-1 | 2 |
| translation-check | 521c-r3-tr77 | 2 |
| translation-check | 521c-r3-tr82 | 2 |

## Process signals

- gates: none recorded
- spec rounds: none recorded
- plan reviews BLOCKED: 1 recorded in commits, 0 returned
- reversals (A -> B -> A): 0
- check dispatches 260 over 157746 changed lines: cascade ratio 0.00
- tasks ticked: 15 of 16
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 15 (0.000) tagged of 15 tasks ticked; untagged `[bugfix]` lines naming a commit: 0; unclassified: 0 (all three counted: 0 of 15 (0.000))

## Tripwires (FR-010) - what fired, or would have

- none

## What each check cost, per changed line (157746 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| source-reader | 78 | 1 h 58 min | 23170k | 719.1k | 0.000 | 0.1k |
| source-applicability | 43 | 1 h 26 min | 19059k | 444.2k | 0.000 | 0.1k |
| quote-check | 36 | 1 h 05 min | 17063k | 402.1k | 0.000 | 0.1k |
| record-format | 35 | 23 min | 5524k | 146.7k | 0.000 | 0.0k |
| translation-check | 37 | 15 min | 2121k | 88.7k | 0.000 | 0.0k |
| intro-check | 7 | 1 min | 171k | 2.5k | 0.000 | 0.0k |

This report took 114.4 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
