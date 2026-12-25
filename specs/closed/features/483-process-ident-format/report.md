# Feature report - 483-process-ident-format

Written by `make feature-report F=483` from 10203 events (2026-12-08T03:36 to 2026-12-25T21:56 UTC), 262 commits, the run log and the spec.

<!-- report split into report/ (462 T555): what is where is below -->

Load this file when: you need feature 483's report - where its time went, its rounds, tripwires and costs - or you are about to open or grep a file under its `report/`. Its small sections are below; each large one names its parts, so open the one part you need (a task's rows stand in the part whose range holds it).

WHY: a report's tables ran to megabytes (451's report.md 1,496,878 bytes); a session that read or grepped it whole spent its context on it (the GM 2026-11-27, 462 T555). Each section past 16384 bytes, and the largest others while this index would pass 20000 bytes (477 T245), is cut at its table's rows into parts of at most 20000 bytes, each repeating its heading and its table's header. Do not `cat report/*` or grep the directory broadly: grep with `-l` or `-c` first, then read the one part it names.

## Where the time went

| category | time | share |
|---|---|---|
| idle (over an hour) | 155 h 53 min | - |
| thinking | 31 h 27 min | 89% |
| other tool | 2 h 25 min | 7% |
| review | 34 min | 2% |
| feature step | 22 min | 1% |
| waiting: the GM | 15 min | 1% |
| dispatching: spec review | 12 min | 1% |
| waiting: escalation-check | 2 min | 0% |
| docs | 1 min | 0% |
| dispatching: claims check | 1 min | 0% |
| writing the spec | 0 min | 0% |
| dispatching: other subagent | 0 min | 0% |
| edit | 0 min | 0% |

The session's own time above; its 4552 subagent tool call(s) (of 5024) are counted apart (0 by the subagent transcripts, 4541 by the hook's `by`, 11 by the agents' windows - an estimate; plan D30). The subagents' own work: 152 run(s), 19 h 16 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

In 2 part(s), 27466 bytes, cut at its rows (462 T555):

- `report/02-the-critical-path-and-what-was-spent-1.md` (19983 bytes, rows - to 477:T467)
- `report/02-the-critical-path-and-what-was-spent-2.md` (7781 bytes, rows 485:T13 to all)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| make builder-done | 1 h 13 min |
| make builder-brief | 22 min |
| make crate-checks | 14 min |
| make file-staged | 14 min |
| make lint-fix | 7 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| spec-fidelity | 68 | BLOCKED 10, CLEAR 53, NOT-REVIEWABLE 2 |
| builder | 61 | BLOCKED 1, CLEAR 19, PASS 1, findings 53 |
| spec-amend | 4 | FAITHFUL 2, findings 3 |
| escalation-check | 2 | findings 2 |
| round-arbiter | 1 | findings 1 |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| spec-fidelity | plan-483-process-ident-format-T06-46769ccb | 3 |
| spec-fidelity | plan-483-process-ident-format-T14-aee352d0 | 3 |
| spec-fidelity | plan-483-process-ident-format-T16-46769ccb | 2 |

## Process signals

- gates: already-verified 2
- spec rounds: none recorded
- plan reviews BLOCKED: 11 recorded in commits, 10 returned
- reversals (A -> B -> A): 0
- check dispatches 0 over 25497 changed lines: cascade ratio 0.00
- tasks ticked: 67 of 68
- regressions (471 T18, `make task-add REGRESSES=`): 1 of 67 (0.015, about 1 in 67.0) tagged of 67 tasks ticked; untagged `[bugfix]` lines naming a commit: 0; unclassified: 0 (all three counted: 1 of 67 (0.015, about 1 in 67.0))

## Tripwires (FR-010) - what fired, or would have

- none

## What each check cost, per changed line (25497 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| spec-fidelity | 66 | 2 h 16 min | 12437k | 493.7k | 0.003 | 0.5k |
| spec-fidelity-verify | 2 | 11 min | 1497k | 38.8k | 0.000 | 0.1k |
| escalation-check | 2 | 2 min | 467k | 10.5k | 0.000 | 0.0k |
| message-check | 2 | 0 min | 32k | 1.2k | 0.000 | 0.0k |

This report took 94.5 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
