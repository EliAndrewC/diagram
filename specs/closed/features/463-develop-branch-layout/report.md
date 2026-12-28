# Feature report - 463-develop-branch-layout

Written by `make feature-report F=463` from 15440 events (2026-11-28T15:55 to 2026-12-06T14:44 UTC), 322 commits, the run log and the spec.

<!-- report split into report/ (462 T555): what is where is below -->

Load this file when: you need feature 463's report - where its time went, its rounds, tripwires and costs - or you are about to open or grep a file under its `report/`. Its small sections are below; each large one names its parts, so open the one part you need (a task's rows stand in the part whose range holds it).

WHY: a report's tables ran to megabytes (451's report.md 1,496,878 bytes); a session that read or grepped it whole spent its context on it (the GM 2026-11-27, 462 T555). Each section past 16384 bytes, and the largest others while this index would pass 20000 bytes (477 T245), is cut at its table's rows into parts of at most 20000 bytes, each repeating its heading and its table's header. Do not `cat report/*` or grep the directory broadly: grep with `-l` or `-c` first, then read the one part it names.

## Where the time went

| category | time | share |
|---|---|---|
| idle (over an hour) | 157 h 46 min | - |
| thinking | 31 h 04 min | 94% |
| other tool | 1 h 13 min | 4% |
| spec-kit step | 19 min | 1% |
| waiting: a background run | 14 min | 1% |
| waiting: spec-amend | 5 min | 0% |
| waiting: the GM | 3 min | 0% |
| dispatching: other subagent | 2 min | 0% |
| land | 2 min | 0% |
| waiting: spec-fidelity-verify | 2 min | 0% |
| waiting: general-purpose | 2 min | 0% |
| review | 1 min | 0% |
| waiting: spec-fidelity | 1 min | 0% |
| dispatching: record check | 0 min | 0% |
| waiting: message-check | 0 min | 0% |
| dispatching: round arbiter | 0 min | 0% |
| tests | 0 min | 0% |

The session's own time above; its 7018 subagent tool call(s) (of 7562) are counted apart (0 by the subagent transcripts, 7018 by the hook's `by`, 0 by the agents' windows - an estimate; plan D30). The subagents' own work: 207 run(s), 27 h 09 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

In 3 part(s), 51285 bytes, cut at its rows (462 T555):

- `report/02-the-critical-path-and-what-was-spent-1.md` (19942 bytes, rows - to T134)
- `report/02-the-critical-path-and-what-was-spent-2.md` (19945 bytes, rows T135 to T052)
- `report/02-the-critical-path-and-what-was-spent-3.md` (12266 bytes, rows T065 to all)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| make builder-brief | 39 min |
| make file-staged | 7 min |
| make owe | 5 min |
| make repair-moot | 4 min |
| make builder-tree-release | 4 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| general-purpose | 132 | findings 131 |
| builder | 53 | findings 53 |
| spec-fidelity | 4 | findings 1 |
| round-arbiter | 3 | FAIL 1, findings 2 |
| spec-cycle | 3 | FAITHFUL 1, findings 2 |
| record-format | 2 | - |
| spec-amend | 2 | FAITHFUL 1, findings 3 |
| tier-cycle | 2 | findings 2 |
| escalation-check | 1 | findings 1 |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| - | - | - |

## Process signals

- gates: already-verified 2, green 3, red 1
- spec rounds: none recorded
- plan reviews BLOCKED: 0 recorded in commits, 0 returned
- reversals (A -> B -> A): 1 - builder_stop_hooks.rs 16:45
- check dispatches 2 over 28224 changed lines: cascade ratio 0.00
- tasks ticked: 194 of 195
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 194 (0.000) tagged of 194 tasks ticked; untagged `[bugfix]` lines naming a commit: 2; unclassified: 2 (all three counted: 4 of 194 (0.021, about 1 in 48.5))

## Tripwires (FR-010) - what fired, or would have

- 16:45 reversal:/diagram/.clones/diagram-backlog-t271/rust/guard/src/guards/builder_stop_hooks.rs

## What each check cost, per changed line (28224 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| spec-fidelity-verify | 1 | 4 min | 1336k | 10.2k | 0.000 | 0.0k |
| spec-fidelity | 2 | 6 min | 767k | 15.5k | 0.000 | 0.0k |
| escalation-check | 1 | 1 min | 180k | 4.9k | 0.000 | 0.0k |
| message-check | 8 | 1 min | 127k | 7.8k | 0.000 | 0.0k |

This report took 33.4 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
