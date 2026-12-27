# Feature report - 529-process-changes-learn

Written by `make feature-report F=529` from 9550 events (2026-12-25T16:58 to 2026-12-27T17:59 UTC), 35 commits, the run log and the spec.

<!-- report split into report/ (462 T555): what is where is below -->

Load this file when: you need feature 529's report - where its time went, its rounds, tripwires and costs - or you are about to open or grep a file under its `report/`. Its small sections are below; each large one names its parts, so open the one part you need (a task's rows stand in the part whose range holds it).

WHY: a report's tables ran to megabytes (451's report.md 1,496,878 bytes); a session that read or grepped it whole spent its context on it (the GM 2026-11-27, 462 T555). Each section past 16384 bytes, and the largest others while this index would pass 20000 bytes (477 T245), is cut at its table's rows into parts of at most 20000 bytes, each repeating its heading and its table's header. Do not `cat report/*` or grep the directory broadly: grep with `-l` or `-c` first, then read the one part it names.

## Where the time went

| category | time | share |
|---|---|---|
| idle (over an hour) | 37 h 41 min | - |
| thinking | 12 h 59 min | 47% |
| other tool | 11 h 35 min | 42% |
| tests | 1 h 35 min | 6% |
| review | 19 min | 1% |
| waiting: the GM | 15 min | 1% |
| waiting: a background run | 15 min | 1% |
| feature step | 9 min | 1% |
| waiting: spec-amend | 7 min | 0% |
| docs | 3 min | 0% |
| dispatching: spec review | 3 min | 0% |
| waiting: message-check | 2 min | 0% |
| edit | 1 min | 0% |
| waiting: spec-fidelity | 1 min | 0% |
| waiting: measure-reader | 0 min | 0% |
| waiting: spec-cycle | 0 min | 0% |
| dispatching: round arbiter | 0 min | 0% |
| waiting: escalation-check | 0 min | 0% |
| dispatching: other subagent | 0 min | 0% |
| waiting: spec-fidelity-verify | 0 min | 0% |

The session's own time above; its 1477 subagent tool call(s) (of 4562) are counted apart (0 by the subagent transcripts, 1471 by the hook's `by`, 6 by the agents' windows - an estimate; plan D30). The subagents' own work: 160 run(s), 6 h 19 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

In 1 part(s), 17459 bytes, cut at its rows (462 T555):

- `report/02-the-critical-path-and-what-was-spent-1.md` (17459 bytes, rows - to all)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| Bash | 6 h 47 min |
| make builder-checks | 2 h 36 min |
| make guard-messages | 31 min |
| make builder-done | 21 min |
| make wait-reply | 3 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| spec-fidelity | 86 | BLOCKED 26, CHANGES REQUIRED 2, CLEAR 37, FAITHFUL 1 |
| message-check | 5 | FAIL 4, PASS 2 |
| round-arbiter | 4 | CLEAR 2, findings 2 |
| spec-amend | 4 | BLOCKED 1, FAITHFUL 5, findings 11 |
| spec-cycle | 4 | CLEAR 1, FAITHFUL 5 |
| escalation-check | 2 | findings 2 |
| spec-fidelity-verify | 2 | CHANGES REQUIRED 1, FAITHFUL 4, findings 3 |
| general-purpose | 1 | findings 1 |
| measure-reader | 1 | findings 1 |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| spec-fidelity | plan-standalone-tasks-S1539-46769ccb | 8 |
| message-check | escalation-hooks | 4 |
| spec-fidelity | plan-529-process-changes-learn-T14-fb28bb90 | 4 |
| spec-fidelity | plan-standalone-tasks-S1090-fb28bb90 | 4 |
| spec-fidelity | plan-529-process-changes-learn-T07-3c699297 | 3 |
| spec-fidelity | plan-529-process-changes-learn-T01-aee352d0 | 2 |
| spec-fidelity | plan-529-process-changes-learn-T05-2b23584e | 2 |
| spec-fidelity | plan-529-process-changes-learn-T10-46769ccb | 2 |
| spec-fidelity | plan-529-process-changes-learn-T12-aa471ecd | 2 |
| spec-fidelity | plan-529-process-changes-learn-T15-fb28bb90 | 2 |
| spec-fidelity | plan-standalone-tasks-S1089-fb28bb90 | 2 |
| spec-fidelity | plan-standalone-tasks-S1507-2b23584e | 2 |
| spec-fidelity | plan-standalone-tasks-S1510-aa471ecd | 2 |
| spec-fidelity | plan-standalone-tasks-S1513-fb28bb90 | 2 |
| spec-fidelity | plan-standalone-tasks-S1518-a4adae92 | 2 |
| spec-fidelity | plan-standalone-tasks-S1526-79867ddb | 2 |
| spec-fidelity | plan-standalone-tasks-S1532-46769ccb | 2 |

## Process signals

- gates: none recorded
- spec rounds: none recorded
- plan reviews BLOCKED: 15 recorded in commits, 26 returned
- reversals (A -> B -> A): 0
- check dispatches 0 over 16660 changed lines: cascade ratio 0.00
- tasks ticked: 16 of 17
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 16 (0.000) tagged of 16 tasks ticked; untagged `[bugfix]` lines naming a commit: 1; unclassified: 0 (all three counted: 1 of 16 (0.062, about 1 in 16.0))

## Tripwires (FR-010) - what fired, or would have

- none

## What each check cost, per changed line (16660 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| spec-fidelity | 67 | 2 h 15 min | 22600k | 564.0k | 0.004 | 1.4k |
| spec-fidelity-verify | 9 | 13 min | 5010k | 52.0k | 0.001 | 0.3k |
| escalation-check | 2 | 2 min | 743k | 12.3k | 0.000 | 0.0k |
| process-drift | 2 | 3 min | 221k | 20.2k | 0.000 | 0.0k |
| process-format | 4 | 3 min | 201k | 24.5k | 0.000 | 0.0k |
| message-check | 6 | 1 min | 94k | 10.7k | 0.000 | 0.0k |

This report took 23.1 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
