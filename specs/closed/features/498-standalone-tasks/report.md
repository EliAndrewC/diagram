# Feature report - 498-standalone-tasks

Written by `make feature-report F=498` from 23538 events (2026-12-19T17:19 to 2026-12-26T13:36 UTC), 107 commits, the run log and the spec.

<!-- report split into report/ (462 T555): what is where is below -->

Load this file when: you need feature 498's report - where its time went, its rounds, tripwires and costs - or you are about to open or grep a file under its `report/`. Its small sections are below; each large one names its parts, so open the one part you need (a task's rows stand in the part whose range holds it).

WHY: a report's tables ran to megabytes (451's report.md 1,496,878 bytes); a session that read or grepped it whole spent its context on it (the GM 2026-11-27, 462 T555). Each section past 16384 bytes, and the largest others while this index would pass 20000 bytes (477 T245), is cut at its table's rows into parts of at most 20000 bytes, each repeating its heading and its table's header. Do not `cat report/*` or grep the directory broadly: grep with `-l` or `-c` first, then read the one part it names.

## Where the time went

| category | time | share |
|---|---|---|
| idle (over an hour) | 125 h 32 min | - |
| other tool | 83 h 03 min | 48% |
| thinking | 62 h 48 min | 36% |
| tests | 12 h 36 min | 7% |
| waiting: a background run | 7 h 54 min | 5% |
| review | 1 h 32 min | 1% |
| waiting: subagent | 1 h 06 min | 1% |
| dispatching: spec review | 48 min | 0% |
| feature step | 47 min | 0% |
| waiting: the GM | 44 min | 0% |
| docs | 31 min | 0% |
| waiting: round-arbiter | 20 min | 0% |
| edit | 13 min | 0% |
| waiting: close-out-runner | 6 min | 0% |
| waiting: spec-amend | 5 min | 0% |
| waiting: measure-reader | 4 min | 0% |
| waiting: builder | 4 min | 0% |
| waiting: message-check | 4 min | 0% |
| waiting: spec-fidelity-verify | 3 min | 0% |
| waiting: spec-fidelity | 3 min | 0% |
| waiting: fix-reader | 2 min | 0% |
| waiting: process-drift | 2 min | 0% |
| waiting: verdict-apply | 2 min | 0% |
| waiting: process-format | 1 min | 0% |
| dispatching: other subagent | 1 min | 0% |
| waiting: escalation-check | 1 min | 0% |
| dispatching: round arbiter | 0 min | 0% |
| dispatching: claims check | 0 min | 0% |

The session's own time above; its 1621 subagent tool call(s) (of 11077) are counted apart (0 by the subagent transcripts, 1550 by the hook's `by`, 71 by the agents' windows - an estimate; plan D30). The subagents' own work: 321 run(s), 8 h 17 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

In 2 part(s), 23064 bytes, cut at its rows (462 T555):

- `report/02-the-critical-path-and-what-was-spent-1.md` (19974 bytes, rows - to T28)
- `report/02-the-critical-path-and-what-was-spent-2.md` (3424 bytes, rows T19 to all)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| make builder-checks | 36 h 05 min |
| Bash | 17 h 30 min |
| make crate-checks | 3 h 51 min |
| make builder-done | 2 h 27 min |
| make guard-messages | 1 h 57 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| spec-fidelity | 98 | BLOCKED 15, CHANGES REQUIRED 1, CLEAR 71, findings 1 |
| message-check | 15 | FAIL 7, PASS 8 |
| round-arbiter | 10 | CLEAR 2, findings 6 |
| web-fetch | 5 | - |
| measure-reader | 4 | findings 3 |
| escalation-check | 2 | findings 1 |
| process-drift | 2 | findings 2 |
| process-format | 2 | - |
| spec-amend | 2 | FAITHFUL 2, findings 7 |
| spec-cycle | 2 | FAITHFUL 3 |
| verdict-apply | 2 | findings 2 |
| builder | 1 | CLEAR 1, findings 1 |
| fix-reader | 1 | - |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| message-check | clone-sync-hooks | 4 |
| message-check | conflict-marker-hooks | 2 |
| message-check | house-style-hooks | 2 |
| message-check | repo-safety-hooks | 2 |
| spec-fidelity | plan-497-lane-builder-followups-6-T54-aa471ecd | 2 |
| spec-fidelity | plan-498-standalone-tasks-T05-46769ccb | 2 |
| spec-fidelity | plan-498-standalone-tasks-T06-aa471ecd | 2 |
| spec-fidelity | plan-498-standalone-tasks-T23-fb28bb90 | 2 |
| spec-fidelity | plan-498-standalone-tasks-T29-2b23584e | 2 |
| spec-fidelity | plan-498-standalone-tasks-T37-a00c02e1 | 2 |

## Process signals

- gates: none recorded
- spec rounds: none recorded
- plan reviews BLOCKED: 15 recorded in commits, 15 returned
- reversals (A -> B -> A): 0
- check dispatches 0 over 53768 changed lines: cascade ratio 0.00
- tasks ticked: 43 of 45
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 43 (0.000) tagged of 43 tasks ticked; untagged `[bugfix]` lines naming a commit: 0; unclassified: 0 (all three counted: 0 of 43 (0.000))

## Tripwires (FR-010) - what fired, or would have

- none

## Each task, split at its decision points

| task | start to tick | to its last decision | after it | decisions | segments (min) |
|---|---|---|---|---|---|
| T01 | 1 min | 0 min | 1 min | 0 | 1 |
| T14a | 0 min (open) | 0 min | 0 min | 0 | -0 |

## Each task's phases (plan D32)

| task | span (UTC) | ended by | session calls | session working (min) | session waiting (min) | idle (min) | subagents started in it |
|---|---|---|---|---|---|---|---|
| T01 | 05:46-05:47 | the tick or the last event | 6 | 4 | 1 | 0 | - |

## Each task's decision-log skeleton (plan D33) - fill the last column in the retro

| task | UTC | point | what decided it |
|---|---|---|---|
| T01 | 05:46 | started (`make task-start`) | |
| T01 | 05:47 | ticked | |

## What each check cost, per changed line (53768 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| spec-fidelity | 88 | 1 h 26 min | 8002k | 396.7k | 0.002 | 0.1k |
| spec-fidelity-verify | 6 | 19 min | 1963k | 50.4k | 0.000 | 0.0k |
| process-drift | 10 | 8 min | 1227k | 62.3k | 0.000 | 0.0k |
| process-format | 19 | 10 min | 785k | 72.7k | 0.000 | 0.0k |
| message-check | 15 | 2 min | 255k | 11.5k | 0.000 | 0.0k |
| escalation-check | 2 | 1 min | 164k | 3.9k | 0.000 | 0.0k |

This report took 169.0 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
