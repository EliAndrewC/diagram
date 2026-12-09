# Feature report - 484-docs-dev-cleanup

Written by `make feature-report F=484` from 14809 events (2026-12-08T03:55 to 2026-12-09T04:35 UTC), 102 commits, the run log and the spec.

<!-- report split into report/ (462 T555): what is where is below -->

Load this file when: you need feature 484's report - where its time went, its rounds, tripwires and costs - or you are about to open or grep a file under its `report/`. Its small sections are below; each large one names its parts, so open the one part you need (a task's rows stand in the part whose range holds it).

WHY: a report's tables ran to megabytes (451's report.md 1,496,878 bytes); a session that read or grepped it whole spent its context on it (the GM 2026-11-27, 462 T555). Each section past 16384 bytes, and the largest others while this index would pass 20000 bytes (477 T245), is cut at its table's rows into parts of at most 20000 bytes, each repeating its heading and its table's header. Do not `cat report/*` or grep the directory broadly: grep with `-l` or `-c` first, then read the one part it names.

## Where the time went

| category | time | share |
|---|---|---|
| thinking | 10 h 26 min | 32% |
| other tool | 9 h 00 min | 28% |
| waiting: a background run | 6 h 36 min | 20% |
| waiting: builder | 2 h 53 min | 9% |
| idle (over an hour) | 1 h 13 min | - |
| tests | 59 min | 3% |
| waiting: subagent | 48 min | 2% |
| waiting: the GM | 25 min | 1% |
| waiting: round-arbiter | 25 min | 1% |
| waiting: spec-amend | 19 min | 1% |
| review | 13 min | 1% |
| spec-kit step | 12 min | 1% |
| waiting: spec-fidelity | 6 min | 0% |
| waiting: measure-reader | 3 min | 0% |
| edit | 1 min | 0% |
| dispatching: other subagent | 1 min | 0% |
| waiting: escalation-check | 1 min | 0% |
| dispatching: spec review | 1 min | 0% |
| waiting: impl-drift | 1 min | 0% |
| docs | 0 min | 0% |
| waiting: process-drift | 0 min | 0% |
| dispatching: claims check | 0 min | 0% |
| dispatching: round arbiter | 0 min | 0% |
| waiting: spec-cycle | 0 min | 0% |
| land | 0 min | 0% |
| waiting: spec-fidelity-verify | 0 min | 0% |

The session's own time above; its 4514 subagent tool call(s) (of 6810) are counted apart (0 by the subagent transcripts, 4514 by the hook's `by`, 0 by the agents' windows - an estimate; plan D30). The subagents' own work: 203 run(s), 19 h 24 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

In 2 part(s), 23146 bytes, cut at its rows (462 T555):

- `report/02-the-critical-path-and-what-was-spent-1.md` (19909 bytes, rows - to T33)
- `report/02-the-critical-path-and-what-was-spent-2.md` (3572 bytes, rows T34 to all)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| make tier-review | 1 h 19 min |
| make crate-checks | 1 h 12 min |
| make lint-fix | 1 h 09 min |
| make builder-brief | 59 min |
| Bash | 45 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| builder | 75 | findings 71 |
| spec-fidelity | 59 | CHANGES REQUIRED 2, CLEAR 3, FAITHFUL 1, clean 6, findings 29 |
| message-check | 21 | FAIL 2, PASS 11 |
| spec-amend | 18 | CHANGES REQUIRED 1, FAITHFUL 4, findings 12 |
| round-arbiter | 14 | findings 14 |
| impl-drift | 11 | findings 8 |
| spec-cycle | 5 | CHANGES REQUIRED 1, FAITHFUL 5, findings 3 |
| escalation-check | 4 | findings 3 |
| measure-reader | 1 | findings 1 |
| process-drift | 1 | findings 1 |
| tier-cycle | 1 | findings 1 |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| impl-drift | claims-owed | 4 |
| message-check | spec-commit-hooks | 4 |
| message-check | coordinator-hooks | 3 |
| message-check | ledger-hooks | 3 |
| impl-drift | claims-docs-guidance-maps-buildings-md-scale-buildings-at-true-size | 2 |
| message-check | clone-sync-hooks | 2 |
| message-check | download-copy-hooks | 2 |
| message-check | pool-idle-hooks | 2 |
| message-check | research-switch-hooks | 2 |

## Process signals

- gates: already-verified 1, green 4, red 2
- spec rounds: none recorded
- plan reviews BLOCKED: 0 recorded in commits, 0 returned
- reversals (A -> B -> A): 0
- check dispatches 11 over 118877 changed lines: cascade ratio 0.00
- tasks ticked: 63 of 63
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 63 (0.000) tagged of 63 tasks ticked; untagged `[bugfix]` lines naming a commit: 0; unclassified: 0 (all three counted: 0 of 63 (0.000))

## Tripwires (FR-010) - what fired, or would have

- none

## What each check cost, per changed line (118877 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| spec-fidelity | 54 | 3 h 12 min | 58104k | 560.0k | 0.000 | 0.5k |
| impl-drift | 8 | 4 min | 1112k | 16.1k | 0.000 | 0.0k |
| spec-fidelity-verify | 5 | 7 min | 675k | 26.3k | 0.000 | 0.0k |
| message-check | 21 | 3 min | 362k | 19.1k | 0.000 | 0.0k |
| escalation-check | 4 | 1 min | 191k | 6.1k | 0.000 | 0.0k |

This report took 119.5 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
