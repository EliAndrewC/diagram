# Feature report - 496-retire-spec-kit

Written by `make feature-report F=496` from 20828 events (2026-12-18T18:43 to 2026-12-26T09:20 UTC), 90 commits, the run log and the spec.

<!-- report split into report/ (462 T555): what is where is below -->

Load this file when: you need feature 496's report - where its time went, its rounds, tripwires and costs - or you are about to open or grep a file under its `report/`. Its small sections are below; each large one names its parts, so open the one part you need (a task's rows stand in the part whose range holds it).

WHY: a report's tables ran to megabytes (451's report.md 1,496,878 bytes); a session that read or grepped it whole spent its context on it (the GM 2026-11-27, 462 T555). Each section past 16384 bytes, and the largest others while this index would pass 20000 bytes (477 T245), is cut at its table's rows into parts of at most 20000 bytes, each repeating its heading and its table's header. Do not `cat report/*` or grep the directory broadly: grep with `-l` or `-c` first, then read the one part it names.

## Where the time went

| category | time | share |
|---|---|---|
| other tool | 64 h 16 min | 52% |
| thinking | 34 h 41 min | 28% |
| idle (over an hour) | 16 h 44 min | - |
| tests | 11 h 11 min | 9% |
| waiting: a background run | 5 h 47 min | 5% |
| review | 1 h 34 min | 1% |
| waiting: subagent | 1 h 11 min | 1% |
| waiting: the GM | 58 min | 1% |
| feature step | 58 min | 1% |
| docs | 32 min | 0% |
| waiting: builder | 23 min | 0% |
| edit | 15 min | 0% |
| waiting: spec-fidelity | 14 min | 0% |
| waiting: spec-fidelity-verify | 7 min | 0% |
| waiting: round-arbiter | 4 min | 0% |
| waiting: verdict-apply | 4 min | 0% |
| waiting: spec-amend | 3 min | 0% |
| waiting: process-drift | 3 min | 0% |
| waiting: measure-reader | 3 min | 0% |
| waiting: close-out-runner | 2 min | 0% |
| waiting: process-format | 1 min | 0% |
| waiting: escalation-check | 1 min | 0% |
| waiting: message-check | 1 min | 0% |
| dispatching: spec review | 1 min | 0% |
| dispatching: other subagent | 0 min | 0% |
| dispatching: claims check | 0 min | 0% |
| waiting: claude-code-guide | 0 min | 0% |
| waiting: fix-reader | 0 min | 0% |
| dispatching: round arbiter | 0 min | 0% |

The session's own time above; its 2113 subagent tool call(s) (of 9736) are counted apart (0 by the subagent transcripts, 1987 by the hook's `by`, 126 by the agents' windows - an estimate; plan D30). The subagents' own work: 303 run(s), 15 h 19 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

In 2 part(s), 21437 bytes, cut at its rows (462 T555):

- `report/02-the-critical-path-and-what-was-spent-1.md` (19949 bytes, rows - to T88)
- `report/02-the-critical-path-and-what-was-spent-2.md` (1822 bytes, rows T01 to all)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| make builder-checks | 27 h 08 min |
| Bash | 21 h 11 min |
| make process-refs | 2 h 29 min |
| make builder-done | 2 h 00 min |
| make tiers | 1 h 37 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| spec-fidelity | 74 | BLOCKED 4, CLEAR 50 |
| round-arbiter | 9 | findings 8 |
| message-check | 8 | FAIL 3, PASS 5 |
| builder | 7 | findings 12 |
| measure-reader | 7 | findings 6 |
| spec-amend | 6 | FAITHFUL 7, findings 19 |
| spec-cycle | 6 | CHANGES REQUIRED 2, FAITHFUL 7, findings 2 |
| process-format | 4 | - |
| verdict-apply | 4 | findings 4 |
| claims-triage | 3 | - |
| claude-code-guide | 2 | - |
| escalation-check | 2 | findings 2 |
| impl-drift | 2 | findings 1 |
| process-drift | 2 | findings 2 |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| claims-triage | process-triage | 2 |
| impl-drift | claims-owed | 2 |
| message-check | conflict-marker-hooks | 2 |
| message-check | feature-approval-hooks | 2 |
| message-check | source-block-hooks | 2 |
| process-drift | process-claims | 2 |
| spec-fidelity | plan-489-lane-builder-followups-2-T92-fb28bb90 | 2 |
| spec-fidelity | plan-494-lane-builder-followups-5-T56-a00c02e1 | 2 |
| spec-fidelity | plan-494-lane-builder-followups-5-blocks-T40-04505fbf | 2 |

## Process signals

- gates: none recorded
- spec rounds: none recorded
- plan reviews BLOCKED: 3 recorded in commits, 4 returned
- reversals (A -> B -> A): 0
- check dispatches 2 over 23263 changed lines: cascade ratio 0.00
- tasks ticked: 38 of 39
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 38 (0.000) tagged of 38 tasks ticked; untagged `[bugfix]` lines naming a commit: 0; unclassified: 0 (all three counted: 0 of 38 (0.000))

## Tripwires (FR-010) - what fired, or would have

- none

## Each task, split at its decision points

| task | start to tick | to its last decision | after it | decisions | segments (min) |
|---|---|---|---|---|---|
| T01 | 1 min | 0 min | 1 min | 0 | 1 |
| T02 | 0 min | 0 min | 0 min | 0 | 0 |
| T03 | 0 min | 0 min | 0 min | 0 | 0 |
| T04 | 1 min | 0 min | 1 min | 0 | 1 |
| T05 | 5 min | 0 min | 5 min | 0 | 5 |
| T06 | 3 min | 0 min | 3 min | 0 | 3 |
| T07 | 0 min | 0 min | 0 min | 0 | 0 |
| T08 | 0 min | 0 min | 0 min | 0 | 0 |
| T15 | 51 min | 35 min | 15 min | 5 | 4, 13, 5, 8, 6, 15 |
| T11 | 0 min | 0 min | 0 min | 0 | 0 |
| T33 | 0 min | 0 min | 0 min | 0 | 0 |

## Each task's phases (plan D32)

| task | span (UTC) | ended by | session calls | session working (min) | session waiting (min) | idle (min) | subagents started in it |
|---|---|---|---|---|---|---|---|
| T01 | 00:55-00:56 | the tick or the last event | 1 | 3 | 0 | 0 | - |
| T02 | 01:46-01:46 | the tick or the last event | 0 | 3 | 0 | 0 | close-out-runner x1 (0 min) |
| T03 | 01:57-01:58 | the tick or the last event | 1 | 4 | 0 | 0 | - |
| T04 | 02:11-02:12 | the tick or the last event | 5 | 6 | 1 | 0 | - |
| T05 | 02:17-02:22 | the tick or the last event | 20 | 42 | 5 | 0 | - |
| T06 | 02:32-02:35 | the tick or the last event | 18 | 21 | 0 | 0 | - |
| T07 | 02:44-02:44 | the tick or the last event | 0 | 1 | 0 | 0 | - |
| T08 | 02:49-02:49 | the tick or the last event | 4 | 2 | 0 | 0 | - |
| T15 | 02:50-02:54 | spec-fidelity CLEAR | 59 | 21 | 3 | 0 | spec-fidelity x1 (1 min) |
| T15 | 02:54-03:07 | round-arbiter findings | 35 | 61 | 12 | 0 | round-arbiter x1 (3 min) |
| T15 | 03:07-03:12 | spec-fidelity BLOCKED | 19 | 23 | 3 | 0 | spec-fidelity x1 (2 min) |
| T15 | 03:12-03:20 | spec-fidelity CLEAR | 15 | 31 | 7 | 0 | spec-fidelity x1 (0 min) |
| T15 | 03:20-03:25 | round-arbiter | 12 | 27 | 2 | 0 | builder x1, close-out-runner x3, round-arbiter x1 (6 min) |
| T15 | 03:25-03:41 | the tick or the last event | 127 | 93 | 4 | 0 | close-out-runner x5, measure-reader x1 (6 min) |
| T11 | 07:42-07:43 | the tick or the last event | 0 | 1 | 0 | 0 | - |
| T33 | 09:30-09:30 | the tick or the last event | 1 | 1 | 0 | 0 | - |

## Each task's decision-log skeleton (plan D33) - fill the last column in the retro

| task | UTC | point | what decided it |
|---|---|---|---|
| T01 | 00:55 | started (`make task-start`) | |
| T01 | 00:56 | ticked | |
| T02 | 01:46 | started (`make task-start`) | |
| T02 | 01:46 | process-drift returned (1 min) | |
| T02 | 01:46 | ticked | |
| T03 | 01:57 | started (`make task-start`) | |
| T03 | 01:58 | ticked | |
| T04 | 02:11 | started (`make task-start`) | |
| T04 | 02:12 | ticked | |
| T05 | 02:17 | started (`make task-start`) | |
| T05 | 02:22 | ticked | |
| T06 | 02:32 | started (`make task-start`) | |
| T06 | 02:35 | ticked | |
| T07 | 02:44 | started (`make task-start`) | |
| T07 | 02:44 | ticked | |
| T08 | 02:49 | started (`make task-start`) | |
| T08 | 02:49 | ticked | |
| T15 | 02:50 | started (`make task-start`) | |
| T15 | 02:54 | spec-fidelity returned CLEAR (1 min) | |
| T15 | 03:07 | round-arbiter returned findings (3 min) | |
| T15 | 03:12 | spec-fidelity returned BLOCKED (2 min) | |
| T15 | 03:20 | spec-fidelity returned CLEAR (0 min) | |
| T15 | 03:20 | close-out-runner returned (0 min) | |
| T15 | 03:24 | builder returned findings (4 min) | |
| T15 | 03:24 | close-out-runner returned (0 min) | |
| T15 | 03:24 | close-out-runner returned (0 min) | |
| T15 | 03:25 | round-arbiter returned (1 min) | |
| T15 | 03:25 | close-out-runner returned (0 min) | |
| T15 | 03:26 | close-out-runner returned (1 min) | |
| T15 | 03:26 | close-out-runner returned (0 min) | |
| T15 | 03:28 | close-out-runner returned (2 min) | |
| T15 | 03:28 | close-out-runner returned (0 min) | |
| T15 | 03:32 | measure-reader returned findings (4 min) | |
| T15 | 03:41 | ticked | |
| T11 | 07:42 | started (`make task-start`) | |
| T11 | 07:43 | ticked | |
| T33 | 09:30 | started (`make task-start`) | |
| T33 | 09:30 | ticked | |

## What each check cost, per changed line (23263 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| spec-fidelity-verify | 15 | 26 min | 6841k | 95.0k | 0.001 | 0.3k |
| spec-fidelity | 57 | 1 h 02 min | 6034k | 239.1k | 0.002 | 0.3k |
| process-drift | 9 | 7 min | 1297k | 53.2k | 0.000 | 0.1k |
| process-format | 17 | 10 min | 784k | 75.9k | 0.001 | 0.0k |
| escalation-check | 2 | 1 min | 209k | 5.4k | 0.000 | 0.0k |
| message-check | 8 | 1 min | 125k | 6.7k | 0.000 | 0.0k |
| impl-drift | 2 | 0 min | 64k | 2.0k | 0.000 | 0.0k |

This report took 89.9 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
