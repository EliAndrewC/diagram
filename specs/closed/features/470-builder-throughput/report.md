# Feature report - 470-builder-throughput

Written by `make feature-report F=470` from 16750 events (2026-12-01T14:30 to 2026-12-06T14:40 UTC), 246 commits, the run log and the spec.

<!-- report split into report/ (462 T555): what is where is below -->

Load this file when: you need feature 470's report - where its time went, its rounds, tripwires and costs - or you are about to open or grep a file under its `report/`. Its small sections are below; each large one names its parts, so open the one part you need (a task's rows stand in the part whose range holds it).

WHY: a report's tables ran to megabytes (451's report.md 1,496,878 bytes); a session that read or grepped it whole spent its context on it (the GM 2026-11-27, 462 T555). Each section past 16384 bytes, and the largest others while this index would pass 20000 bytes (477 T245), is cut at its table's rows into parts of at most 20000 bytes, each repeating its heading and its table's header. Do not `cat report/*` or grep the directory broadly: grep with `-l` or `-c` first, then read the one part it names.

## Where the time went

| category | time | share |
|---|---|---|
| idle (over an hour) | 68 h 27 min | - |
| thinking | 50 h 01 min | 97% |
| other tool | 1 h 10 min | 2% |
| spec-kit step | 35 min | 1% |
| dispatching: other subagent | 2 min | 0% |
| review | 0 min | 0% |

The session's own time above; its 7898 subagent tool call(s) (of 8319) are counted apart (0 by the subagent transcripts, 7898 by the hook's `by`, 0 by the agents' windows - an estimate; plan D30). The subagents' own work: 165 run(s), 39 h 14 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

In 3 part(s), 47495 bytes, cut at its rows (462 T555):

- `report/02-the-critical-path-and-what-was-spent-1.md` (19912 bytes, rows - to all)
- `report/02-the-critical-path-and-what-was-spent-2.md` (19936 bytes, rows - to T106)
- `report/02-the-critical-path-and-what-was-spent-3.md` (8080 bytes, rows T108 to all)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| make builder-brief | 40 min |
| make builder-done | 17 min |
| make task-withdraw | 6 min |
| make builder-next | 3 min |
| make owe | 3 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| general-purpose | 93 | FAITHFUL 1, findings 105 |
| builder | 65 | CLEAR 1, findings 66 |
| message-check | 1 | FAIL 2, PASS 20 |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| - | - | - |

## Process signals

- gates: green 2, red 3
- spec rounds: none recorded
- plan reviews BLOCKED: 0 recorded in commits, 0 returned
- reversals (A -> B -> A): 1 - escalation_hooks.rs 12:32
- check dispatches 0 over 40587 changed lines: cascade ratio 0.00
- tasks ticked: 166 of 167
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 166 (0.000) tagged of 166 tasks ticked; untagged `[bugfix]` lines naming a commit: 11; unclassified: 1 (all three counted: 12 of 166 (0.072, about 1 in 13.8))

## Tripwires (FR-010) - what fired, or would have

- 12:32 reversal:/diagram/.worktrees/b4/rust/guard/src/guards/escalation_hooks.rs
- 16:45 red-gate
- 19:37 red-gate

## What each check cost, per changed line (40587 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| message-check | 23 | 3 min | 390k | 19.4k | 0.001 | 0.0k |

This report took 34.6 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
