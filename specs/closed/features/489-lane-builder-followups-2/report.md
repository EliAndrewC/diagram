# Feature report - 489-lane-builder-followups-2

Written by `make feature-report F=489` from 3395 events (2026-12-16T16:37 to 2026-12-25T10:12 UTC), 183 commits, the run log and the spec.

<!-- report split into report/ (462 T555): what is where is below -->

Load this file when: you need feature 489's report - where its time went, its rounds, tripwires and costs - or you are about to open or grep a file under its `report/`. Its small sections are below; each large one names its parts, so open the one part you need (a task's rows stand in the part whose range holds it).

WHY: a report's tables ran to megabytes (451's report.md 1,496,878 bytes); a session that read or grepped it whole spent its context on it (the GM 2026-11-27, 462 T555). Each section past 16384 bytes, and the largest others while this index would pass 20000 bytes (477 T245), is cut at its table's rows into parts of at most 20000 bytes, each repeating its heading and its table's header. Do not `cat report/*` or grep the directory broadly: grep with `-l` or `-c` first, then read the one part it names.

## Where the time went

| category | time | share |
|---|---|---|
| thinking | 49 h 37 min | 88% |
| idle (over an hour) | 33 h 39 min | - |
| other tool | 3 h 26 min | 6% |
| review | 2 h 29 min | 4% |
| feature step | 51 min | 2% |
| tests | 2 min | 0% |
| dispatching: spec review | 1 min | 0% |
| waiting: spec-fidelity | 1 min | 0% |
| docs | 0 min | 0% |
| dispatching: claims check | 0 min | 0% |
| dispatching: round arbiter | 0 min | 0% |
| dispatching: other subagent | 0 min | 0% |

The session's own time above; its 933 subagent tool call(s) (of 1643) are counted apart (0 by the subagent transcripts, 933 by the hook's `by`, 0 by the agents' windows - an estimate; plan D30). The subagents' own work: 76 run(s), 6 h 10 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

In 2 part(s), 20164 bytes, cut at its rows (462 T555):

- `report/02-the-critical-path-and-what-was-spent-1.md` (19864 bytes, rows - to all)
- `report/02-the-critical-path-and-what-was-spent-2.md` (398 bytes)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| make builder-done | 1 h 43 min |
| make plan-section | 25 min |
| make task-withdraw | 9 min |
| make process-refs | 7 min |
| make gm-reviewed | 6 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| spec-fidelity | 67 | BLOCKED 9, CLEAR 57 |
| builder | 4 | CLEAR 2, findings 3 |
| round-arbiter | 3 | BLOCKED 1, CLEAR 2 |
| message-check | 1 | FAIL 1, PASS 1 |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| spec-fidelity | plan-489-lane-builder-followups-2-T78-a00c02e1 | 3 |
| spec-fidelity | plan-489-lane-builder-followups-2-T47-46769ccb | 2 |
| spec-fidelity | plan-489-lane-builder-followups-2-T72-46769ccb | 2 |
| spec-fidelity | plan-489-lane-builder-followups-2-T98-aa471ecd | 2 |

## Process signals

- gates: green 5, red 1
- spec rounds: none recorded
- plan reviews BLOCKED: 69 recorded in commits, 9 returned
- reversals (A -> B -> A): 0
- check dispatches 0 over 42501 changed lines: cascade ratio 0.00
- tasks ticked: 71 of 72
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 71 (0.000) tagged of 71 tasks ticked; untagged `[bugfix]` lines naming a commit: 3; unclassified: 0 (all three counted: 3 of 71 (0.042, about 1 in 23.7))

## Tripwires (FR-010) - what fired, or would have

- none

## What each check cost, per changed line (42501 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| spec-fidelity | 66 | 1 h 27 min | 7880k | 329.4k | 0.002 | 0.2k |
| message-check | 2 | 0 min | 33k | 1.0k | 0.000 | 0.0k |

This report took 125.6 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
