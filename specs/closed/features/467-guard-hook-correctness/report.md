# Feature report - 467-guard-hook-correctness

Written by `make feature-report F=467` from 6375 events (2026-12-01T14:00 to 2026-12-02T20:33 UTC), 78 commits, the run log and the spec.

<!-- report split into report/ (462 T555): what is where is below -->

Load this file when: you need feature 467's report - where its time went, its rounds, tripwires and costs - or you are about to open or grep a file under its `report/`. Its small sections are below; each large one names its parts, so open the one part you need (a task's rows stand in the part whose range holds it).

WHY: a report's tables ran to megabytes (451's report.md 1,496,878 bytes); a session that read or grepped it whole spent its context on it (the GM 2026-11-27, 462 T555). Each section past 16384 bytes, and the largest others while this index would pass 20000 bytes (477 T245), is cut at its table's rows into parts of at most 20000 bytes, each repeating its heading and its table's header. Do not `cat report/*` or grep the directory broadly: grep with `-l` or `-c` first, then read the one part it names.

## Where the time went

| category | time | share |
|---|---|---|
| idle (over an hour) | 17 h 01 min | - |
| thinking | 13 h 15 min | 98% |
| other tool | 9 min | 1% |
| spec-kit step | 8 min | 1% |
| dispatching: other subagent | 0 min | 0% |

The session's own time above; its 3077 subagent tool call(s) (of 3183) are counted apart (0 by the subagent transcripts, 3077 by the hook's `by`, 0 by the agents' windows - an estimate; plan D30). The subagents' own work: 54 run(s), 16 h 18 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

In 1 part(s), 18227 bytes, cut at its rows (462 T555):

- `report/02-the-critical-path-and-what-was-spent-1.md` (18227 bytes, rows - to all)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| make builder-brief | 6 min |
| make builder-tree-release | 2 min |
| make file-staged | 1 min |
| make owe | 0 min |
| make repair-moot | 0 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| general-purpose | 55 | findings 58 |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| - | - | - |

## Process signals

- gates: red 2
- spec rounds: none recorded
- plan reviews BLOCKED: 0 recorded in commits, 0 returned
- reversals (A -> B -> A): 1 - tree.rs 19:11
- check dispatches 0 over 9660 changed lines: cascade ratio 0.00
- tasks ticked: 57 of 58
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 57 (0.000) tagged of 57 tasks ticked; untagged `[bugfix]` lines naming a commit: 0; unclassified: 1 (all three counted: 1 of 57 (0.018, about 1 in 57.0))

## Tripwires (FR-010) - what fired, or would have

- 19:11 reversal:/diagram/.clones/diagram-backlog-b1/rust/guard/shared/src/tree.rs
- 15:27 red-gate

## What each check cost, per changed line (9660 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| message-check | 2 | 0 min | 33k | 2.9k | 0.000 | 0.0k |

This report took 31.3 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
