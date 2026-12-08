# Feature report - 481-guard-process-idents

Written by `make feature-report F=481` from 3147 events (2026-12-07T14:32 to 2026-12-08T01:06 UTC), 81 commits, the run log and the spec.

## Where the time went

| category | time | share |
|---|---|---|
| thinking | 7 h 27 min | 88% |
| idle (over an hour) | 2 h 12 min | - |
| waiting: spec-amend | 15 min | 3% |
| spec-kit step | 15 min | 3% |
| other tool | 15 min | 3% |
| waiting: a background run | 13 min | 3% |
| waiting: builder | 1 min | 0% |
| waiting: round-arbiter | 1 min | 0% |
| review | 1 min | 0% |
| dispatching: other subagent | 0 min | 0% |
| waiting: subagent | 0 min | 0% |
| writing the spec | 0 min | 0% |
| waiting: spec-cycle | 0 min | 0% |
| land | 0 min | 0% |
| waiting: spec-fidelity | 0 min | 0% |
| waiting: the GM | 0 min | 0% |
| edit | 0 min | 0% |
| dispatching: round arbiter | 0 min | 0% |

The session's own time above; its 1335 subagent tool call(s) (of 1493) are counted apart (0 by the subagent transcripts, 1335 by the hook's `by`, 0 by the agents' windows - an estimate; plan D30). The subagents' own work: 53 run(s), 5 h 39 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

| task | total | model | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | spec-kit step | tools | background run | plan review | claims check | record/modal checks | glyph check | arbiter | other subagent | waiting on work | the GM | the GM away | idle | another feature |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 109 | 54 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 2 | 47 | 0 | 2 | 0 | 0 | 0 |
| T01 | 86 | 9 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 10 | 0 | 0 | 0 | 0 | 63 |
| T11 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T02 | 80 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 9 | 0 | 0 | 0 | 0 | 66 |
| T05 | 24 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 19 |
| T06 | 63 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 33 | 0 | 0 | 0 | 25 |
| T08 | 17 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 10 |
| T09 | 14 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 13 |
| T10 | 14 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 13 | 0 | 0 | 0 | 0 | 0 |
| T12 | 12 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 8 |
| T13 | 8 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 8 | 0 | 0 | 0 | 0 | 0 |
| T14 | 25 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 11 | 0 | 0 | 0 | 0 | 6 |
| T17 | 10 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 8 | 0 | 0 | 0 | 0 | 0 |
| T21 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T23 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T26 | 4 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 1 |
| T24 | 2 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T25 | 12 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 10 |
| T27 | 185 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 8 | 0 | 168 |
| T22 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T07a | 8 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 7 |
| T07 | 5 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T15 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T04 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T16 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| T18 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| all | 679 | 98 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 4 | 13 | 1 | 0 | 0 | 0 | 0 | 2 | 118 | 35 | 2 | 8 | 0 | 397 |

| task | agents | agent minutes | k tokens in | k tokens out | k advisor in | k advisor out | refused landings | plan re-rounds | by kind (count) |
|---|---|---|---|---|---|---|---|---|---|
| - | 37 | 266 | 30914.5 | 456.7 | 1600.0 | 252.4 | 0 | 0 | spec-amend 20, spec-cycle 10, round-arbiter 3, measure-reader 1, spec-fidelity 1, spec-fidelity-verify 1, builder 1 |
| T01 | 3 | 28 | 4947.2 | 63.5 | 138.6 | 22.8 | 0 | 0 | spec-amend 1, spec-fidelity-verify 1, builder 1 |
| T11 | 1 | 4 | 1794.6 | 14.2 | 0.0 | 0.0 | 0 | 0 | builder 1 |
| T02 | 1 | 9 | 5746.0 | 47.6 | 0.0 | 0.0 | 0 | 0 | builder 1 |
| T05 | 1 | 7 | 1225.5 | 11.6 | 0.0 | 0.0 | 0 | 0 | builder 1 |
| T06 | 1 | 19 | 5869.8 | 40.2 | 0.0 | 0.0 | 0 | 0 | builder 1 |
| T08 | 1 | 16 | 4552.4 | 31.5 | 0.0 | 0.0 | 0 | 0 | builder 1 |
| T09 | 1 | 13 | 5511.0 | 33.6 | 0.0 | 0.0 | 0 | 0 | builder 1 |
| T10 | 1 | 13 | 4224.7 | 32.5 | 0.0 | 0.0 | 0 | 0 | builder 1 |
| T12 | 1 | 12 | 5393.7 | 34.5 | 0.0 | 0.0 | 0 | 0 | builder 1 |
| T13 | 1 | 8 | 2740.8 | 20.0 | 0.0 | 0.0 | 0 | 0 | builder 1 |
| T14 | 1 | 10 | 4740.6 | 28.4 | 0.0 | 0.0 | 0 | 0 | builder 1 |
| T17 | 1 | 8 | 3981.8 | 23.3 | 0.0 | 0.0 | 0 | 0 | builder 1 |
| T21 | 1 | 6 | 1182.9 | 9.2 | 0.0 | 0.0 | 0 | 0 | builder 1 |
| T23 | 1 | 3 | 932.1 | 10.2 | 0.0 | 0.0 | 0 | 0 | builder 1 |
| T26 | 1 | 2 | 512.0 | 5.1 | 0.0 | 0.0 | 0 | 0 | builder 1 |
| T24 | 1 | 3 | 961.5 | 8.7 | 0.0 | 0.0 | 0 | 0 | builder 1 |
| T25 | 1 | 3 | 1565.7 | 12.5 | 0.0 | 0.0 | 0 | 0 | builder 1 |
| T27 | 1 | 3 | 655.1 | 5.2 | 0.0 | 0.0 | 0 | 0 | builder 1 |
| T22 | 1 | 4 | 477.3 | 3.5 | 0.0 | 0.0 | 0 | 0 | builder 1 |
| T07a | 1 | 1 | 483.4 | 3.1 | 0.0 | 0.0 | 0 | 0 | builder 1 |
| T07 | 1 | 10 | 3441.6 | 25.9 | 0.0 | 0.0 | 0 | 0 | builder 1 |
| T15 | 1 | 14 | 7482.5 | 37.1 | 0.0 | 0.0 | 1 | 0 | builder 1 |
| T04 | 1 | 7 | 2064.3 | 20.5 | 0.0 | 0.0 | 0 | 0 | builder 1 |
| T16 | 1 | 6 | 4336.3 | 33.3 | 0.0 | 0.0 | 0 | 0 | builder 1 |
| T18 | 1 | 9 | 2918.6 | 17.0 | 0.0 | 0.0 | 0 | 0 | builder 1 |
| all | 64 | 484 | 108655.9 | 1028.7 | 1738.6 | 275.2 | 1 | 0 | |

the critical path: 679 min of wall clock; beside it, the agents' own minutes summed: 484 min over 64 agents, 108655.9k tokens in and 1028.7k out (0 with no count), the advisor's own 1738.6k in and 275.2k out beside them (0 with no count); rework: 1 refused landing, 0 plan re-rounds (feature 451 T10, D7)

booked by: carried 563 min, the mark 109 min, named 7 min (feature 385 T89: the task a call names, else the last named, else the mark)

the waits between turns on work, by what held them: a background shell 1 min, an agent 120 min, a monitor alone 0 min, none 35 min (feature 451 T09)

| task | runs | minutes | tests | compile | waiting on a build slot | hook suites | map generation | gate | land | review | docs | spec-kit step | other | in the background |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| - | 416 | 275.7 | 4.7 | 3.0 | 3.8 | 0.0 | 0.0 | 0.0 | 0.0 | 0.9 | 0.0 | 3.7 | 259.6 | 184.5 |
| T01 | 69 | 14.6 | 1.0 | 7.0 | 0.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 5.7 | 10.2 |
| T11 | 24 | 1.3 | 0.2 | 0.4 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.7 | 0.0 |
| T02 | 42 | 1.6 | 0.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.2 | 1.0 | 0.0 |
| T05 | 18 | 4.8 | 0.2 | 1.0 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 3.5 | 2.1 |
| T06 | 55 | 13.6 | 0.4 | 5.2 | 0.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 7.3 | 2.1 |
| T08 | 42 | 10.6 | 1.4 | 3.2 | 2.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 3.1 | 5.3 |
| T09 | 41 | 8.2 | 0.3 | 2.7 | 2.8 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 2.4 | 3.4 |
| T10 | 41 | 7.7 | 0.2 | 3.4 | 1.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 2.9 | 0.0 |
| T12 | 48 | 5.9 | 0.5 | 2.4 | 0.8 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 2.1 | 0.0 |
| T13 | 31 | 4.3 | 0.1 | 3.0 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.1 | 0.0 |
| T14 | 48 | 4.2 | 0.0 | 1.3 | 0.8 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 2.0 | 0.0 |
| T17 | 39 | 4.0 | 0.2 | 1.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 2.5 | 0.0 |
| T21 | 19 | 4.3 | 0.4 | 1.5 | 1.6 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.9 | 0.0 |
| T23 | 16 | 1.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.3 | 0.0 |
| T26 | 9 | 0.7 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.7 | 0.0 |
| T24 | 13 | 0.9 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.9 | 0.0 |
| T25 | 23 | 0.4 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.4 | 0.0 |
| T27 | 11 | 1.6 | 0.2 | 1.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.4 | 0.0 |
| T22 | 9 | 3.5 | 0.0 | 0.8 | 2.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.6 | 3.1 |
| T07a | 8 | 0.3 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.3 | 0.0 |
| T07 | 35 | 5.6 | 0.5 | 1.6 | 1.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 2.5 | 2.1 |
| T15 | 58 | 8.6 | 0.4 | 3.7 | 2.6 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.9 | 6.0 |
| T04 | 27 | 3.3 | 0.2 | 2.1 | 0.5 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.5 | 0.0 |
| T16 | 38 | 1.0 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.8 | 0.0 |
| T18 | 31 | 5.7 | 0.4 | 3.1 | 1.1 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 1.0 | 3.1 |
| all | 1211 | 393.9 | 11.9 | 47.9 | 23.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.9 | 0.0 | 3.9 | 306.2 | 222.0 |

runs: 1211 Bash calls of every session and agent (26 in the background, 0 open at the window's end), booked by their `make` target through the guard's table (feature 451 T08); machine minutes, which overlap, never the wall clock; 24 refused before running; phases tied to no run: 646 (145.3 min)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| make builder-brief | 5 min |
| make file-staged | 3 min |
| make builder-done | 2 min |
| Bash | 2 min |
| make owed-done | 1 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| builder | 26 | PASS 1, findings 25 |
| spec-amend | 14 | FAITHFUL 2, findings 10 |
| spec-cycle | 8 | FAITHFUL 2, findings 5 |
| spec-fidelity | 4 | CHANGES REQUIRED 1 |
| round-arbiter | 3 | findings 3 |
| measure-reader | 1 | findings 1 |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| - | - | - |

## Process signals

- gates: already-verified 1
- spec rounds: none recorded
- plan reviews BLOCKED: 0 recorded in commits, 0 returned
- reversals (A -> B -> A): 0
- check dispatches 0 over 5301 changed lines: cascade ratio 0.00
- tasks ticked: 27 of 28
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 27 (0.000) tagged of 27 tasks ticked; untagged `[bugfix]` lines naming a commit: 1; unclassified: 0 (all three counted: 1 of 27 (0.037, about 1 in 27.0))

## Tripwires (FR-010) - what fired, or would have

- none

## What each check cost, per changed line (5301 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| spec-fidelity | 1 | 6 min | 1197k | 20.4k | 0.000 | 0.2k |
| spec-fidelity-verify | 2 | 2 min | 239k | 12.6k | 0.000 | 0.0k |

This report took 41.0 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
