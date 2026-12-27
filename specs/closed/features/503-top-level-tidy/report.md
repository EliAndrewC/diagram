# Feature report - 503-top-level-tidy

Written by `make feature-report F=503` from 5075 events (2026-12-22T14:58 to 2026-12-27T23:54 UTC), 160 commits, the run log and the spec.

<!-- report split into report/ (462 T555): what is where is below -->

Load this file when: you need feature 503's report - where its time went, its rounds, tripwires and costs - or you are about to open or grep a file under its `report/`. Its small sections are below; each large one names its parts, so open the one part you need (a task's rows stand in the part whose range holds it).

WHY: a report's tables ran to megabytes (451's report.md 1,496,878 bytes); a session that read or grepped it whole spent its context on it (the GM 2026-11-27, 462 T555). Each section past 16384 bytes, and the largest others while this index would pass 20000 bytes (477 T245), is cut at its table's rows into parts of at most 20000 bytes, each repeating its heading and its table's header. Do not `cat report/*` or grep the directory broadly: grep with `-l` or `-c` first, then read the one part it names.

## Where the time went

| category | time | share |
|---|---|---|
| idle (over an hour) | 92 h 51 min | - |
| thinking | 29 h 45 min | 59% |
| other tool | 16 h 34 min | 33% |
| review | 2 h 28 min | 5% |
| feature step | 55 min | 2% |
| tests | 14 min | 0% |
| dispatching: spec review | 7 min | 0% |
| waiting: subagent | 3 min | 0% |
| waiting: the GM | 2 min | 0% |
| waiting: spec-amend | 2 min | 0% |
| waiting: a background run | 2 min | 0% |
| waiting: general-purpose | 1 min | 0% |
| docs | 1 min | 0% |
| waiting: round-arbiter | 1 min | 0% |
| waiting: escalation-check | 0 min | 0% |
| dispatching: other subagent | 0 min | 0% |
| edit | 0 min | 0% |
| dispatching: claims check | 0 min | 0% |
| dispatching: round arbiter | 0 min | 0% |

The session's own time above; its 1082 subagent tool call(s) (of 2477) are counted apart (0 by the subagent transcripts, 1082 by the hook's `by`, 0 by the agents' windows - an estimate; plan D30). The subagents' own work: 70 run(s), 3 h 32 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

In 2 part(s), 25474 bytes, cut at its rows (462 T555):

- `report/02-the-critical-path-and-what-was-spent-1.md` (19973 bytes, rows - to T27)
- `report/02-the-critical-path-and-what-was-spent-2.md` (5835 bytes, rows T31 to all)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| make builder-done | 12 h 41 min |
| make builder-checks | 1 h 26 min |
| Bash | 41 min |
| make plan-section | 33 min |
| make lint-fix | 8 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| spec-fidelity | 57 | BLOCKED 19, CLEAR 36 |
| general-purpose | 7 | PASS 1, findings 9 |
| round-arbiter | 3 | CLEAR 2, findings 1 |
| escalation-check | 1 | findings 1 |
| impl-drift | 1 | findings 1 |
| spec-amend | 1 | findings 1 |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| spec-fidelity | plan-503-top-level-tidy-T53-fb28bb90 | 3 |
| spec-fidelity | plan-503-top-level-tidy-T64-46769ccb | 3 |
| spec-fidelity | plan-503-top-level-tidy-T105-a73ab23d | 2 |
| spec-fidelity | plan-503-top-level-tidy-T61-aee352d0 | 2 |
| spec-fidelity | plan-503-top-level-tidy-T66-4ab9c28f | 2 |
| spec-fidelity | plan-503-top-level-tidy-T69-e5c77860 | 2 |
| spec-fidelity | plan-503-top-level-tidy-T74-a4adae92 | 2 |
| spec-fidelity | plan-503-top-level-tidy-T80-aa471ecd | 2 |

## Process signals

- gates: none recorded
- spec rounds: none recorded
- plan reviews BLOCKED: 23 recorded in commits, 19 returned
- reversals (A -> B -> A): 0
- check dispatches 1 over 63336 changed lines: cascade ratio 0.00
- tasks ticked: 95 of 96
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 95 (0.000) tagged of 95 tasks ticked; untagged `[bugfix]` lines naming a commit: 0; unclassified: 0 (all three counted: 0 of 95 (0.000))

## Tripwires (FR-010) - what fired, or would have

- none

## What each check cost, per changed line (63336 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| spec-fidelity | 55 | 2 h 07 min | 25995k | 477.0k | 0.001 | 0.4k |
| escalation-check | 1 | 2 min | 338k | 6.8k | 0.000 | 0.0k |
| impl-drift | 1 | 0 min | 21k | 0.6k | 0.000 | 0.0k |

This report took 12.9 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
