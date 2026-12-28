# Feature report - 532-factory-own-project

Written by `make feature-report F=532` from 36080 events (2026-12-28T14:46 to 2026-12-28T23:53 UTC), 18 commits, the run log and the spec.

<!-- report split into report/ (462 T555): what is where is below -->

Load this file when: you need feature 532's report - where its time went, its rounds, tripwires and costs - or you are about to open or grep a file under its `report/`. Its small sections are below; each large one names its parts, so open the one part you need (a task's rows stand in the part whose range holds it).

WHY: a report's tables ran to megabytes (451's report.md 1,496,878 bytes); a session that read or grepped it whole spent its context on it (the GM 2026-11-27, 462 T555). Each section past 16384 bytes, and the largest others while this index would pass 20000 bytes (477 T245), is cut at its table's rows into parts of at most 20000 bytes, each repeating its heading and its table's header. Do not `cat report/*` or grep the directory broadly: grep with `-l` or `-c` first, then read the one part it names.

## Where the time went

| category | time | share |
|---|---|---|
| other tool | 40 h 33 min | 46% |
| thinking | 28 h 55 min | 33% |
| tests | 6 h 11 min | 7% |
| waiting: round-arbiter | 4 h 13 min | 5% |
| waiting: the GM | 1 h 53 min | 2% |
| waiting: builder-step-check | 1 h 10 min | 1% |
| waiting: a background run | 1 h 07 min | 1% |
| waiting: subagent | 54 min | 1% |
| feature step | 41 min | 1% |
| review | 40 min | 1% |
| waiting: escalation-check | 31 min | 1% |
| waiting: message-check | 17 min | 0% |
| waiting: measure-reader | 4 min | 0% |
| docs | 4 min | 0% |
| dispatching: spec review | 4 min | 0% |
| edit | 2 min | 0% |
| waiting: spec-amend | 2 min | 0% |
| writing the spec | 0 min | 0% |
| dispatching: other subagent | 0 min | 0% |
| dispatching: round arbiter | 0 min | 0% |

The session's own time above; its 2743 subagent tool call(s) (of 17319) are counted apart (0 by the subagent transcripts, 2743 by the hook's `by`, 0 by the agents' windows - an estimate; plan D30). The subagents' own work: 199 run(s), 7 h 56 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

In 3 part(s), 47811 bytes, cut at its rows (462 T555):

- `report/02-the-critical-path-and-what-was-spent-1.md` (19948 bytes, rows - to S2501)
- `report/02-the-critical-path-and-what-was-spent-2.md` (19962 bytes, rows S2234 to S2449)
- `report/02-the-critical-path-and-what-was-spent-3.md` (8767 bytes, rows S1686 to all)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| Bash | 19 h 23 min |
| make builder-checks | 11 h 08 min |
| make wait-reply | 2 h 35 min |
| make designate | 1 h 55 min |
| make guard-messages | 1 h 43 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| spec-fidelity | 92 | BLOCKED 49, CLEAR 36, findings 2 |
| rule-check | 51 | BLOCKED 18, CLEAR 24 |
| plan-review | 25 | BLOCKED 13, CLEAR 5 |
| round-arbiter | 9 | CLEAR 3, findings 8 |
| builder-step-check | 8 | BLOCKED 1, findings 1 |
| escalation-check | 8 | findings 7 |
| message-check | 7 | FAIL 3, PASS 4 |
| general-purpose | 4 | BLOCKED 2, CLEAR 1 |
| web-fetch | 2 | - |
| builder | 1 | - |
| measure-reader | 1 | findings 1 |
| spec-amend | 1 | FAITHFUL 3, findings 6 |
| spec-cycle | 1 | BLOCKED 1, FAITHFUL 2 |
| spec-fidelity-verify | 1 | FAITHFUL 1, findings 1 |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| message-check | foreground-hooks | 4 |
| rule-check | plan-standalone-tasks-S2621-dae7ba86 | 4 |
| spec-fidelity | plan-standalone-tasks-S2465-46769ccb | 4 |
| spec-fidelity | plan-standalone-tasks-S2625-46769ccb | 4 |
| general-purpose | plan-standalone-tasks-S2605-d4eb6a93 | 3 |
| plan-review | plan-standalone-tasks-S2717-aa471ecd | 3 |
| rule-check | plan-standalone-tasks-S2625-eef4986d | 3 |
| spec-fidelity | plan-standalone-tasks-S2455-79867ddb | 3 |
| spec-fidelity | plan-standalone-tasks-S2460-a73ab23d | 3 |
| spec-fidelity | plan-standalone-tasks-S2555-fb28bb90 | 3 |
| spec-fidelity | plan-standalone-tasks-S2586-aa471ecd | 3 |
| spec-fidelity | plan-standalone-tasks-S2609-aa471ecd | 3 |
| spec-fidelity | plan-standalone-tasks-S2614-e5c77860 | 3 |
| spec-fidelity | plan-standalone-tasks-S2621-a00c02e1 | 3 |
| plan-review | plan-532-factory-own-project-T06-aee352d0 | 2 |
| plan-review | plan-532-factory-own-project-T07-46769ccb | 2 |
| plan-review | plan-standalone-tasks-S2614-e5c77860 | 2 |
| plan-review | plan-standalone-tasks-S2632-a00c02e1 | 2 |
| plan-review | plan-standalone-tasks-S2662-aee352d0 | 2 |
| rule-check | plan-532-factory-own-project-T06-be00be37 | 2 |
| rule-check | plan-532-factory-own-project-T07-eef4986d | 2 |
| rule-check | plan-standalone-tasks-S1384-c1eeb96d | 2 |
| rule-check | plan-standalone-tasks-S2430-fd79b246 | 2 |
| rule-check | plan-standalone-tasks-S2601-c1eeb96d | 2 |
| rule-check | plan-standalone-tasks-S2605-d4eb6a93 | 2 |
| rule-check | plan-standalone-tasks-S2605-fdc79e69 | 2 |
| rule-check | plan-standalone-tasks-S2609-c1eeb96d | 2 |
| rule-check | plan-standalone-tasks-S2617-c1eeb96d | 2 |
| rule-check | plan-standalone-tasks-S2625-8e11a6ab | 2 |
| rule-check | plan-standalone-tasks-S2626-be00be37 | 2 |
| rule-check | plan-standalone-tasks-S2632-dae7ba86 | 2 |
| rule-check | plan-standalone-tasks-S2633-be00be37 | 2 |
| rule-check | plan-standalone-tasks-S2635-1647167a | 2 |
| rule-check | plan-standalone-tasks-S2658-f430861c | 2 |
| rule-check | plan-standalone-tasks-S2717-c1eeb96d | 2 |
| spec-fidelity | plan-532-factory-own-project-T01-46769ccb | 2 |
| spec-fidelity | plan-532-factory-own-project-T03-aee352d0 | 2 |
| spec-fidelity | plan-532-factory-own-project-T04-aee352d0 | 2 |
| spec-fidelity | plan-standalone-tasks-S2091-2b23584e | 2 |
| spec-fidelity | plan-standalone-tasks-S2274-4ab9c28f | 2 |
| spec-fidelity | plan-standalone-tasks-S2275-e5c77860 | 2 |
| spec-fidelity | plan-standalone-tasks-S2276-a00c02e1 | 2 |
| spec-fidelity | plan-standalone-tasks-S2279-4ab9c28f | 2 |
| spec-fidelity | plan-standalone-tasks-S2425-fb28bb90 | 2 |
| spec-fidelity | plan-standalone-tasks-S2441-aa471ecd | 2 |
| spec-fidelity | plan-standalone-tasks-S2442-aee352d0 | 2 |
| spec-fidelity | plan-standalone-tasks-S2445-a4adae92 | 2 |
| spec-fidelity | plan-standalone-tasks-S2449-a00c02e1 | 2 |
| spec-fidelity | plan-standalone-tasks-S2497-aa471ecd | 2 |
| spec-fidelity | plan-standalone-tasks-S2511-fb28bb90 | 2 |
| spec-fidelity | plan-standalone-tasks-S2518-aee352d0 | 2 |
| spec-fidelity | plan-standalone-tasks-S2532-aee352d0 | 2 |
| spec-fidelity | plan-standalone-tasks-S2592-a00c02e1 | 2 |
| spec-fidelity | plan-standalone-tasks-S2601-aa471ecd | 2 |
| spec-fidelity | plan-standalone-tasks-S2605-a73ab23d | 2 |
| spec-fidelity | plan-standalone-tasks-S2616-fb28bb90 | 2 |
| spec-fidelity | plan-standalone-tasks-S2617-aa471ecd | 2 |
| spec-fidelity | plan-standalone-tasks-S2626-aee352d0 | 2 |
| spec-fidelity | plan-standalone-tasks-S2632-a00c02e1 | 2 |
| spec-fidelity | plan-standalone-tasks-S2633-aee352d0 | 2 |
| spec-fidelity | plan-standalone-tasks-S2635-fb28bb90 | 2 |

## Process signals

- gates: none recorded
- spec rounds: none recorded
- plan reviews BLOCKED: 6 recorded in commits, 49 returned
- reversals (A -> B -> A): 1 - S2609.md 19:37
- check dispatches 0 over 0 changed lines: cascade ratio 0.00
- tasks ticked: 7 of 8
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 7 (0.000) tagged of 7 tasks ticked; untagged `[bugfix]` lines naming a commit: 0; unclassified: 0 (all three counted: 0 of 7 (0.000))
- bugs filed by severity: showstopper 0, critical 0, major 0, minor 0, theoretical 0; with none said 0

## Tripwires (FR-010) - what fired, or would have

- 19:37 reversal:/diagram/.worktrees/b6/specs/open/standalone-tasks/S2609.md

## What each check cost, per changed line (0 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| spec-fidelity | 86 | 3 h 51 min | 67665k | 1111.5k | 86.000 | 67665.0k |
| rule-check | 42 | 1 h 04 min | 18433k | 487.3k | 42.000 | 18433.0k |
| plan-review | 18 | 1 h 03 min | 6850k | 201.2k | 18.000 | 6850.0k |
| escalation-check | 8 | 7 min | 883k | 26.2k | 8.000 | 883.0k |
| spec-fidelity-verify | 3 | 1 min | 212k | 8.6k | 3.000 | 212.0k |
| message-check | 8 | 1 min | 97k | 7.9k | 8.000 | 97.0k |

This report took 31.9 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
