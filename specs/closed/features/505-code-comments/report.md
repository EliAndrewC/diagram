# Feature report - 505-code-comments

Written by `make feature-report F=505` from 4168 events (2026-12-22T16:41 to 2026-12-25T21:56 UTC), 116 commits, the run log and the spec.

<!-- report split into report/ (462 T555): what is where is below -->

Load this file when: you need feature 505's report - where its time went, its rounds, tripwires and costs - or you are about to open or grep a file under its `report/`. Its small sections are below; each large one names its parts, so open the one part you need (a task's rows stand in the part whose range holds it).

WHY: a report's tables ran to megabytes (451's report.md 1,496,878 bytes); a session that read or grepped it whole spent its context on it (the GM 2026-11-27, 462 T555). Each section past 16384 bytes, and the largest others while this index would pass 20000 bytes (477 T245), is cut at its table's rows into parts of at most 20000 bytes, each repeating its heading and its table's header. Do not `cat report/*` or grep the directory broadly: grep with `-l` or `-c` first, then read the one part it names.

## Where the time went

| category | time | share |
|---|---|---|
| other tool | 31 h 12 min | 47% |
| thinking | 30 h 09 min | 45% |
| idle (over an hour) | 8 h 34 min | - |
| waiting: general-purpose | 2 h 48 min | 4% |
| review | 1 h 28 min | 2% |
| tests | 37 min | 1% |
| waiting: the GM | 6 min | 0% |
| feature step | 1 min | 0% |
| waiting: spec-fidelity | 1 min | 0% |
| dispatching: other subagent | 0 min | 0% |
| edit | 0 min | 0% |
| waiting: research-pass | 0 min | 0% |
| waiting: a background run | 0 min | 0% |
| docs | 0 min | 0% |
| dispatching: spec review | 0 min | 0% |

The session's own time above; its 725 subagent tool call(s) (of 2063) are counted apart (0 by the subagent transcripts, 725 by the hook's `by`, 0 by the agents' windows - an estimate; plan D30). The subagents' own work: 21 run(s), 1 h 42 min in all, much of it while the session waited or worked on.

## The critical path and what was spent beside it (`make where-time`'s columns, feature 451 T11)

In 1 part(s), 19892 bytes, cut at its rows (462 T555):

- `report/02-the-critical-path-and-what-was-spent-1.md` (19892 bytes, rows - to all)

## Inside `other tool` (the five largest)

| tool or make target | time |
|---|---|
| make builder-done | 21 h 55 min |
| make builder-checks | 3 h 29 min |
| Bash | 2 h 33 min |
| make plan-section | 37 min |
| make crate-checks | 21 min |

## Dispatches

| agent | dispatches | returned, by verdict |
|---|---|---|
| general-purpose | 11 | CLEAR 3, FAITHFUL 1, findings 5 |
| spec-fidelity | 8 | CLEAR 3, findings 2 |
| research-pass | 1 | findings 2 |
| spec-amend | 1 | FAITHFUL 1, findings 1 |
| spec-cycle | 1 | - |

## Rounds per checked thing (two or more)

Counted inside the window: a subject's rounds before SINCE are not, so its rounds past the first are those within the window, and where SINCE falls between its rounds this table reads fewer than the plan re-rounds above, which count a later round whose first fell before SINCE (feature 451 T11).

| check | subject | rounds |
|---|---|---|
| - | - | - |

## Process signals

- gates: none recorded
- spec rounds: none recorded
- plan reviews BLOCKED: 0 recorded in commits, 0 returned
- reversals (A -> B -> A): 0
- check dispatches 0 over 94741 changed lines: cascade ratio 0.00
- tasks ticked: 98 of 98
- regressions (471 T18, `make task-add REGRESSES=`): 0 of 98 (0.000) tagged of 98 tasks ticked; untagged `[bugfix]` lines naming a commit: 0; unclassified: 0 (all three counted: 0 of 98 (0.000))

## Tripwires (FR-010) - what fired, or would have

- none

## Each task, split at its decision points

| task | start to tick | to its last decision | after it | decisions | segments (min) |
|---|---|---|---|---|---|
| T02 | 5 min | 0 min | 5 min | 0 | 5 |

## Each task's phases (plan D32)

| task | span (UTC) | ended by | session calls | session working (min) | session waiting (min) | idle (min) | subagents started in it |
|---|---|---|---|---|---|---|---|
| T02 | 20:25-20:30 | the tick or the last event | 0 | 0 | 0 | 5 | - |

## Each task's decision-log skeleton (plan D33) - fill the last column in the retro

| task | UTC | point | what decided it |
|---|---|---|---|
| T02 | 20:25 | started (`make task-start`) | |
| T02 | 20:30 | ticked | |

## What each check cost, per changed line (94741 lines)

| check | passes | wall | tokens in | tokens out | passes per line | tokens in per line |
|---|---|---|---|---|---|---|
| spec-fidelity | 4 | 13 min | 905k | 21.4k | 0.000 | 0.0k |
| spec-fidelity-verify | 1 | 0 min | 163k | 1.8k | 0.000 | 0.0k |

This report took 75.2 s to build; its own runs are the `make feature-report` rows of the event log (category `other tool`).
