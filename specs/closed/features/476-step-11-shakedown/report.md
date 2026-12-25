# Feature report - 476-step-11-shakedown

Written by `make feature-report F=476` from 7575 events (2026-12-06T14:26 to 2026-12-20T08:25 UTC), 141 commits, the run log and the spec.

<!-- report split into report/ (462 T555): what is where is below -->

Load this file when: you need feature 476's report - where its time went, its rounds, tripwires and costs - or you are about to open or grep a file under its `report/`. Its small sections are below; each large one names its parts, so open the one part you need (a task's rows stand in the part whose range holds it).

WHY: a report's tables ran to megabytes (451's report.md 1,496,878 bytes); a session that read or grepped it whole spent its context on it (the GM 2026-11-27, 462 T555). Each section past 16384 bytes, and the largest others while this index would pass 20000 bytes (477 T245), is cut at its table's rows into parts of at most 20000 bytes, each repeating its heading and its table's header. Do not `cat report/*` or grep the directory broadly: grep with `-l` or `-c` first, then read the one part it names.

## Where the time went

| category | time | share |
|---|---|---|
| thinking | 8 h 40 min | 96% |
| other tool | 20 min | 4% |
| dispatching: other subagent | 1 min | 0% |
| review | 0 min | 0% |

The session's own time above; its 3621 subagent tool call(s) (of 3734) are counted apart (0 by the subagent transcripts, 3589 by the hook's `by`, 32 by the agents' windows - an estimate; plan D30). The subagents' own work: 80 run(s), 16 h 51 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

In 2 part(s), 23498 bytes, cut at its rows (462 T555):

- `report/02-the-critical-path-and-what-was-spent-1.md` (19963 bytes, rows - to T64)
- `report/02-the-critical-path-and-what-was-spent-2.md` (3869 bytes, rows T92 to all)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| make builder-done | 17 min |
| make queue-add | 2 min |
| make owe | 1 min |
| make owed-done | 0 min |
| make file-staged | 0 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| builder | 78 | findings 78 |
| message-check | 2 | PASS 7 |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| - | - | - |

## Process signals

- gates: green 1
- spec rounds: none recorded
- plan reviews BLOCKED: 0 recorded in commits, 0 returned
- reversals (A -> B -> A): 2 - layout.rs 19:31; layout.rs 19:32
- check dispatches 0 over 17008 changed lines: cascade ratio 0.00
- tasks ticked: 104 of 105
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 104 (0.000) tagged of 104 tasks ticked; untagged `[bugfix]` lines naming a commit: 0; unclassified: 0 (all three counted: 0 of 104 (0.000))

## Tripwires (FR-010) - what fired, or would have

- 19:31 reversal:/diagram/.worktrees/b1/rust/guard/shared/src/layout.rs
- 19:32 reversal:/diagram/.worktrees/b1/rust/guard/shared/src/layout.rs

## What each check cost, per changed line (17008 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| message-check | 7 | 1 min | 150k | 7.8k | 0.000 | 0.0k |

This report took 111.9 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
