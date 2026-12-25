# Feature report - 494-lane-builder-followups-5

Written by `make feature-report F=494` from 2839 events (2026-12-18T08:51 to 2026-12-25T14:13 UTC), 110 commits, the run log and the spec.

<!-- report split into report/ (462 T555): what is where is below -->

Load this file when: you need feature 494's report - where its time went, its rounds, tripwires and costs - or you are about to open or grep a file under its `report/`. Its small sections are below; each large one names its parts, so open the one part you need (a task's rows stand in the part whose range holds it).

WHY: a report's tables ran to megabytes (451's report.md 1,496,878 bytes); a session that read or grepped it whole spent its context on it (the GM 2026-11-27, 462 T555). Each section past 16384 bytes, and the largest others while this index would pass 20000 bytes (477 T245), is cut at its table's rows into parts of at most 20000 bytes, each repeating its heading and its table's header. Do not `cat report/*` or grep the directory broadly: grep with `-l` or `-c` first, then read the one part it names.

## Where the time went

| category | time | share |
|---|---|---|
| idle (over an hour) | 165 h 40 min | - |
| thinking | 51 h 31 min | 82% |
| other tool | 7 h 31 min | 12% |
| review | 2 h 32 min | 4% |
| feature step | 56 min | 1% |
| tests | 17 min | 0% |
| dispatching: spec review | 7 min | 0% |
| edit | 0 min | 0% |
| dispatching: claims check | 0 min | 0% |
| waiting: a background run | 0 min | 0% |
| dispatching: other subagent | 0 min | 0% |
| dispatching: round arbiter | 0 min | 0% |

The session's own time above; its 585 subagent tool call(s) (of 1378) are counted apart (0 by the subagent transcripts, 585 by the hook's `by`, 0 by the agents' windows - an estimate; plan D30). The subagents' own work: 61 run(s), 4 h 04 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

In 2 part(s), 21509 bytes, cut at its rows (462 T555):

- `report/02-the-critical-path-and-what-was-spent-1.md` (19921 bytes, rows - to T42)
- `report/02-the-critical-path-and-what-was-spent-2.md` (1922 bytes, rows T44 to all)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| make builder-done | 3 h 48 min |
| make builder-checks | 1 h 05 min |
| Bash | 18 min |
| make plan-section | 15 min |
| make file-staged | 15 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| spec-fidelity | 56 | BLOCKED 7, CLEAR 48 |
| builder | 3 | CLEAR 1, findings 3 |
| round-arbiter | 2 | CLEAR 1, findings 1 |
| impl-drift | 1 | findings 1 |
| verdict-apply | 1 | findings 1 |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| spec-fidelity | plan-494-lane-builder-followups-5-T45-fb28bb90 | 2 |
| spec-fidelity | plan-494-lane-builder-followups-5-T51-aa471ecd | 2 |
| spec-fidelity | plan-494-lane-builder-followups-5-T58-46769ccb | 2 |
| spec-fidelity | plan-494-lane-builder-followups-5-T63-aee352d0 | 2 |
| spec-fidelity | plan-494-lane-builder-followups-5-T72-a73ab23d | 2 |
| spec-fidelity | plan-494-lane-builder-followups-5-T91-a00c02e1 | 2 |

## Process signals

- gates: none recorded
- spec rounds: none recorded
- plan reviews BLOCKED: 53 recorded in commits, 7 returned
- reversals (A -> B -> A): 0
- check dispatches 1 over 61815 changed lines: cascade ratio 0.00
- tasks ticked: 74 of 76
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 74 (0.000) tagged of 74 tasks ticked; untagged `[bugfix]` lines naming a commit: 9; unclassified: 3 (all three counted: 12 of 74 (0.162, about 1 in 6.2))

## Tripwires (FR-010) - what fired, or would have

- none

## Each task, split at its decision points

| task | start to tick | to its last decision | after it | decisions | segments (min) |
|---|---|---|---|---|---|
| T92 | 0 min | 0 min | 0 min | 0 | 0 |

## Each task's phases (plan D32)

| task | span (UTC) | ended by | session calls | session working (min) | session waiting (min) | idle (min) | subagents started in it |
|---|---|---|---|---|---|---|---|
| T92 | 18:39-18:39 | the tick or the last event | 0 | 0 | 0 | 0 | - |

## Each task's decision-log skeleton (plan D33) - fill the last column in the retro

| task | UTC | point | what decided it |
|---|---|---|---|
| T92 | 18:39 | started (`make task-start`) | |
| T92 | 18:39 | ticked | |

## What each check cost, per changed line (61815 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| spec-fidelity | 55 | 1 h 06 min | 5981k | 241.1k | 0.001 | 0.1k |
| impl-drift | 1 | 0 min | 36k | 1.2k | 0.000 | 0.0k |

This report took 77.8 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
