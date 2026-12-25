# Feature report - 495-task-procedures-by-kind-3

Written by `make feature-report F=495` from 5555 events (2026-12-18T08:51 to 2026-12-25T12:58 UTC), 197 commits, the run log and the spec.

<!-- report split into report/ (462 T555): what is where is below -->

Load this file when: you need feature 495's report - where its time went, its rounds, tripwires and costs - or you are about to open or grep a file under its `report/`. Its small sections are below; each large one names its parts, so open the one part you need (a task's rows stand in the part whose range holds it).

WHY: a report's tables ran to megabytes (451's report.md 1,496,878 bytes); a session that read or grepped it whole spent its context on it (the GM 2026-11-27, 462 T555). Each section past 16384 bytes, and the largest others while this index would pass 20000 bytes (477 T245), is cut at its table's rows into parts of at most 20000 bytes, each repeating its heading and its table's header. Do not `cat report/*` or grep the directory broadly: grep with `-l` or `-c` first, then read the one part it names.

## Where the time went

| category | time | share |
|---|---|---|
| idle (over an hour) | 151 h 13 min | - |
| thinking | 33 h 51 min | 66% |
| other tool | 10 h 16 min | 20% |
| review | 2 h 21 min | 5% |
| feature step | 1 h 22 min | 3% |
| waiting: the GM | 53 min | 2% |
| waiting: a background run | 34 min | 1% |
| tests | 31 min | 1% |
| waiting: subagent | 26 min | 1% |
| dispatching: spec review | 17 min | 1% |
| waiting: verdict-apply | 9 min | 0% |
| waiting: general-purpose | 6 min | 0% |
| waiting: spec-amend | 3 min | 0% |
| waiting: process-format | 3 min | 0% |
| waiting: measure-reader | 2 min | 0% |
| waiting: escalation-check | 1 min | 0% |
| edit | 1 min | 0% |
| waiting: round-arbiter | 0 min | 0% |
| waiting: spec-fidelity | 0 min | 0% |
| dispatching: other subagent | 0 min | 0% |
| waiting: close-out-runner | 0 min | 0% |
| dispatching: round arbiter | 0 min | 0% |
| dispatching: claims check | 0 min | 0% |

The session's own time above; its 1158 subagent tool call(s) (of 2526) are counted apart (0 by the subagent transcripts, 1151 by the hook's `by`, 7 by the agents' windows - an estimate; plan D30). The subagents' own work: 144 run(s), 5 h 19 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

In 2 part(s), 22517 bytes, cut at its rows (462 T555):

- `report/02-the-critical-path-and-what-was-spent-1.md` (19972 bytes, rows - to T49)
- `report/02-the-critical-path-and-what-was-spent-2.md` (2879 bytes, rows T73 to all)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| make builder-done | 4 h 17 min |
| make builder-checks | 1 h 24 min |
| Bash | 42 min |
| make file-staged | 19 min |
| make process-refs | 16 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| spec-fidelity | 74 | BLOCKED 9, CHANGES REQUIRED 2, CLEAR 50, FAITHFUL 2, findings 1 |
| spec-amend | 12 | FAITHFUL 9, clean 1, findings 4 |
| spec-cycle | 11 | FAITHFUL 7, findings 4 |
| verdict-apply | 8 | findings 6 |
| process-format | 6 | - |
| builder | 4 | CLEAR 1, findings 4 |
| measure-reader | 4 | findings 2 |
| round-arbiter | 4 | CLEAR 2, findings 2 |
| escalation-check | 1 | findings 1 |
| general-purpose | 1 | findings 1 |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| spec-fidelity | plan-526-lane-builder-followups-16-T43-2b23584e | 3 |
| spec-fidelity | plan-491-fast-tests-T43-46769ccb | 2 |

## Process signals

- gates: none recorded
- spec rounds: none recorded
- plan reviews BLOCKED: 49 recorded in commits, 9 returned
- reversals (A -> B -> A): 0
- check dispatches 0 over 13872 changed lines: cascade ratio 0.00
- tasks ticked: 80 of 82
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 80 (0.000) tagged of 80 tasks ticked; untagged `[bugfix]` lines naming a commit: 3; unclassified: 0 (all three counted: 3 of 80 (0.037, about 1 in 26.7))

## Tripwires (FR-010) - what fired, or would have

- none

## Each task, split at its decision points

| task | start to tick | to its last decision | after it | decisions | segments (min) |
|---|---|---|---|---|---|
| T25 | 1 min | 0 min | 1 min | 0 | 1 |
| T37 | 1 min | 0 min | 1 min | 0 | 1 |
| T38 | 0 min | 0 min | 0 min | 0 | 0 |
| T39 | 0 min | 0 min | 0 min | 0 | 0 |
| T40 | 0 min | 0 min | 0 min | 0 | 0 |
| T41 | 0 min | 0 min | 0 min | 0 | 0 |
| T42 | 0 min | 0 min | 0 min | 0 | 0 |
| T32 | 1 min | 0 min | 1 min | 0 | 1 |
| T31 | 1 min | 0 min | 1 min | 0 | 1 |
| T61 | 0 min | 0 min | 0 min | 0 | 0 |
| T43 | 1 min | 0 min | 1 min | 0 | 1 |

## Each task's phases (plan D32)

| task | span (UTC) | ended by | session calls | session working (min) | session waiting (min) | idle (min) | subagents started in it |
|---|---|---|---|---|---|---|---|
| T25 | 14:02-14:04 | the tick or the last event | 0 | 2 | 0 | 0 | - |
| T37 | 16:45-16:46 | the tick or the last event | 0 | 1 | 0 | 0 | - |
| T38 | 16:53-16:53 | the tick or the last event | 1 | 0 | 0 | 0 | - |
| T39 | 17:03-17:04 | the tick or the last event | 0 | 1 | 0 | 0 | - |
| T40 | 19:51-19:52 | the tick or the last event | 0 | 1 | 0 | 0 | - |
| T41 | 20:01-20:02 | the tick or the last event | 0 | 0 | 0 | 0 | - |
| T42 | 21:07-21:08 | the tick or the last event | 1 | 1 | 0 | 0 | - |
| T32 | 21:54-21:54 | the tick or the last event | 2 | 2 | 0 | 0 | - |
| T31 | 22:15-22:16 | the tick or the last event | 0 | 2 | 0 | 0 | - |
| T61 | 23:06-23:06 | the tick or the last event | 0 | 0 | 0 | 0 | - |
| T43 | 14:46-14:47 | the tick or the last event | 8 | 2 | 0 | 0 | spec-amend x1 (2 min) |

## Each task's decision-log skeleton (plan D33) - fill the last column in the retro

| task | UTC | point | what decided it |
|---|---|---|---|
| T25 | 14:02 | started (`make task-start`) | |
| T25 | 14:04 | ticked | |
| T37 | 16:45 | started (`make task-start`) | |
| T37 | 16:45 | builder returned findings (28 min) | |
| T37 | 16:46 | ticked | |
| T38 | 16:53 | started (`make task-start`) | |
| T38 | 16:53 | ticked | |
| T39 | 17:03 | started (`make task-start`) | |
| T39 | 17:04 | ticked | |
| T40 | 19:51 | started (`make task-start`) | |
| T40 | 19:52 | ticked | |
| T41 | 20:01 | started (`make task-start`) | |
| T41 | 20:02 | ticked | |
| T42 | 21:07 | started (`make task-start`) | |
| T42 | 21:08 | ticked | |
| T32 | 21:54 | started (`make task-start`) | |
| T32 | 21:54 | ticked | |
| T31 | 22:15 | started (`make task-start`) | |
| T31 | 22:16 | ticked | |
| T61 | 23:06 | started (`make task-start`) | |
| T61 | 23:06 | ticked | |
| T43 | 14:46 | started (`make task-start`) | |
| T43 | 14:47 | ticked | |

## What each check cost, per changed line (13872 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| spec-fidelity | 64 | 1 h 04 min | 6356k | 272.6k | 0.005 | 0.5k |
| spec-fidelity-verify | 5 | 6 min | 2673k | 28.3k | 0.000 | 0.2k |
| process-format | 9 | 15 min | 677k | 86.5k | 0.001 | 0.0k |
| escalation-check | 1 | 1 min | 245k | 6.3k | 0.000 | 0.0k |
| process-drift | 1 | 0 min | 9k | 0.8k | 0.000 | 0.0k |

This report took 72.6 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
