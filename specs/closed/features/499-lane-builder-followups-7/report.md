# Feature report - 499-lane-builder-followups-7

Written by `make feature-report F=499` from 19067 events (2026-12-20T12:45 to 2026-12-25T15:37 UTC), 105 commits, the run log and the spec.

<!-- report split into report/ (462 T555): what is where is below -->

Load this file when: you need feature 499's report - where its time went, its rounds, tripwires and costs - or you are about to open or grep a file under its `report/`. Its small sections are below; each large one names its parts, so open the one part you need (a task's rows stand in the part whose range holds it).

WHY: a report's tables ran to megabytes (451's report.md 1,496,878 bytes); a session that read or grepped it whole spent its context on it (the GM 2026-11-27, 462 T555). Each section past 16384 bytes, and the largest others while this index would pass 20000 bytes (477 T245), is cut at its table's rows into parts of at most 20000 bytes, each repeating its heading and its table's header. Do not `cat report/*` or grep the directory broadly: grep with `-l` or `-c` first, then read the one part it names.

## Where the time went

| category | time | share |
|---|---|---|
| idle (over an hour) | 70 h 58 min | - |
| other tool | 43 h 57 min | 43% |
| thinking | 42 h 28 min | 41% |
| tests | 6 h 29 min | 6% |
| waiting: a background run | 2 h 52 min | 3% |
| waiting: the GM | 2 h 40 min | 3% |
| review | 1 h 52 min | 2% |
| feature step | 1 h 05 min | 1% |
| edit | 36 min | 1% |
| waiting: subagent | 10 min | 0% |
| waiting: measure-reader | 9 min | 0% |
| waiting: round-arbiter | 8 min | 0% |
| waiting: message-check | 7 min | 0% |
| waiting: spec-amend | 6 min | 0% |
| writing the spec | 3 min | 0% |
| dispatching: spec review | 2 min | 0% |
| waiting: spec-fidelity | 1 min | 0% |
| waiting: spec-fidelity-verify | 1 min | 0% |
| waiting: escalation-check | 1 min | 0% |
| docs | 0 min | 0% |
| dispatching: other subagent | 0 min | 0% |
| waiting: close-out-runner | 0 min | 0% |
| dispatching: round arbiter | 0 min | 0% |

The session's own time above; its 835 subagent tool call(s) (of 9107) are counted apart (0 by the subagent transcripts, 835 by the hook's `by`, 0 by the agents' windows - an estimate; plan D30). The subagents' own work: 160 run(s), 4 h 18 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

In 2 part(s), 25579 bytes, cut at its rows (462 T555):

- `report/02-the-critical-path-and-what-was-spent-1.md` (19909 bytes, rows - to T93)
- `report/02-the-critical-path-and-what-was-spent-2.md` (6004 bytes, rows T83 to all)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| make builder-checks | 16 h 20 min |
| Bash | 8 h 29 min |
| make builder-done | 6 h 18 min |
| make crate-checks | 1 h 50 min |
| make wait-reply | 1 h 47 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| spec-fidelity | 98 | BLOCKED 15, CLEAR 71, FAITHFUL 1, findings 2 |
| message-check | 12 | FAIL 5, PASS 7 |
| measure-reader | 5 | findings 4 |
| round-arbiter | 5 | CLEAR 3, findings 1 |
| spec-amend | 5 | FAITHFUL 6, findings 8 |
| escalation-check | 4 | findings 4 |
| spec-cycle | 2 | BLOCKED 1, CLEAR 1, FAITHFUL 2, findings 1 |
| builder | 1 | findings 1 |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| message-check | builder-confine-hooks | 4 |
| message-check | escalation-hooks | 3 |
| spec-fidelity | plan-499-lane-builder-followups-7-T57-46769ccb | 3 |
| message-check | builder-pool-hooks | 2 |

## Process signals

- gates: red 1
- spec rounds: none recorded
- plan reviews BLOCKED: 57 recorded in commits, 15 returned
- reversals (A -> B -> A): 0
- check dispatches 0 over 37572 changed lines: cascade ratio 0.00
- tasks ticked: 84 of 85
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 84 (0.000) tagged of 84 tasks ticked; untagged `[bugfix]` lines naming a commit: 0; unclassified: 0 (all three counted: 0 of 84 (0.000))

## Tripwires (FR-010) - what fired, or would have

- none

## What each check cost, per changed line (37572 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| spec-fidelity | 89 | 1 h 56 min | 8201k | 461.7k | 0.002 | 0.2k |
| spec-fidelity-verify | 5 | 10 min | 7948k | 34.5k | 0.000 | 0.2k |
| escalation-check | 4 | 2 min | 324k | 9.0k | 0.000 | 0.0k |
| message-check | 12 | 1 min | 225k | 10.4k | 0.000 | 0.0k |
| process-format | 3 | 3 min | 112k | 20.0k | 0.000 | 0.0k |

This report took 118.1 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
