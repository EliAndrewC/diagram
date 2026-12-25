# Feature report - 497-lane-builder-followups-6

Written by `make feature-report F=497` from 4028 events (2026-12-19T16:19 to 2026-12-25T13:36 UTC), 132 commits, the run log and the spec.

<!-- report split into report/ (462 T555): what is where is below -->

Load this file when: you need feature 497's report - where its time went, its rounds, tripwires and costs - or you are about to open or grep a file under its `report/`. Its small sections are below; each large one names its parts, so open the one part you need (a task's rows stand in the part whose range holds it).

WHY: a report's tables ran to megabytes (451's report.md 1,496,878 bytes); a session that read or grepped it whole spent its context on it (the GM 2026-11-27, 462 T555). Each section past 16384 bytes, and the largest others while this index would pass 20000 bytes (477 T245), is cut at its table's rows into parts of at most 20000 bytes, each repeating its heading and its table's header. Do not `cat report/*` or grep the directory broadly: grep with `-l` or `-c` first, then read the one part it names.

## Where the time went

| category | time | share |
|---|---|---|
| idle (over an hour) | 78 h 26 min | - |
| thinking | 56 h 54 min | 79% |
| other tool | 11 h 06 min | 15% |
| review | 2 h 37 min | 4% |
| feature step | 51 min | 1% |
| tests | 48 min | 1% |
| waiting: a background run | 5 min | 0% |
| dispatching: spec review | 2 min | 0% |
| waiting: spec-amend | 2 min | 0% |
| waiting: the GM | 2 min | 0% |
| docs | 2 min | 0% |
| waiting: round-arbiter | 1 min | 0% |
| edit | 0 min | 0% |
| dispatching: other subagent | 0 min | 0% |
| dispatching: claims check | 0 min | 0% |
| dispatching: round arbiter | 0 min | 0% |
| waiting: escalation-check | 0 min | 0% |

The session's own time above; its 642 subagent tool call(s) (of 1919) are counted apart (0 by the subagent transcripts, 642 by the hook's `by`, 0 by the agents' windows - an estimate; plan D30). The subagents' own work: 94 run(s), 4 h 34 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

In 2 part(s), 25027 bytes, cut at its rows (462 T555):

- `report/02-the-critical-path-and-what-was-spent-1.md` (19964 bytes, rows - to T95)
- `report/02-the-critical-path-and-what-was-spent-2.md` (5397 bytes, rows T41 to all)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| make builder-done | 4 h 57 min |
| make builder-checks | 2 h 22 min |
| Bash | 1 h 00 min |
| make file-staged | 22 min |
| make plan-section | 20 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| spec-fidelity | 81 | BLOCKED 15, CLEAR 62, findings 1 |
| builder | 5 | BLOCKED 1, findings 4 |
| message-check | 3 | FAIL 1, PASS 2 |
| round-arbiter | 3 | CLEAR 2, findings 1 |
| escalation-check | 2 | findings 2 |
| measure-reader | 1 | findings 1 |
| spec-amend | 1 | FAITHFUL 1 |
| spec-cycle | 1 | FAITHFUL 1 |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| message-check | builder-confine-hooks | 2 |
| spec-fidelity | plan-497-lane-builder-followups-6-T16-46769ccb | 2 |
| spec-fidelity | plan-497-lane-builder-followups-6-T30-79867ddb | 2 |
| spec-fidelity | plan-497-lane-builder-followups-6-T38-79867ddb | 2 |
| spec-fidelity | plan-497-lane-builder-followups-6-T64-a00c02e1 | 2 |
| spec-fidelity | plan-497-lane-builder-followups-6-T71-fb28bb90 | 2 |
| spec-fidelity | plan-497-lane-builder-followups-6-T86-aee352d0 | 2 |

## Process signals

- gates: none recorded
- spec rounds: none recorded
- plan reviews BLOCKED: 72 recorded in commits, 15 returned
- reversals (A -> B -> A): 0
- check dispatches 0 over 55240 changed lines: cascade ratio 0.00
- tasks ticked: 85 of 86
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 85 (0.000) tagged of 85 tasks ticked; untagged `[bugfix]` lines naming a commit: 11; unclassified: 3 (all three counted: 14 of 85 (0.165, about 1 in 6.1))

## Tripwires (FR-010) - what fired, or would have

- none

## Each task, split at its decision points

| task | start to tick | to its last decision | after it | decisions | segments (min) |
|---|---|---|---|---|---|
| T42 | 1 min | 0 min | 1 min | 0 | 1 |

## Each task's phases (plan D32)

| task | span (UTC) | ended by | session calls | session working (min) | session waiting (min) | idle (min) | subagents started in it |
|---|---|---|---|---|---|---|---|
| T42 | 03:44-03:45 | the tick or the last event | 1 | 7 | 0 | 0 | - |

## Each task's decision-log skeleton (plan D33) - fill the last column in the retro

| task | UTC | point | what decided it |
|---|---|---|---|
| T42 | 03:44 | started (`make task-start`) | |
| T42 | 03:45 | ticked | |

## What each check cost, per changed line (55240 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| spec-fidelity | 78 | 1 h 51 min | 7574k | 368.8k | 0.001 | 0.1k |
| escalation-check | 2 | 2 min | 133k | 5.0k | 0.000 | 0.0k |
| message-check | 3 | 0 min | 102k | 3.3k | 0.000 | 0.0k |

This report took 63.5 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
