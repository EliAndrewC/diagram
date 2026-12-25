# Feature report - 490-task-procedures-by-kind-2

Written by `make feature-report F=490` from 9954 events (2026-12-16T16:30 to 2026-12-25T09:58 UTC), 155 commits, the run log and the spec.

<!-- report split into report/ (462 T555): what is where is below -->

Load this file when: you need feature 490's report - where its time went, its rounds, tripwires and costs - or you are about to open or grep a file under its `report/`. Its small sections are below; each large one names its parts, so open the one part you need (a task's rows stand in the part whose range holds it).

WHY: a report's tables ran to megabytes (451's report.md 1,496,878 bytes); a session that read or grepped it whole spent its context on it (the GM 2026-11-27, 462 T555). Each section past 16384 bytes, and the largest others while this index would pass 20000 bytes (477 T245), is cut at its table's rows into parts of at most 20000 bytes, each repeating its heading and its table's header. Do not `cat report/*` or grep the directory broadly: grep with `-l` or `-c` first, then read the one part it names.

## Where the time went

| category | time | share |
|---|---|---|
| idle (over an hour) | 154 h 17 min | - |
| other tool | 40 h 17 min | 48% |
| thinking | 31 h 48 min | 38% |
| tests | 8 h 41 min | 10% |
| review | 1 h 42 min | 2% |
| feature step | 32 min | 1% |
| waiting: a background run | 17 min | 0% |
| waiting: the GM | 13 min | 0% |
| docs | 10 min | 0% |
| edit | 9 min | 0% |
| waiting: round-arbiter | 4 min | 0% |
| waiting: spec-amend | 2 min | 0% |
| waiting: spec-fidelity | 1 min | 0% |
| dispatching: spec review | 1 min | 0% |
| dispatching: other subagent | 1 min | 0% |
| waiting: spec-fidelity-verify | 0 min | 0% |
| waiting: message-check | 0 min | 0% |
| waiting: spec-cycle | 0 min | 0% |
| dispatching: round arbiter | 0 min | 0% |

The session's own time above; its 824 subagent tool call(s) (of 4721) are counted apart (0 by the subagent transcripts, 824 by the hook's `by`, 0 by the agents' windows - an estimate; plan D30). The subagents' own work: 116 run(s), 4 h 35 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

In 2 part(s), 20926 bytes, cut at its rows (462 T555):

- `report/02-the-critical-path-and-what-was-spent-1.md` (19956 bytes, rows - to T22)
- `report/02-the-critical-path-and-what-was-spent-2.md` (1304 bytes, rows T30 to all)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| Bash | 15 h 26 min |
| make builder-checks | 14 h 37 min |
| make builder-done | 3 h 44 min |
| make process-refs | 1 h 19 min |
| make tiers | 1 h 03 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| spec-fidelity | 70 | BLOCKED 5, CHANGES REQUIRED 1, CLEAR 53, FAITHFUL 1, findings 1 |
| round-arbiter | 11 | CLEAR 2, findings 8 |
| spec-amend | 10 | CHANGES REQUIRED 2, FAITHFUL 4, findings 10 |
| message-check | 8 | FAIL 3, PASS 5 |
| spec-cycle | 8 | FAITHFUL 5, findings 3 |
| builder | 4 | findings 4 |
| process-drift | 1 | findings 1 |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| message-check | feature-approval-hooks | 4 |
| message-check | escalation-hooks | 2 |
| round-arbiter | arbiter-round-spec-fidelity-plan-477-lane-builder-followups-t646-3 | 2 |
| spec-fidelity | plan-490-task-procedures-by-kind-2-T79-a00c02e1 | 2 |
| spec-fidelity | plan-490-task-procedures-by-kind-2-T96-aa471ecd | 2 |

## Process signals

- gates: green 1, red 2
- spec rounds: none recorded
- plan reviews BLOCKED: 49 recorded in commits, 5 returned
- reversals (A -> B -> A): 0
- check dispatches 0 over 11758 changed lines: cascade ratio 0.00
- tasks ticked: 69 of 70
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 69 (0.000) tagged of 69 tasks ticked; untagged `[bugfix]` lines naming a commit: 2; unclassified: 1 (all three counted: 3 of 69 (0.043, about 1 in 23.0))

## Tripwires (FR-010) - what fired, or would have

- 21:48 red-gate

## Each task, split at its decision points

| task | start to tick | to its last decision | after it | decisions | segments (min) |
|---|---|---|---|---|---|
| T84 | 1 min | 0 min | 1 min | 0 | 1 |
| T88 | 0 min | 0 min | 0 min | 0 | 0 |
| T91 | 1 h 15 min | 0 min | 1 h 15 min | 0 | 75 |

## Each task's phases (plan D32)

| task | span (UTC) | ended by | session calls | session working (min) | session waiting (min) | idle (min) | subagents started in it |
|---|---|---|---|---|---|---|---|
| T84 | 02:06-02:07 | the tick or the last event | 0 | 0 | 0 | 1 | - |
| T88 | 03:24-03:24 | the tick or the last event | 0 | 0 | 0 | 0 | - |
| T91 | 04:36-05:51 | the tick or the last event | 19 | 148 | 0 | 130 | - |

## Each task's decision-log skeleton (plan D33) - fill the last column in the retro

| task | UTC | point | what decided it |
|---|---|---|---|
| T84 | 02:06 | started (`make task-start`) | |
| T84 | 02:07 | ticked | |
| T88 | 03:24 | started (`make task-start`) | |
| T88 | 03:24 | ticked | |
| T91 | 04:36 | started (`make task-start`) | |
| T91 | 05:51 | ticked | |

## What each check cost, per changed line (11758 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| spec-fidelity | 61 | 1 h 10 min | 7087k | 274.4k | 0.005 | 0.6k |
| spec-fidelity-verify | 7 | 13 min | 1481k | 55.4k | 0.001 | 0.1k |
| message-check | 8 | 1 min | 145k | 9.0k | 0.001 | 0.0k |
| process-drift | 1 | 1 min | 71k | 7.6k | 0.000 | 0.0k |

This report took 62.3 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
