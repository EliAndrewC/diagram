# Feature report - 462-efficiency-backlog

Written by `make feature-report F=462` from 15002 events (2026-11-27T19:18 to 2026-12-02T19:43 UTC), 158 commits, the run log and the spec.

<!-- report split into report/ (462 T555): what is where is below -->

Load this file when: you need feature 462's report - where its time went, its rounds, tripwires and costs - or you are about to open or grep a file under its `report/`. Its small sections are below; each large one names its parts, so open the one part you need (a task's rows stand in the part whose range holds it).

WHY: a report's tables ran to megabytes (451's report.md 1,496,878 bytes); a session that read or grepped it whole spent its context on it (the GM 2026-11-27, 462 T555). Each section past 16384 bytes, and the largest others while this index would pass 20000 bytes (477 T245), is cut at its table's rows into parts of at most 20000 bytes, each repeating its heading and its table's header. Do not `cat report/*` or grep the directory broadly: grep with `-l` or `-c` first, then read the one part it names.

## Where the time went

| category | time | share |
|---|---|---|
| idle (over an hour) | 77 h 06 min | - |
| thinking | 30 h 43 min | 71% |
| waiting: a background run | 8 h 01 min | 19% |
| other tool | 1 h 30 min | 3% |
| waiting: the GM | 1 h 00 min | 2% |
| waiting: general-purpose | 35 min | 1% |
| spec-kit step | 23 min | 1% |
| land | 20 min | 1% |
| waiting: spec-fidelity | 19 min | 1% |
| tests | 10 min | 0% |
| review | 8 min | 0% |
| waiting: subagent | 3 min | 0% |
| waiting: spec-fidelity-verify | 3 min | 0% |
| edit | 1 min | 0% |
| waiting: escalation-check | 1 min | 0% |
| dispatching: other subagent | 1 min | 0% |
| waiting: round-arbiter | 1 min | 0% |
| dispatching: claims check | 1 min | 0% |
| dispatching: spec review | 0 min | 0% |
| waiting: message-check | 0 min | 0% |
| gate | 0 min | 0% |
| dispatching: round arbiter | 0 min | 0% |

The session's own time above; its 5905 subagent tool call(s) (of 6841) are counted apart (0 by the subagent transcripts, 5905 by the hook's `by`, 0 by the agents' windows - an estimate; plan D30). The subagents' own work: 328 run(s), 31 h 32 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

In 2 part(s), 32063 bytes, cut at its rows (462 T555):

- `report/02-the-critical-path-and-what-was-spent-1.md` (19999 bytes, rows - to T49)
- `report/02-the-critical-path-and-what-was-spent-2.md` (12352 bytes, rows T146 to all)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| make builder-brief | 32 min |
| Bash | 22 min |
| make carry | 11 min |
| make builder-done | 10 min |
| make builder-checks | 6 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| general-purpose | 103 | BLOCKED 1, CLEAR 5, clean 1, findings 120 |
| spec-fidelity | 47 | BLOCKED 5, CHANGES REQUIRED 1, CLEAR 36, NOT-REVIEWABLE 2 |
| escalation-check | 6 | findings 7 |
| round-arbiter | 2 | findings 2 |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| spec-fidelity | plan-462-efficiency-backlog-T573-31902698 | 3 |
| spec-fidelity | plan-462-efficiency-backlog-T278-31902698 | 2 |
| spec-fidelity | plan-462-efficiency-backlog-T371-33952447 | 2 |
| spec-fidelity | plan-462-efficiency-backlog-T550-31902698 | 2 |
| spec-fidelity | plan-462-efficiency-backlog-T579-15ca83cd | 2 |

## Process signals

- gates: green 8, red 10
- spec rounds: none recorded
- plan reviews BLOCKED: 26 recorded in commits, 5 returned
- reversals (A -> B -> A): 1 - py_text.rs 01:01
- check dispatches 0 over 29282 changed lines: cascade ratio 0.00
- tasks ticked: 211 of 212
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 211 (0.000) tagged of 211 tasks ticked; untagged `[bugfix]` lines naming a commit: 3; unclassified: 0 (all three counted: 3 of 211 (0.014, about 1 in 70.3))

## Tripwires (FR-010) - what fired, or would have

- 12:05 red-gate
- 00:28 red-gate
- 01:01 reversal:/diagram/.clones/diagram-backlog-b1/rust/guard/shared/src/py_text.rs
- 01:32 red-gate
- 01:41 red-gate
- 03:06 red-gate
- 11:16 red-gate
- 13:57 red-gate
- 14:23 red-gate
- 17:01 red-gate

## What each check cost, per changed line (29282 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| spec-fidelity | 46 | 1 h 38 min | 6157k | 303.9k | 0.002 | 0.2k |
| spec-fidelity-verify | 2 | 5 min | 410k | 16.5k | 0.000 | 0.0k |
| escalation-check | 7 | 3 min | 313k | 14.3k | 0.000 | 0.0k |
| message-check | 7 | 1 min | 138k | 10.3k | 0.000 | 0.0k |

This report took 67.0 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
