# Feature report - 528-undocumented-process-decisions

Written by `make feature-report F=528` from 49685 events (2026-12-25T04:37 to 2026-12-25T17:18 UTC), 114 commits, the run log and the spec.

<!-- report split into report/ (462 T555): what is where is below -->

Load this file when: you need feature 528's report - where its time went, its rounds, tripwires and costs - or you are about to open or grep a file under its `report/`. Its small sections are below; each large one names its parts, so open the one part you need (a task's rows stand in the part whose range holds it).

WHY: a report's tables ran to megabytes (451's report.md 1,496,878 bytes); a session that read or grepped it whole spent its context on it (the GM 2026-11-27, 462 T555). Each section past 16384 bytes, and the largest others while this index would pass 20000 bytes (477 T245), is cut at its table's rows into parts of at most 20000 bytes, each repeating its heading and its table's header. Do not `cat report/*` or grep the directory broadly: grep with `-l` or `-c` first, then read the one part it names.

## Where the time went

| category | time | share |
|---|---|---|
| other tool | 93 h 59 min | 55% |
| thinking | 46 h 03 min | 27% |
| tests | 14 h 48 min | 9% |
| waiting: a background run | 4 h 57 min | 3% |
| review | 2 h 34 min | 1% |
| waiting: subagent | 1 h 43 min | 1% |
| feature step | 1 h 26 min | 1% |
| waiting: the GM | 1 h 25 min | 1% |
| waiting: process-format | 1 h 15 min | 1% |
| idle (over an hour) | 1 h 11 min | - |
| waiting: spec-fidelity | 1 h 04 min | 1% |
| waiting: message-check | 42 min | 0% |
| waiting: source-applicability | 31 min | 0% |
| waiting: round-arbiter | 30 min | 0% |
| docs | 22 min | 0% |
| waiting: quote-check | 14 min | 0% |
| waiting: record-format | 9 min | 0% |
| waiting: general-purpose | 8 min | 0% |
| waiting: measure-reader | 7 min | 0% |
| edit | 5 min | 0% |
| dispatching: spec review | 2 min | 0% |
| waiting: escalation-check | 2 min | 0% |
| waiting: verdict-apply | 1 min | 0% |
| dispatching: other subagent | 1 min | 0% |
| waiting: spec-fidelity-verify | 0 min | 0% |
| gate | 0 min | 0% |
| writing the spec | 0 min | 0% |
| dispatching: record check | 0 min | 0% |
| dispatching: round arbiter | 0 min | 0% |

The session's own time above; its 3630 subagent tool call(s) (of 23786) are counted apart (0 by the subagent transcripts, 3558 by the hook's `by`, 72 by the agents' windows - an estimate; plan D30). The subagents' own work: 738 run(s), 14 h 16 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

In 3 part(s), 50283 bytes, cut at its rows (462 T555):

- `report/02-the-critical-path-and-what-was-spent-1.md` (19974 bytes, rows - to S62)
- `report/02-the-critical-path-and-what-was-spent-2.md` (19942 bytes, rows S63 to S134)
- `report/02-the-critical-path-and-what-was-spent-3.md` (11233 bytes, rows S160 to all)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| Bash | 43 h 30 min |
| make builder-checks | 34 h 34 min |
| make builder-done | 6 h 47 min |
| make guard-messages | 3 h 53 min |
| make plan-section | 1 h 34 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| spec-fidelity | 202 | BLOCKED 19, CLEAR 176, findings 2 |
| process-format | 195 | - |
| general-purpose | 29 | findings 18 |
| message-check | 19 | FAIL 11, PASS 11 |
| round-arbiter | 8 | CLEAR 6, findings 2 |
| measure-reader | 4 | findings 4 |
| spec-fidelity-verify | 4 | FAITHFUL 1 |
| escalation-check | 3 | findings 4 |
| quote-check | 3 | findings 3 |
| record-format | 3 | clean 1, findings 1 |
| verdict-apply | 3 | findings 3 |
| spec-cycle | 2 | FAITHFUL 1 |
| builder-step-check | 1 | - |
| source-applicability | 1 | findings 1 |
| spec-amend | 1 | FAITHFUL 1, findings 3 |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| message-check | escalation-hooks | 6 |
| message-check | finished-run-hooks | 3 |
| message-check | pair-hooks | 3 |
| spec-fidelity | plan-528-undocumented-process-decisions-T06-a25d254c | 3 |
| spec-fidelity | plan-528-undocumented-process-decisions-T71-74cb66c3 | 3 |
| message-check | main-tree-hooks | 2 |
| spec-fidelity | plan-491-fast-tests-T25-2b23584e | 2 |
| spec-fidelity | plan-491-fast-tests-T78-46769ccb | 2 |
| spec-fidelity | plan-526-lane-builder-followups-16-T33-79867ddb | 2 |
| spec-fidelity | plan-527-lane-builder-followups-17-T50-fb28bb90 | 2 |
| spec-fidelity | plan-527-lane-builder-followups-17-T65-aa471ecd | 2 |
| spec-fidelity | plan-528-undocumented-process-decisions-T35-7b38e4dd | 2 |
| spec-fidelity | plan-528-undocumented-process-decisions-T63-79b90146 | 2 |
| spec-fidelity | plan-528-undocumented-process-decisions-T64-4d8b331c | 2 |
| spec-fidelity | plan-528-undocumented-process-decisions-T68-7b38e4dd | 2 |
| spec-fidelity | plan-528-undocumented-process-decisions-T76-da482f6b | 2 |
| spec-fidelity | plan-standalone-tasks-S108-a4adae92 | 2 |
| spec-fidelity | plan-standalone-tasks-S128-a73ab23d | 2 |
| spec-fidelity | plan-standalone-tasks-S159-79867ddb | 2 |
| spec-fidelity | plan-standalone-tasks-S166-79867ddb | 2 |
| spec-fidelity | plan-standalone-tasks-S34-cafcd2fd | 2 |
| spec-fidelity | plan-standalone-tasks-S8-aee352d0 | 2 |

## Process signals

- gates: none recorded
- spec rounds: none recorded
- plan reviews BLOCKED: 2 recorded in commits, 19 returned
- reversals (A -> B -> A): 2 - guard_file_hooks.rs 05:04; Makefile 07:18
- check dispatches 7 over 17791 changed lines: cascade ratio 0.00
- tasks ticked: 93 of 93
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 93 (0.000) tagged of 93 tasks ticked; untagged `[bugfix]` lines naming a commit: 0; unclassified: 0 (all three counted: 0 of 93 (0.000))

## Tripwires (FR-010) - what fired, or would have

- 05:04 reversal:/diagram/.worktrees/b5/rust/guard/command_rules/src/guards/guard_file_hooks.rs
- 07:18 reversal:/diagram/.worktrees/light3/Makefile

## What each check cost, per changed line (17791 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| process-format | 221 | 3 h 14 min | 14128k | 1383.3k | 0.012 | 0.8k |
| spec-fidelity | 198 | 2 h 10 min | 12332k | 674.6k | 0.011 | 0.7k |
| process-drift | 16 | 12 min | 1736k | 83.0k | 0.001 | 0.1k |
| escalation-check | 4 | 8 min | 1257k | 15.2k | 0.000 | 0.1k |
| message-check | 22 | 4 min | 455k | 33.7k | 0.001 | 0.0k |
| record-format | 2 | 1 min | 188k | 2.7k | 0.000 | 0.0k |
| source-applicability | 1 | 2 min | 150k | 3.9k | 0.000 | 0.0k |
| quote-check | 3 | 1 min | 121k | 3.7k | 0.000 | 0.0k |
| spec-fidelity-verify | 4 | 0 min | 42k | 2.5k | 0.000 | 0.0k |

This report took 74.7 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
